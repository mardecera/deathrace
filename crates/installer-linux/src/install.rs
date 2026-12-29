use crate::strings::{EN, ES};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

#[derive(Clone, Copy)]
pub struct Payload {
    pub game: &'static [u8],
    pub icon: &'static [u8],
}

#[derive(Debug)]
pub enum Error {
    Path,
    Conflict(PathBuf),
    Io(io::Error),
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub struct Install {
    pub directory: PathBuf,
    applications: PathBuf,
}

impl Install {
    pub fn new(data_home: &Path) -> Result<Self, Error> {
        if !data_home.is_absolute()
            || data_home
                .to_str()
                .is_none_or(|p| p.contains(char::is_control))
        {
            return Err(Error::Path);
        }
        Ok(Self {
            directory: data_home.join("deathrace-install"),
            applications: data_home.join("applications"),
        })
    }

    // No path is ever read from the receipt. Its three digests correspond to
    // the fixed, ordered list below, independent of the new installer version.
    fn paths(&self) -> [PathBuf; 4] {
        [
            self.directory.join("deathrace"),
            self.directory.join("icon.png"),
            self.applications.join("deathrace.desktop"),
            self.directory.join("receipt.sha256"),
        ]
    }

    pub fn installed(&self) -> Result<bool, Error> {
        for path in [&self.directory, &self.applications] {
            check_type(path, true)?;
        }
        let paths = self.paths();
        let receipt = &paths[3];
        let installed = check_type(receipt, false)?;
        let mut hashes = Vec::new();
        if installed {
            if fs::metadata(receipt)?.len() != 3 * 65 {
                return Err(Error::Conflict(receipt.clone()));
            }
            let text = fs::read_to_string(receipt)?;
            for line in text.lines() {
                if line.len() != 64 || !line.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Error::Conflict(receipt.clone()));
                }
                hashes.push(line.to_owned());
            }
            if hashes.len() != 3 {
                return Err(Error::Conflict(receipt.clone()));
            }
        }
        for (i, path) in paths[..3].iter().enumerate() {
            if check_type(path, false)? {
                let mut digest = Sha256::new();
                io::copy(&mut File::open(path)?, &mut digest)?;
                if !installed || format!("{:x}", digest.finalize()) != hashes[i] {
                    return Err(Error::Conflict(path.clone()));
                }
            }
        }
        Ok(installed)
    }

    fn desktop(&self) -> String {
        // Desktop Entry has two levels of escaping: the general string parser
        // runs before Exec quoting and field-code expansion.
        let dir = self.directory.to_str().unwrap();
        let mut exec = dir.replace('\\', "\\\\\\\\").replace('%', "%%");
        for c in ['"', '`', '$'] {
            exec = exec.replace(c, &format!("\\\\{c}"));
        }
        let icon = dir.replace('\\', "\\\\");
        format!(
            "[Desktop Entry]\nType=Application\nName=Deathrace\n\
             Comment={}\nComment[es]={}\n\
             Exec=\"{exec}/deathrace\"\nIcon={icon}/icon.png\n\
             StartupWMClass=deathrace\n\
             Terminal=false\nCategories=Game;ArcadeGame;\n",
            EN.description, ES.description
        )
    }

    pub fn install(&self, payload: Payload) -> Result<(), Error> {
        self.installed()?;
        fs::create_dir_all(&self.directory)?;
        fs::create_dir_all(&self.applications)?;
        let desktop = self.desktop();
        let contents = [payload.game, payload.icon, desktop.as_bytes()];
        let mut receipt = String::new();
        let mut staged = Vec::new();
        let paths = self.paths();
        for (i, bytes) in contents.into_iter().enumerate() {
            receipt.push_str(&format!("{:x}\n", Sha256::digest(bytes)));
            staged.push(stage(&paths[i], bytes, i == 0)?);
        }
        staged.push(stage(&paths[3], receipt.as_bytes(), false)?);
        commit(&paths, staged)
    }

    pub fn uninstall(&self) -> Result<(), Error> {
        if self.installed()? {
            commit(&self.paths(), Vec::new())?;
            // Never recursively remove the installation or user data.
            match fs::remove_dir(&self.directory) {
                Err(e) if e.kind() != io::ErrorKind::DirectoryNotEmpty => return Err(e.into()),
                _ => {}
            }
        }
        Ok(())
    }
}

fn check_type(path: &Path, directory: bool) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if (directory && meta.is_dir()) || (!directory && meta.is_file()) => Ok(true),
        Ok(_) => Err(Error::Conflict(path.to_owned())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn stage(path: &Path, bytes: &[u8], executable: bool) -> io::Result<NamedTempFile> {
    let mut staged = NamedTempFile::new_in(path.parent().unwrap())?;
    staged.write_all(bytes)?;
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt;
        staged
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    staged.as_file().sync_all()?;
    Ok(staged)
}

// Stage on each destination's filesystem before replacing anything. Retain
// the old files until the last rename succeeds, including on uninstall.
fn commit(paths: &[PathBuf], staged: Vec<NamedTempFile>) -> Result<(), Error> {
    let mut backups = Vec::new();
    let mut written = 0;
    let result = (|| -> io::Result<()> {
        for path in paths {
            if path.try_exists()? {
                let backup = NamedTempFile::new_in(path.parent().unwrap())?.into_temp_path();
                fs::rename(path, &backup)?;
                backups.push((path, backup));
            }
        }
        for (path, file) in paths.iter().zip(staged) {
            file.persist_noclobber(path)?;
            written += 1;
        }
        Ok(())
    })();
    if let Err(error) = result {
        for path in &paths[..written] {
            let _ = fs::remove_file(path);
        }
        for (path, backup) in backups {
            if fs::rename(&backup, path).is_err() {
                let _ = backup.keep();
            }
        }
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: Payload = Payload {
        game: b"v1",
        icon: b"icon",
    };

    #[test]
    #[cfg(all(target_os = "linux", embedded_game))]
    #[ignore = "requires a graphical session and DEATHRACE_BIN"]
    fn installed_release_starts_and_can_be_updated_and_removed() {
        let temp = tempfile::tempdir().unwrap();
        let setup = Install::new(temp.path()).unwrap();
        let payload = Payload {
            game: include_bytes!(env!("DEATHRACE_BIN")),
            icon: include_bytes!("../../../assets/art/icon.png"),
        };
        let [game, _, desktop, _] = setup.paths();
        setup.install(payload).unwrap();
        assert!(
            fs::read_to_string(&desktop)
                .unwrap()
                .contains(&format!("Exec=\"{}\"", game.display()))
        );
        let status = std::process::Command::new(&game)
            .env("XDG_DATA_HOME", temp.path())
            .arg("--smoke")
            .status()
            .unwrap();
        assert!(status.success());
        let save = temp.path().join("Deathrace/profile.json");
        fs::create_dir_all(save.parent().unwrap()).unwrap();
        fs::write(&save, br#"{"records":[900]}"#).unwrap();
        setup.install(payload).unwrap();
        assert!(setup.installed().unwrap());
        setup.uninstall().unwrap();
        assert!(!game.exists() && !desktop.exists());
        assert_eq!(fs::read(save).unwrap(), br#"{"records":[900]}"#);
    }

    #[test]
    fn install_update_uninstall_preserves_user_files() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("José $100% libre");
        let setup = Install::new(&home).unwrap();
        let [game, icon, desktop, receipt] = setup.paths();
        assert!(!setup.installed().unwrap());
        setup.install(GAME).unwrap();
        assert!(setup.installed().unwrap());
        let launcher = fs::read_to_string(&desktop).unwrap();
        assert!(launcher.contains(r#"Exec=""#));
        assert!(launcher.contains(r"José \\$100%% libre"));
        assert!(launcher.contains("Icon="));
        assert!(
            launcher
                .lines()
                .any(|line| line == "StartupWMClass=deathrace")
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&game).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        let foreign = setup.directory.join("my-notes");
        let save = home.join("deathrace/profile.json");
        fs::create_dir_all(save.parent().unwrap()).unwrap();
        fs::write(&foreign, "keep").unwrap();
        fs::write(&save, "high score").unwrap();
        fs::remove_file(&icon).unwrap();
        setup
            .install(Payload {
                game: b"v2",
                icon: b"icon2",
            })
            .unwrap();
        assert_eq!(fs::read(&game).unwrap(), b"v2");
        assert_eq!(fs::read(&icon).unwrap(), b"icon2");
        setup.uninstall().unwrap();
        setup.uninstall().unwrap();
        for path in [game, icon, desktop, receipt] {
            assert!(!path.exists());
        }
        assert_eq!(fs::read(foreign).unwrap(), b"keep");
        assert_eq!(fs::read(save).unwrap(), b"high score");
    }

    #[test]
    fn refuse_unowned_or_changed_files() {
        let temp = tempfile::tempdir().unwrap();
        let setup = Install::new(temp.path()).unwrap();
        let [game, _, desktop, _] = setup.paths();
        fs::create_dir(&setup.applications).unwrap();
        fs::write(&desktop, "unrelated").unwrap();
        assert!(matches!(setup.install(GAME), Err(Error::Conflict(p)) if p == desktop));
        fs::remove_file(&desktop).unwrap();
        setup.install(GAME).unwrap();
        fs::write(&game, "changed").unwrap();
        assert!(matches!(setup.uninstall(), Err(Error::Conflict(p)) if p == game));
        assert_eq!(fs::read(game).unwrap(), b"changed");
        assert!(desktop.exists());
    }

    #[cfg(unix)]
    #[test]
    fn reject_symlinked_install_directory() {
        let temp = tempfile::tempdir().unwrap();
        let setup = Install::new(temp.path()).unwrap();
        std::os::unix::fs::symlink(temp.path(), &setup.directory).unwrap();
        assert!(matches!(setup.install(GAME), Err(Error::Conflict(_))));
    }
}
