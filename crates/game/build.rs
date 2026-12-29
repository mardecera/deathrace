use std::{env, fs, io, path::PathBuf};

const ICON: &str = "../../assets/art/icon.ico";

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed={ICON}");

    // Miniquad needs raw RGBA pixels, not a Windows resource handle.
    let directory = ico::IconDir::read(fs::File::open(ICON)?)?;
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for size in [16, 32, 64] {
        let entry = directory
            .entries()
            .iter()
            .find(|e| e.width() == size && e.height() == size)
            .unwrap_or_else(|| panic!("{ICON}: falta la imagen de {size}x{size}"));
        fs::write(
            out.join(format!("icon-{size}.rgba")),
            entry.decode()?.rgba_data(),
        )?;
    }

    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            .compile_for("deathrace")?;
    }
    Ok(())
}
