# Registro de cambios

Generado por `cargo xtask version` a partir de los archivos de `.changeset/`; la versión inglesa es [CHANGELOG.md](CHANGELOG.md).

## 0.13.0 (2026-12-13)

### Novedades

- Arke funciona en Linux como vista previa en versiones candidatas: X11 y Wayland, un tar.gz que se instala por usuario con install.sh y se actualiza solo, y paquetes .deb, .rpm y Arch.
- Linux: el servicio en segundo plano para la búsqueda de todo el equipo (Ajustes › Búsqueda › Actualización en vivo) llega a Linux: sigue cada disco local como un todo desde el arranque, incluidas las subvolúmenes btrfs, así que los cambios hechos con Arke cerrado se encuentran al abrirlo, sin recorrer el disco de nuevo; cada usuario solo conoce las carpetas que puede abrir. En NixOS lo activa el módulo del flake de Arke (programs.arke.searchService).
- Busca archivos duplicados desde el menú contextual de una carpeta o de su fondo: se comparan por tamaño, luego por los primeros 64 KiB y después por SHA-256, y las copias se agrupan por contenido en una ventana propia de solo lectura; no se elimina nada desde ella.
- La columna Tamaño dibuja una pequeña barra bajo el tamaño de cada archivo y carpeta, proporcional al elemento más grande de la vista.
- Etiquetas de color: marca archivos y carpetas desde el menú contextual con uno de siete colores; el color sigue al elemento entre carpetas y sesiones, aparece como un punto junto al nombre, y cada color en uso crea una carpeta inteligente en la barra lateral con todo lo etiquetado así.
- Complementos: los scripts Lua de la carpeta de complementos añaden comandos al menú contextual y pueden declarar paneles de solo lectura; los scripts `.wasm` se ejecutan en un intérprete integrado sin instalar wasmtime; Ajustes › Complementos muestra lo cargado y lo que falló.
- Se encuentran las carpetas de Dropbox y Google Drive en este equipo (incluidas My Drive y Shared drives de un Google Drive montado) y se muestran en la barra lateral; los archivos llevan la insignia del proveedor y «Copiar enlace en la nube» ejecuta el comando propio del proveedor desde el menú contextual de Windows.
- Guarda una búsqueda desde el panel de opciones para este equipo o el ámbito de una carpeta: aparece en Búsquedas guardadas en Favoritos, se reabre en ese ámbito y se le puede dar nombre desde su fila con F2 o Renombrar.
- Treemap… en el menú contextual de una carpeta o del fondo muestra las carpetas y archivos directamente dentro como baldosas proporcionales; al hacer clic en una carpeta se entra en ella y Subir vuelve atrás.

### Correcciones

- Una ventana nueva o restaurada ya no se abre exactamente encima de otra abierta: se desplaza hacia abajo y a la derecha.
- En el primer inicio con una carpeta, la página de bienvenida se abre en una pestaña junto a ella en lugar de reemplazarla.
- Los archivos sin extensión se previsualizan por su contenido: imágenes, PDF, vídeos, sonido, scripts y texto.
- Las miniaturas de fotos aparecen antes: se crean a partir de la vista previa integrada, y en discos duros las grandes muestran esa vista mientras se lee la foto.
- Crear el índice de búsqueda en un disco duro es más rápido (aproximadamente un tercio menos en un árbol de carpetas grande).
- Eliminar en una Papelera con muchos elementos ya no se queda en «Preparando…» mientras se cuenta la Papelera.
- Linux: la columna Permisos muestra los permisos de cada elemento como `ls -l` (rwxr-xr-x) y ordena por ellos; los paquetes informan de Arke a los centros de software (AppStream), y un Arke instalado con Nix deja las actualizaciones a Nix.
- Linux: los paquetes .deb, .rpm y Arch de Arke se actualizan mediante su gestor de paquetes desde los repositorios firmados de Arke (`install.sh --package` los configura), y Ajustes › Actualizaciones explica cómo añadirlos si faltan. También hay un flake oficial de Nix, el origen de la instalación en los informes de problemas y enlaces de Arke (notas, código fuente, informar de un problema) que se abren en el navegador.
- Linux: la búsqueda de todo el equipo sigue los cambios en discos con más carpetas de las que el sistema permite vigilar: vigila todas las posibles, indica que el resto se actualiza a diario y deja de recorrer el disco entero una y otra vez.
- La bifurcación de Arke ahora se llama Arke+. Las versiones de Windows pueden usar firma Authenticode cuando se configura un certificado de confianza; las carpetas de Dropbox registradas en Windows Cloud Files pueden mostrar el estado de sincronización nativo.
- Desplazarse por carpetas grandes es algo más rápido: sin etiquetas, las filas ya no normalizan rutas, y las raíces de nube configuradas se normalizan una vez en lugar de por fila (construcción de fila en la prueba de 100.000 entradas: 0,15 ms → 0,14 ms; ritmo de fotogramas sin cambios).
- «Abrir carpetas en Arke» se comprueba cada cinco minutos mientras Arke se ejecuta, y el registro de carpetas se repara si una actualización de Windows o una directiva lo cambió.
- Los avisos de actualización ahora usan el nombre Arke+, y los encabezados de What's New se traducen a todos los idiomas de interfaz compatibles.
- Los avisos del panel ahora aparecen sobre las notas de bienvenida y actualización en vez de debajo, y las notas se apilan en una esquina.
- «Buscar duplicados» informa de archivos de cualquier tamaño no vacío (incluida una nota repetida de 52 bytes) y lee a los lectores de pantalla lo que omite.
- La fila del panel conserva «Nueva carpeta» con una selección activa, una pestaña dividida mantiene marcado el panel buscado y los botones de menú en japonés tienen sitio para sus etiquetas; «Etiqueta», «Complementos» y «Copiar enlace en la nube» ya no muestran teclas de acceso numéricas.
- El botón «Personalizar» de la página de bienvenida funciona con Expandir/Contraer de UI Automation, los interruptores de unidades de Ajustes › Búsqueda se atenúan mientras la búsqueda del PC está apagada, y `arke.exe --api` lee una petición canalizada sin `-`.
- La capacidad de una unidad se lee con su fila en los lectores de pantalla (ya no está el tooltip que tapaba el «+» de Red) y la barra de estado para lectores de pantalla queda dentro de la ventana.

## 0.12.3 (2026-12-10)

La versión upstream Arke 0.12.3 desde la que empezó esta bifurcación. Las notas completas están en el [registro upstream](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
