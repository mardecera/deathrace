# Arquitectura de Deathrace

Cargo impone dos límites: `deathrace` (directorio `game`) depende de `engine2d` y `race-core`; estas dos bibliotecas no se conocen. `installer-linux` es una herramienta de distribución independiente. Evitar dependencias del juego en el motor y llamadas al sistema operativo en la simulación.

## Una actualización

1. El motor acumula tiempo real y entrega pulsaciones y teclas mantenidas en pasos de 1/60 s. El render no decide posiciones ni calcula puntos.
2. `game/src/arcade.rs` traduce teclas en acciones. Solo en carrera activa invoca `Race::step`. Una pausa congela la carrera, incluidos los temporizadores de colisiones.
3. `race-core` aplica reglas y devuelve eventos. La semilla y las acciones por paso permiten reproducir un fallo sin GPU. Prueba aislada: `cargo test -p race-core`.
4. La aplicación maneja los eventos una vez: cambia de pantalla, actualiza el perfil y solicita efectos. `render` lee el estado sin mutarlo. `sound` asocia sonidos a eventos; nunca se espera al audio para avanzar.

## Cómo ampliar el juego

- **Etapa con las reglas actuales:** añadir un objeto a `assets/stages/routes.json`, con identificador nuevo, tema existente y parámetros de simulación. Añadir el nombre con el mismo identificador a ambos catálogos. `length` se expresa en metros, `fuel` en segundos y `traffic` entre 1 y 2. Recompilar después de editar los recursos: se incluyen en el ejecutable.
- **Trazado:** ordenar los puntos de `layout` desde `at: 0` hasta `at: length`. Cada punto define el desplazamiento lateral `shift` y el semiancho `half` en píxeles. Dejar al menos 68 px de semiancho y mantener `abs(shift) + half` por debajo de 137. `Stage::geometry` interpola las curvas para el minimapa, la carretera, los vehículos y la detección del arcén. `flow` es un ajuste opcional de tráfico desde ese punto hasta el siguiente; no se acumula. `crossings` contiene intervalos de metros `[inicio, fin]` para puentes y pasos a nivel según el tema. Validar con `cargo test -p deathrace`.
- **Mecánica:** modificar el módulo de simulación correspondiente y probarlo antes de incorporar el evento a la presentación. No introducir teclas, sonidos ni nombres traducidos en `race-core`.
- **Recursos:** `python tools/art.py` combina la portada, las señales y la fuente con `garage.py` (vehículos y animaciones) y `scenery.py` (paisajes laterales). El atlas está en `assets/art/atlas.png`. El área de juego usa coordenadas de mundo con una cámara desplazada 20 px; el panel y el mapa se dibujan en coordenadas de pantalla. `--smoke --stage=1` a `--stage=4` permite revisar cada escenario, y `--crossing` acerca la prueba al primer cruce.
- **Persistencia:** `data.rs` concentra las rutas del perfil y la serialización. Añadir valores predeterminados compatibles al ampliar el formato. Nunca colocar el perfil en la carpeta de instalación. El instalador no lo modifica.

Las funciones públicas de las bibliotecas son contratos; mantener los detalles internos privados. Antes de entregar, ejecutar las [pruebas del proyecto](../README.md#pruebas) y las [comprobaciones de instalación](../packaging/README.md#comprobación).
