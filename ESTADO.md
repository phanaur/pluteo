# Estado de Pluteo

## Implementado

- Ventana de iced de 400 × 300 con el título «Plúteo».
- `Book` tiene `id` (`u64`), `title`, `author` e `is_read`, y deriva `Serialize` y
  `Deserialize`.
- Al arrancar, `initial_state` llama a `load_books` con `./biblioteca.json`, en el
  directorio de trabajo. Con `cargo run`, ese directorio es la raíz del proyecto.
- Si el archivo no existe, la biblioteca queda vacía y no hay aviso.
- Si no se puede leer o el JSON no es una lista de libros, `load_error` guarda el
  texto y la lista queda vacía. El archivo no se modifica.
- La vista muestra ese texto, con el prefijo «Aviso:», encima de la cabecera.
- La vista alinea título, autor y estado de lectura bajo sus encabezados.
- Casillas de solo lectura que reflejan `is_read` y muestran `Read` o `Unread`.

## Decisiones

- El identificador es un entero que crece. Al añadir un libro, el siguiente número
  será el máximo existente más uno.
- Un fallo de carga no debe guardarse después como biblioteca vacía.

## Verificación

- Pasaron `cargo fmt --check` y `cargo clippy --locked --offline -- -D warnings`.
- En esta sesión no se ha abierto la ventana.

## Pendiente

- Hacer que se desplacen las filas de libros cuando no quepan. El aviso y la
  cabecera se quedan fijos. Es lo que queda del paso 3 de [PLAN.md](PLAN.md).
- Añadir y eliminar libros, asignando identificadores sin colisiones.
- Permitir cambiar el estado de lectura al pulsar la casilla, con confirmación
  al pasar de leído a no leído.
- Guardar tras cada cambio confirmado.
- Más adelante, ajustar la tipografía, truncar títulos largos con puntos
  suspensivos y permitir redimensionar las columnas con el ratón.
