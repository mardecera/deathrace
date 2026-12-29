# Instaladores de Deathrace 0.1.0

Ejecutar desde la raíz del workspace en cada plataforma x86-64. Se necesita Rust
estable con Cargo, `Cargo.lock` y los recursos generados. El juego ya contiene
sus propios recursos. Distribuir únicamente el instalador correspondiente: el
usuario no necesita Rust, conexión a Internet ni permisos de administrador.

## Windows 10/11 · Git Bash y NSIS 3.13

El script usa `assets/art/icon.ico`, `welcome.bmp` (164 × 314) y `header.bmp`
(150 × 57). Con el destino predeterminado de Cargo:

```bash
set -e
cargo build --locked --release -p deathrace
mkdir -p dist
MSYS2_ARG_CONV_EXCL='*' '/c/Program Files (x86)/NSIS/makensis.exe' \
  /WX /INPUTCHARSET UTF8 packaging/windows/setup.nsi
sha256sum dist/Deathrace-0.1.0-windows-x86_64.exe
```

Si el juego ya está compilado en otra carpeta, omitir `cargo build` y añadir
`"/DGAME_EXE=$(cygpath -aw "$CARGO_TARGET_DIR/release/deathrace.exe")"` antes
del nombre del script. `/DOUTPUT=...` cambia la salida. Usar rutas absolutas de
Windows para estas opciones. NSIS resuelve las relativas desde `packaging/windows/`.
El empaquetado no guarda fechas de los archivos; para comparar huellas, usar
los mismos binarios, imágenes y versión de NSIS.

La primera instalación permite elegir carpeta (por defecto,
`%LOCALAPPDATA%\Programs\Deathrace`) y acceso al escritorio. Siempre añade
Deathrace a Inicio. Cerrar el juego y volver a ejecutar el instalador para
actualizar en la misma carpeta. Para quitarlo, usar Aplicaciones instaladas
de Windows o `Uninstall-Deathrace.exe`. Se usan solo claves de `HKCU` y
accesos del usuario actual. No se borra la carpeta de forma recursiva.

## Linux · escritorio X11 o Wayland

Compilar de forma nativa, preferiblemente en la distribución más antigua que
se vaya a admitir. Para compilar se necesitan las dependencias de desarrollo
del juego (incluidos `pkg-config` y ALSA). El equipo de destino necesita un
escritorio con OpenGL y las bibliotecas de ejecución del juego.

```bash
set -e
out="$(realpath -m "${CARGO_TARGET_DIR:-target}")"
cargo build --locked --release -p deathrace
DEATHRACE_BIN="$out/release/deathrace" cargo build --locked --release -p installer-linux
mkdir -p dist
install -m 755 "$out/release/installer-linux" dist/Deathrace-0.1.0-linux-x86_64
sha256sum dist/Deathrace-0.1.0-linux-x86_64
```

`DEATHRACE_BIN` debe ser una ruta absoluta al juego de Linux. Rust incluye
ese archivo y `assets/art/icon.png` en el ejecutable. Sin la variable, la
compilación de desarrollo no requiere ninguno de los dos y no permite instalar
el juego. No distribuir esa compilación. El comando `install` de arriba solo
copia el artefacto a `dist/`.

Abrir el instalador sin `sudo` (si se perdió el permiso de ejecución,
`chmod +x Deathrace-0.1.0-linux-x86_64`). Conservarlo para desinstalar.
Volver a abrirlo, o abrir una versión nueva, para actualizar o desinstalar.
La aplicación usa `$XDG_DATA_HOME` si es absoluto y, si no, `~/.local/share`:

- `deathrace-install/`: juego, icono y recibo de huellas SHA-256.
- `applications/deathrace.desktop`: lanzador de menú.

El instalador comprueba las huellas antes de sustituir o retirar archivos.
Ante un conflicto, revisar el archivo indicado y guardar una copia antes de
moverlo. El recibo no aporta rutas de borrado. Los perfiles, puntuaciones y
archivos adicionales no se eliminan.

## Comprobación

```bash
cargo fmt -p installer-linux --check
cargo clippy --locked -p installer-linux --all-targets -- -D warnings
cargo test --locked -p installer-linux
```

Las pruebas usan datos ficticios en directorios temporales. No abren la
interfaz ni modifican la instalación real. En Windows se comprueba la lógica
común sin compilar `eframe`. En Linux se comprueban también permisos y enlaces
simbólicos. Los textos propios se declaran por parejas ES/EN en `setup.nsi`
y `crates/installer-linux/src/strings.rs`, separados de los del juego.

Antes de publicar, validar ambos idiomas en Windows, Ubuntu 24.04 y otra
distribución de escritorio: instalar, abrir desde el menú, guardar una marca,
actualizar, desinstalar y reinstalar. Comprobar que se conservan la marca y
los ajustes y que no quedan accesos directos después de desinstalar.
