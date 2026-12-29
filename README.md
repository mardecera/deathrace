# ![Deathrace](docs/banner.png)

[![Versión 0.1.0](docs/badge-version.png)](https://github.com/mardecera/deathrace/releases/tag/v0.1.0)
[![Rust edición 2024](docs/badge-rust.png)](#compilar-y-ejecutar)
[![Plataformas: Windows y Linux](docs/badge-platforms.png)](packaging/README.md)
[![Idiomas: español e inglés](docs/badge-languages.png)](docs/PLAY.md)

Deathrace es un arcade de conducción 2D para un jugador, con vista cenital y gráficos pixel art. Está hecho en Rust para Windows y Linux. Puedes jugar sin conexión en español o inglés. El juego guarda tus diez mejores puntuaciones en el equipo.

[Descargar para Windows](https://github.com/mardecera/deathrace/releases/download/v0.1.0/Deathrace-0.1.0-windows-x86_64.exe) · [Guía de juego / Play guide](docs/PLAY.md) · [Arquitectura](docs/architecture.md) · [Instaladores](packaging/README.md) · [Créditos](assets/CREDITS.md)

## Cómo jugar

Elige **Correr** y pulsa `Enter`. Recorre la Costa, cruza los puentes del Cañón, esquiva los camiones del Distrito industrial y llega a la meta en la Sierra nocturna.

Cada etapa empieza con el depósito lleno, pero la gasolina se consume incluso si te detienes. Recoge los bidones con un rayo y encadena adelantamientos limpios: el primero vale 100 puntos, el segundo 125, el tercero 150… Un choque rompe la cadena y te cuesta gasolina.

- **Acelerar y frenar:** `↑` y `↓` o `W` y `S`.
- **Girar:** `←` y `→` o `A` y `D`.
- **Pausar o volver:** `Esc`. **Pantalla completa:** `F11`.
- **Menús:** flechas para moverte y `Enter` para aceptar. En **Ajustes**, usa `←` y `→` para cambiar el idioma y el volumen.

## Instalar

La [versión 0.1.0](https://github.com/mardecera/deathrace/releases/tag/v0.1.0) incluye el instalador de Windows. En Linux puedes [generar el instalador](packaging/README.md#linux--escritorio-x11-o-wayland) o [ejecutar el juego con Cargo](#compilar-y-ejecutar).

- **Windows 10/11 x64:** abre `Deathrace-0.1.0-windows-x86_64.exe`, elige idioma y carpeta e inicia Deathrace desde el menú Inicio.
- **Linux x86-64:** desde la carpeta del instalador, ejecuta los dos comandos siguientes sin `sudo`. Abre Deathrace desde el menú de juegos y conserva el instalador para actualizar o desinstalar.

```sh
chmod +x Deathrace-0.1.0-linux-x86_64
./Deathrace-0.1.0-linux-x86_64
```

Los ajustes y récords se conservan al desinstalar. La [guía de juego](docs/PLAY.md) incluye los requisitos de Linux y la ubicación del perfil en cada sistema.

## Compilar y ejecutar

Necesitas Rust estable (edición 2024), Cargo y los recursos incluidos en `assets/`. No necesitas Python para compilar ni para jugar.

- **Windows:** Visual Studio Build Tools con C++ y Windows SDK (`rc.exe`), o Rust GNU con MinGW-w64 completo (`gcc`, `windres`, `ar`, `as`, `dlltool`, `libimm32.a`).
- **Linux:** compilador de C, `pkg-config`, cabeceras de ALSA y un escritorio con OpenGL y X11/XWayland. En Ubuntu 24.04, instala `build-essential pkg-config libasound2-dev libxkbcommon-x11-0 libgl1 libx11-6 libxi6 libxcursor1`. Para PulseAudio o PipeWire puede hacer falta `libasound2-plugins`.

Desde la raíz del proyecto:

```sh
cargo run --locked --release
```

Para compilar sin abrir el juego, usa `cargo build --locked --release`. Por defecto, el ejecutable queda en `target/release/deathrace.exe` en Windows y en `target/release/deathrace` en Linux.

<details>
<summary>Configuración local opcional: MinGW en Git Bash y caché de WSL</summary>

Si ya tienes binutils y la biblioteca de importación de IMM32 en `target/ucrt64/`, añade al `PATH` la carpeta `bin` de MinGW-w64 que contiene `gcc` y ejecuta en Git Bash:

```sh
export PATH="$PWD/target/ucrt64/bin:$PATH"
export RUSTFLAGS="-Lnative=target/ucrt64/lib"
cargo +stable-x86_64-pc-windows-gnu run --locked --release
```

`cargo clean` elimina esa caché. En un equipo nuevo usa el entorno completo indicado arriba. En WSL, `source tools/wsl-env.sh` selecciona la caché de compilación aislada en `~/.cache/deathrace`.

</details>

## Pruebas

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked --release -- --smoke
```

`--smoke` ejecuta una prueba de seis segundos con menú y carrera sin modificar el perfil. Añade `--stage=3` para elegir una etapa (del 1 al 4), `--crossing` para ver el primer cruce o `--fullscreen` para probar la pantalla completa. Para probar solo la simulación, sin ventana ni audio, usa `cargo test --locked -p race-core`.

## Recursos y distribución

- **Gráficos:** `python tools/art.py` genera el atlas, los iconos y las imágenes del instalador. Usa [garage.py](tools/garage.py) para los vehículos y [scenery.py](tools/scenery.py) para los paisajes. `python tools/banner.py` regenera el banner y las insignias del README. Ambos comandos requieren Pillow.
- **Sonido:** `python tools/music.py` genera la música y los efectos con la biblioteca estándar de Python.
- **Etapas e idiomas:** edita [routes.json](assets/stages/routes.json) y los catálogos de [español](assets/i18n/es.json) e [inglés](assets/i18n/en.json). Consulta la [arquitectura](docs/architecture.md) para ampliar el juego.

Vuelve a compilar tras modificar los recursos del juego. El ejecutable los incorpora, incluido el [icono](assets/art/icon.ico) de Windows en debug y release.

Sigue las [instrucciones de empaquetado](packaging/README.md) para generar los instaladores en `dist/`. En Windows necesitas NSIS 3. Con ambos instaladores listos, ejecuta `python tools/release.py` (Python 3.11+) para añadir la guía, los créditos y `SHA256SUMS`. Desde `dist/`, verifica la entrega con `sha256sum -c SHA256SUMS`.

<details>
<summary>Pruebas de instalación y desinstalación</summary>

En Windows, usa una cuenta de prueba sin Deathrace. El script modifica temporalmente el menú Inicio y el registro del usuario (`HKCU`).

```powershell
powershell -NoProfile -File tools/test-setup.ps1
```

En Linux, con una sesión gráfica y el juego ya compilado en release, la prueba instala en un directorio temporal:

```sh
DEATHRACE_BIN="$(realpath "${CARGO_TARGET_DIR:-target}/release/deathrace")" cargo test --locked --release -p installer-linux -- --ignored --nocapture
```

</details>
