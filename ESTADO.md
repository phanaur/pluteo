# Estado de Pluteo

## Implementado

- Ventana de iced de 400 × 300 con el título «Plúteo».
- `Book` tiene `id` (`u64`), `title`, `author` e `is_read`. Los dos libros de ejemplo
  usan los identificadores 1 y 2.
- `Book` deriva `Serialize` y `Deserialize`. Todavía no se lee ni se escribe
  `biblioteca.json`.
- La vista alinea título, autor y estado de lectura bajo sus encabezados.
- Casillas de solo lectura que reflejan `is_read` y muestran `Read` o `Unread`.

## Decisiones

- El identificador es un entero que crece. Al añadir un libro, el siguiente número
  será el máximo existente más uno.

## Verificación

- Pasaron `cargo fmt --check`, `cargo check --locked --offline` y
  `cargo clippy --locked --offline -- -D warnings`. Cargo avisa de que `serde_json`
  todavía está sin usar. La dependencia se queda para cargar y guardar.
- En esta sesión no se ha abierto la ventana.

## Pendiente

- Cargar `biblioteca.json` al iniciar y mostrar la lista con desplazamiento.
  Distinguir un archivo inexistente de uno corrupto o inaccesible.
  Es el siguiente paso de [PLAN.md](PLAN.md).
- Guardar tras cada cambio, añadir y eliminar libros, y permitir cambiar
  su estado de lectura al pulsar la casilla.
- Más adelante, ajustar la tipografía, truncar títulos largos con puntos
  suspensivos y permitir redimensionar las columnas con el ratón.
