# Arquitectura de Deathrace

El juego inicia el motor y le entrega una instancia de `Arcade`. A partir de ahí, el motor llama al juego de dos formas: `tick` para avanzar la lógica y `draw` para dibujar el estado actual. **Dibujar dos veces no mueve el coche dos veces.**

## Del arranque a la primera partida

1. [main.rs](../crates/game/src/main.rs) crea `Arcade`. En una partida normal, [Arcade::new](../crates/game/src/arcade.rs) carga etapas, traducciones y perfil, prepara la primera carrera y selecciona el menú de inicio.
2. `main` llama a [engine2d::run](../crates/engine2d/src/lib.rs) con el juego, el atlas de imágenes y la configuración de ventana. El motor inicia Miniquad y crea `Runtime`, que reúne el juego, el reloj, el teclado, el audio y el renderizador.
3. Miniquad entrega eventos de ventana y teclado a `Runtime`. Al elegir **Correr**, `Arcade` inicia la cuenta atrás. Después de 180 pasos (3 segundos), entra en `Screen::Race`.

El siguiente diagrama muestra llamadas en ejecución, no dependencias de Cargo. El paquete `deathrace` depende de `engine2d` y `race-core`, pero estas dos bibliotecas no se conocen. El motor puede llamar a `Arcade` porque el juego implementa la interfaz `App`. El instalador no participa en este ciclo.

```mermaid
sequenceDiagram
    participant M as Miniquad
    participant E as Motor · Runtime
    participant A as Juego · Arcade
    participant R as Simulación · Race

    opt Al pulsar o soltar una tecla
        M->>E: Actualizar Input
    end
    M->>E: update()
    E->>E: Clock::advance calcula los pasos pendientes
    loop Por cada paso de 1/60 s
        E->>A: tick(input, audio)
        opt Carrera activa
            A->>R: step(acciones de conducción)
            R-->>A: Eventos de la carrera
        end
        A->>A: Procesar eventos y mezclar audio
        A-->>E: Continue, Fullscreen o Quit
        E->>E: Limpiar pulsaciones y aplicar la orden
    end
    M->>E: draw()
    E->>A: draw(frame)
    A-->>E: Geometría añadida al mismo Frame
    E->>E: Renderer::present envía los lotes a la GPU
```

### Por qué 60 Hz no significa 60 imágenes por segundo

`Clock::advance` acumula el tiempo transcurrido y conserva la fracción que no alcanza para otro paso. Una actualización puede ejecutar **cero, uno o varios** `tick`. Si han pasado 50 ms, corresponden tres pasos de simulación, pero el siguiente `draw` solo muestra el resultado final. Tras una interrupción larga, el motor acepta como máximo 250 ms por actualización (15 pasos).

En pausa, `tick` sigue atendiendo el menú, pero `Arcade` no llama a [Race::step](../crates/race-core/src/lib.rs). Por eso el coche, el combustible y los temporizadores de colisión quedan congelados mientras la ventana sigue dibujándose.

## De una tecla a los píxeles

Supongamos que mantienes `D` en plena carrera. El coche circula a más de 18 km/h, sin frenar ni recuperarse de un choque.

```mermaid
flowchart TD
    K["Teclado: D mantenida"] --> I["engine2d: Input::down"]
    I --> A["Arcade::drive: girar a la derecha"]
    A --> R["Race::step: actualizar la posición x"]
    A --> S["Arcade: guardar la dirección del giro"]
    R --> V["vehicles: colocar el coche y elegir su sprite"]
    S --> V
    V --> F["Frame::sprite: añadir cuatro vértices"]
    F --> G["Renderer::present: enviar dos triángulos por sprite"]
    T["Atlas de 512 × 512 en la GPU"] --> P["Shaders: aplicar textura y color"]
    G --> P
    P --> W["Ventana: escena de 480 × 270 a escala entera"]
```

- **Entrada.** [Input](../crates/engine2d/src/input.rs) distingue `down` (mientras mantienes `D`) de `pressed` (una pulsación de `Esc`). `end_tick` borra solo las pulsaciones, así que recuperar varios pasos juntos no abre y cierra la pausa de golpe.
- **Simulación.** `Arcade` traduce `D` en `right: true`. `Race` calcula el desplazamiento según la velocidad y limita la posición horizontal al área de juego. No recibe teclas ni elige imágenes. Con la misma etapa, semilla y acciones por paso se puede reproducir la carrera sin ventana ni audio.
- **Escena.** [render::draw](../crates/game/src/render/mod.rs) dibuja la carretera antes del panel. [road::draw y vehicles](../crates/game/src/render/road.rs) usan una cámara desplazada 20 píxeles en X y eligen el sprite de giro derecho del atlas: `[32, 332, 32, 48]` (x, y, ancho, alto). La cámara vuelve a `(0, 0)` antes de dibujar los indicadores.
- **Motor gráfico.** [Frame](../crates/engine2d/src/frame.rs) conserva el orden de dibujo. Cada rectángulo visible aporta cuatro vértices con posición, coordenadas de textura y color. [Renderer](../crates/engine2d/src/gpu.rs) carga el atlas una vez y envía hasta 4096 rectángulos por lote. Los shaders GLSL transforman las posiciones y aplican la textura o un color sólido. El filtro `Nearest` evita difuminar el pixel art.

## Qué ocurre al chocar

Si el coche toca otro vehículo fuera del periodo de recuperación, `Race::step` reduce la velocidad al 30 %, resta combustible, reinicia la cadena y emite `Event::Crash`. El juego recibe el evento en `Arcade::drive`, prepara el mensaje de choque y selecciona el efecto de sonido. La recuperación dura 90 pasos (1,5 segundos).

El sonido y la imagen salen por caminos distintos. En el mismo `tick`, [sound::mix](../crates/game/src/sound.rs) solicita el efecto a [Audio](../crates/engine2d/src/audio.rs), que usa Rodio. En el siguiente `draw`, `vehicles` consulta `recovering` para mostrar el impacto y el parpadeo. Volver a dibujar no reproduce el sonido ni vuelve a descontar gasolina.

Para comprobar la separación, ejecuta `cargo test --locked -p engine2d` (reloj, entrada y dibujo) y `cargo test --locked -p race-core` (reglas de carrera). Para ver las capas juntas, usa `cargo run --locked --release -- --smoke --stage=2 --crossing`.

## Cómo ampliar el juego

- **Etapa con las reglas actuales:** añadir un objeto a `assets/stages/routes.json`, con identificador nuevo, tema existente y parámetros de simulación. Añadir el nombre con el mismo identificador a ambos catálogos. `length` se expresa en metros, `fuel` en segundos y `traffic` entre 1 y 2. Recompilar después de editar los recursos: se incluyen en el ejecutable.
- **Trazado:** ordenar los puntos de `layout` desde `at: 0` hasta `at: length`. Cada punto define el desplazamiento lateral `shift` y el semiancho `half` en píxeles. Dejar al menos 68 px de semiancho y mantener `abs(shift) + half` por debajo de 137. `Stage::geometry` interpola las curvas para el minimapa, la carretera, los vehículos y la detección del arcén. `flow` es un ajuste opcional de tráfico desde ese punto hasta el siguiente; no se acumula. `crossings` contiene intervalos de metros `[inicio, fin]` para puentes y pasos a nivel según el tema. Validar con `cargo test -p deathrace`.
- **Mecánica:** modificar el módulo de simulación correspondiente y probarlo antes de incorporar el evento a la presentación. No introducir teclas, sonidos ni nombres traducidos en `race-core`.
- **Recursos:** `python tools/art.py` combina la portada, las señales y la fuente con `garage.py` (vehículos y animaciones) y `scenery.py` (paisajes laterales). El atlas está en `assets/art/atlas.png`. El área de juego usa coordenadas de mundo con una cámara desplazada 20 px; el panel y el mapa se dibujan en coordenadas de pantalla. `--smoke --stage=1` a `--stage=4` permite revisar cada escenario, y `--crossing` acerca la prueba al primer cruce.
- **Persistencia:** `data.rs` concentra las rutas del perfil y la serialización. Añadir valores predeterminados compatibles al ampliar el formato. Nunca colocar el perfil en la carpeta de instalación. El instalador no lo modifica.

Las funciones públicas de las bibliotecas son contratos; mantener los detalles internos privados. Antes de entregar, ejecutar las [pruebas del proyecto](../README.md#pruebas) y las [comprobaciones de instalación](../packaging/README.md#comprobación).
