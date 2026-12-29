use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(embedded_game)");
    println!("cargo::rerun-if-env-changed=DEATHRACE_BIN");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    if let Some(path) = env::var_os("DEATHRACE_BIN") {
        let path = PathBuf::from(path);
        assert!(
            path.is_absolute() && path.is_file(),
            "DEATHRACE_BIN must be an absolute path to the Linux game executable"
        );
        println!("cargo::rerun-if-changed={}", path.display());
        println!("cargo::rustc-cfg=embedded_game");
    }
}
