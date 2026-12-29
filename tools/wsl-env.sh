# Optional isolated build cache for WSL; source from the workspace root.
cache="$HOME/.cache/deathrace"
export CARGO_TARGET_DIR="$cache/target"
if [ -x "$cache/cargo/bin/cargo" ]; then
    export CARGO_HOME="$cache/cargo" RUSTUP_HOME="$cache/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
if [ -x "$cache/local/usr/bin/pkg-config" ]; then
    lib="$cache/local/usr/lib/x86_64-linux-gnu"
    export PATH="$cache/local/usr/bin:$PATH"
    export PKG_CONFIG_PATH="$lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
    export LIBRARY_PATH="$lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
    export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
