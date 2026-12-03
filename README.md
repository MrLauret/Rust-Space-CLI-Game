# Mision Control

Aventura de gestion espacial para terminal, escrita en Rust. Administra una nave y su tripulacion, explora planetas, viaja entre destinos, recoge recursos y afronta eventos aleatorios.

## Requisitos

- Rust y Cargo instalados.
- El proyecto usa la edicion 2024 de Rust.

## Ejecutar

Desde la carpeta del proyecto:

```bash
cargo run
```

Para comprobar la compilacion y ejecutar las pruebas disponibles:

```bash
cargo test
```

## Como jugar

La mision comienza con una nave en el espacio, recursos iniciales y una tripulacion formada por medico, ingeniero y capitan. Se generan 50 planetas con distintas condiciones, distancias, recursos y niveles de riesgo.

En el menu principal:

| Opcion | Accion |
| --- | --- |
| `1` | Dormir y avanzar un dia. La tripulacion consume alimento y el viaje progresa. |
| `2` | Aterrizar desde orbita o volver a orbita desde la superficie. Cuesta 5 de combustible. |
| `3` | Consultar el estado de la nave y solicitar reparaciones. |
| `4` | Consultar la tripulacion y programar curaciones. |
| `5` | Consultar el destino actual y los dias restantes. |
| `6` | Explorar planetas y seleccionar un destino. |
| `7` | Consultar el informe de la mision. |
| `8` | Guardar una partida. |
| `9` | Cargar una partida guardada. |
| `0` | Salir de la partida. |

Los viajes consumen 10 unidades de combustible por dia; el juego comprueba el combustible requerido antes de aceptar un destino. Al aterrizar se pueden recoger los recursos del planeta. El riesgo planetario determina la probabilidad de eventos, que pueden afectar a la nave o incapacitar tripulantes. Las tareas de curacion y reparacion se completan al avanzar los dias.

La partida termina si la tripulacion pasa tres dias sin alimento o si la nave queda destruida.

## Guardados

Las partidas se almacenan como archivos JSON en `saves/`. Al guardar, escribe un nombre para crear o sobrescribir una partida. Al cargar, selecciona una de las partidas listadas.

## Estructura

- `src/main.rs`: punto de entrada de la aplicacion.
- `src/models/`: modelos de nave, planeta, tripulacion, informes y eventos.
- `src/services/game_state.rs`: menu y progresion de la mision.
- `src/services/datos.rs`: guardado y carga de partidas.
- `src/utils/`: utilidades de consola.
- `saves/`: partidas guardadas.

## Dependencias

El proyecto usa `rand` para generar planetas y eventos, `serde` para serializar los modelos y `serde_json` para guardar partidas en JSON.
