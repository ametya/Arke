# Registro de cambios

Generado por `cargo xtask version` a partir de los archivos de `.changeset/`; la versión inglesa es [CHANGELOG.md](CHANGELOG.md).

## 0.16.2 (2027-01-02)

### Correcciones

- Las miniaturas ya no desaparecen cuando el asistente de miniaturas tarda en iniciarse en un equipo ocupado: ahora indica que está listo antes de que empiece el tiempo permitido para una solicitud. Las pruebas automatizadas de la interfaz también son más estables: la prueba del mapa de árbol espera a que termine el análisis de la carpeta y las pruebas más lentas disponen de más tiempo, por lo que las comprobaciones de versión son más fiables.

## 0.16.1 (2027-01-01)

### Correcciones

- Los paneles de plugins ahora se mueven entre campos y botones con Tab y Mayús+Tab, conservan los cambios hechos mientras se ejecuta una acción y borran los valores guardados de campos que un plugin ya no tiene. Los plugins Wasm desbocados se detienen en vez de colgarse, el texto devuelto del panel se limita a 64 KiB, las acciones ignoran claves de campo desconocidas y los campos duplicados conservan la primera entrada, y cerrar un panel impide que una acción tardía copie al portapapeles.
- Las búsquedas entre carpetas ahora ignoran una carpeta elegida que esté dentro de otra elegida, para que los archivos no aparezcan dos veces, y una búsqueda en una sola carpeta elegida muestra la ubicación completa de cada resultado. Las búsquedas guardadas entre carpetas se limpian del mismo modo al cargarse.
- Linux：Se actualizaron las bibliotecas que Arke usa para el bus de sesión del escritorio (zbus y zvariant) a versiones que corrigen varios problemas de denegación de servicio.

## 0.16.0 (2026-12-30)

### Novedades

- Los archivos comprimidos (zip, 7z, rar, tar y similares) se abren como carpetas: un doble clic entra salvo que otro programa sea el predeterminado para ese tipo, y «Abrir como carpeta» en el menú siempre entra (#515)
- `arke.exe pack.zip` y los tipos que se abren con Arke entran en el archivo comprimido, y con «Abrir carpetas en Arke» activado, también un archivo que otro programa abre como carpeta (#1063)
- Dentro de un zip, la vista de detalles muestra también el tamaño comprimido y la ratio de cada archivo, y en cualquier archivo comprimido un candado marca lo que necesita la contraseña (#515)
- Dentro de un archivo comprimido, «Propiedades» muestra el tamaño comprimido, el método y la suma de comprobación, y «Extraer» en la barra de herramientas y el menú extrae todo a su lado (#515)
- Un zip se puede modificar como una carpeta: pegar dentro, soltar archivos dentro o directamente en su icono, mover elementos fuera, renombrar, eliminar y crear carpetas nuevas, con Ctrl+Z para deshacer. El zip antiguo solo se sustituye cuando el nuevo está completo (#515) (#1490)
- Se pueden copiar archivos y carpetas a teléfonos y otros dispositivos USB, y moverlos entre sus carpetas o desde y hacia el PC. Un original movido solo se elimina cuando su copia está completa.
- Se pueden renombrar, eliminar y crear carpetas y archivos en teléfonos y otros dispositivos USB. Allí eliminar es permanente y pregunta antes; los movimientos y cambios de nombre que el dispositivo puede hacer solo se quedan en él, si no pasan por el PC.
- Los teléfonos y otros dispositivos que solo permiten leer, o un almacenamiento que no se puede cambiar, rechazan copiar, mover, eliminar, renombrar y crear carpetas antes de empezar. Los menús y las soltadas omiten lo que el dispositivo no permite y dicen por qué.
- Se comprueba el espacio libre antes de copiar a un dispositivo cuando lo indica; si se llena o un archivo queda corto, se elimina el archivo parcial y el original movido se queda. Un archivo sin fecha en un dispositivo se puede reemplazar por su tamaño.
- Configuración › Menú contextual tiene una página Personalizar orden del menú: elige el tipo de menú, arrastra filas o muévelas con el teclado, oculta elementos en una bandeja, deshaz o restablece y gestiona allí los comandos de Windows anclados y los programas «Abrir con». Las carpetas de la barra lateral siguen el mismo orden y los mismos elementos ocultos.
- Configuración › Cuentas en la nube conecta Dropbox y Google Drive con OAuth 2.0 PKCE (tu propia clave de aplicación/ID de cliente y secreto) y crea enlaces para compartir mediante sus API oficiales para Copiar vínculo en la nube. Solo las rutas dentro de las raíces locales seleccionadas usan la API; las cuentas desconectadas, las raíces no seleccionadas, los errores de la API y OneDrive usan el comando de shell de Windows del proveedor. Los secretos y tokens se guardan en el almacén de secretos del sistema, nunca en settings.json.
- Los paneles de plugins ahora son editables: los sidecars de Lua y Wasm declaran campos de texto y de interruptor y botones de acción, y un `panel_action` de Lua (o programa Wasm) actualiza el cuerpo del panel, los valores de campo devueltos y los mensajes de estado/aviso. Los valores se guardan en settings.json bajo `plugin_panel_values` (no en el almacén de secretos).
- Las búsquedas guardadas ahora pueden abarcar varias carpetas elegidas: elige Carpetas en las opciones de búsqueda, agrega la carpeta actual u otras y búscalas junto con sus subcarpetas. Los resultados muestran rutas completas; las búsquedas guardadas conservan su lista de carpetas y se reabren desde Favoritos. Las búsquedas guardadas existentes se cargan sin cambios.
- En «Configuración › Exploración» está «Abrir los archivos comprimidos como carpetas»: los archivos comprimidos se abren dentro de Arke aunque WinRAR, 7-Zip u otro programa sea su predeterminado (#2069)

## 0.15.0 (2026-12-30)

### Novedades

- El botón de la barra de tareas muestra el progreso de las operaciones de archivos en curso (#895)
- La vista de columnas ahora tiene una columna por cada nivel de la ruta, desde las unidades hasta la carpeta actual: desplázate en horizontal para ver los niveles superiores y haz clic, arrastra o suelta en cualquiera de ellos (#247)
- Se puede añadir un servidor FTP como ubicación de red: explorarlo, copiar archivos dentro y fuera, crear carpetas, cambiar nombres y eliminar, con nombres en UTF-8 o GBK; Arke pregunta antes de enviar la contraseña y los archivos sin cifrar, inicia sesión con una contraseña escrita en `ftp://usuario:contraseña@host` solo para la sesión y admite servidores que no piden inicio de sesión o responden de forma extraña ante elementos que no existen (#1169)
- El Treemap ahora dibuja todo el árbol de carpetas a la vez, anidando el contenido de cada carpeta dentro de su mosaico, y agrupa los mosaicos más pequeños de cada nivel en «Otros»

### Correcciones

- La reconstrucción del índice de búsqueda se detiene antes de ocupar demasiada memoria del equipo: el índice actual sigue en uso y la reconstrucción se vuelve a intentar una hora después
- Con el servicio de búsqueda, «Buscar en este equipo» sigue guardando por dónde iba aunque la unidad esté ocupada, de modo que al próximo inicio recupera desde ahí los cambios ocurridos mientras Arke estaba cerrado, en vez de desde el mismo punto antiguo cada vez (#1389)
- La búsqueda en todo el equipo funciona aunque una de sus unidades no se pueda leer, como una partición de sistema protegida: las demás unidades se indexan como siempre y Arke ya no vuelve a empezar una y otra vez, usando el procesador y los discos todo el tiempo (#1499)
- Una carpeta a la que se siguen copiando o moviendo archivos no se puede renombrar hasta que termine; Arke ahora lo indica, donde antes renombrarla dejaba dos carpetas con parte de los archivos cada una
- «Expandir hasta la carpeta abierta» ahora también abre el árbol de la barra lateral en las unidades de red asignadas que aparecen en Red (#1830)
- El índice de búsqueda de todo el equipo ya no se vuelve a guardar cada pocos segundos en una unidad del sistema ocupada (unos 100 GB en 40 minutos): los cambios en carpetas que omite se ignoran y el resto se incorpora en momentos tranquilos (#2009)
- Con «Buscar en este equipo» activado, Arke ya no mantiene ocupada parte de un núcleo de CPU cuando no ocurre nada (#2006)
- Con «Omitir carpetas de compilación» activado, los archivos que cambian en las carpetas bin y obj de un proyecto .NET ya no entran en el índice de todo el equipo (#2007)
- Excluir una carpeta de la búsqueda de todo el equipo, volver a añadirla o activar «Omitir carpetas de compilación» ya no reconstruye todo el índice: solo se quita o se vuelve a listar esa carpeta, y las búsquedas dejan de devolver elementos eliminados desde el último guardado en lugar de otros
- La búsqueda de todo el equipo omite de forma predeterminada lo que Windows y los programas no dejan de cambiar y nadie busca: archivos temporales, cachés y perfiles de navegador en AppData y ProgramData, las carpetas de Prefetch, actualizaciones, compatibilidad, almacén de componentes y contenedores de Windows, y las carpetas propias de configuración, registro y caché de Arke. Las carpetas en sí se siguen encontrando, y Configuración las muestra en «Exclusiones predeterminadas del sistema», donde se pueden volver a añadir (#2009)
- La opción «Carpetas actualizadas con más frecuencia en la última hora» de Configuración muestra las carpetas más activas de cada unidad, ya no se mueve mientras la consultas (los recuentos nuevos esperan a «Mostrar lo más reciente»), permite marcar varias y excluirlas de una vez, separa las que excluiste y omite las que ya cubren las exclusiones predeterminadas del sistema
- La reconstrucción del índice de todo el equipo recorriendo las carpetas se ralentiza por sí sola mientras el disco está ocupado con otra cosa, en lugar de mantenerlo al 100 % (#1992)
- Desactivar «Omitir carpetas de compilación» ya no reconstruye el índice de todo el equipo cuando lo creó el servicio de búsqueda: solo se vuelven a listar las carpetas de compilación
- El índice de búsqueda de todo el equipo guarda los cambios que sigue añadiendo solo los nuevos a su registro, en lugar de reescribirlos todos cada pocos minutos, por lo que escribe mucho menos en el disco; un guardado interrumpido por un corte de luz conserva todo lo anterior (#2009)
- El índice de búsqueda de todo el equipo ya no crece con los nombres de archivos borrados hace mucho: al incorporar los cambios, descarta los nombres que ya no usa nadie
- El índice de búsqueda de todo el equipo guarda en mucha menos memoria los cambios desde que se guardó y los busca tan rápido como el resto; las carpetas cuyo contenido cambió siguen calculándose por su tamaño desde el índice en lugar de recorrerse de nuevo (#2009)
- Cuando el índice de búsqueda de todo el equipo incorpora sus cambios, escribe el nuevo índice sobre la marcha en lugar de crear antes una segunda copia en memoria, por lo que la memoria ya no aumenta cada vez en el tamaño del índice
- El índice de búsqueda de todo el equipo guarda ahora un archivo por unidad: añadir una unidad solo indexa esa unidad, una unidad desconectada durante un tiempo recupera su índice al volver y los cambios en una unidad ya no reescriben el índice de las demás. Un índice guardado por una versión anterior se usa tal cual y se divide la próxima vez que incorpora sus cambios
- Eliminar un elemento ya no registra una y otra vez la misma eliminación en el índice de búsqueda, manteniendo más pequeña su lista de cambios
- Cambiar el nombre o mover una carpeta grande ya no hace que la búsqueda de todo el equipo la vuelva a leer ni reconstruya el índice: sus archivos aparecen de inmediato en la nueva ubicación
- Las carpetas excluidas de la búsqueda de todo el equipo mientras el índice aún se estaba iniciando ahora se omiten de inmediato, en lugar de solo tras reiniciar
- La búsqueda de este equipo ya no indexa por sí sola las unidades WebDAV (como una biblioteca de SharePoint), así que esas unidades dejan de desconectarse; aún puedes añadir una a la búsqueda a mano (#1592)
- Arke devuelve más memoria mientras espera en la bandeja sin ninguna ventana abierta y cuando a Windows le falta memoria. Lo que muestra una ventana visible se conserva, y las ventanas minimizadas devuelven su memoria gráfica hasta que se restauran
- Cuando solo queda el icono de la bandeja y no hay ninguna copia en curso, Arke libera la tarjeta gráfica cuando te ausentas (bloqueado, pantalla apagada o en suspensión), devuelve la memoria y los hilos que el controlador gráfico guardaba para ella y la recupera al volver (#966)
- Buscar en las subcarpetas de una carpeta recorre todos los elementos que contiene, por muchos que haya, usa mucha menos memoria y la libera en cuanto sales de la búsqueda (#1912)
- Cada ventana abierta ocupa menos memoria gráfica, unos 16 MB menos en una ventana de 2560×1600
- Al cambiar el nombre a uno que ya está en uso, Arke se comporta como el Explorador de archivos: a un archivo se le ofrece el siguiente número libre, a una carpeta se le ofrece combinarla con la existente, y al renombrar varios elementos se saltan los números ocupados. Cuando se rechaza un cambio de nombre, el cuadro de nombre vuelve con el nombre que escribiste (#2150)
- Los cuadros de búsqueda y filtro ahora incluyen la sílaba coreana que aún se está componiendo, así que los resultados siguen cada tecla en lugar de ir una sílaba por detrás
- Los resultados de búsqueda de «Este equipo» se actualizan solos: los archivos que se crean, eliminan, renombran o mueven mientras los resultados están abiertos aparecen o desaparecen sin actualizar, y la selección y la posición en la lista se mantienen (#2343)
- En la vista de columnas, las carpetas superiores permanecen visibles al entrar en una carpeta, tantas como quepan en la ventana, en lugar de desplazarse fuera de la vista; también se mantienen junto a una carpeta vacía (#1836)
- «Este equipo» ya no sigue diciendo que está creando el índice cuando ha terminado, ni después de excluir una carpeta de la búsqueda
- En Linux, la búsqueda de «Este equipo» encuentra ahora archivos en /home y otras carpetas que son su propio subvolumen btrfs, como en la distribución predeterminada de CachyOS, Fedora y openSUSE (#2330)
- En Linux, la búsqueda de «Este equipo» también incluye los discos fijos que la barra lateral no muestra, como una carpeta `/home` en su propia partición o un disco `/srv` o `/var` aparte. Las instantáneas, los recursos compartidos, los discos extraíbles y las carpetas propias del sistema quedan fuera
- Al cambiar el nombre de un espacio de trabajo guardado, el botón Guardar ahora completa el cambio: ya no guarda las pestañas abiertas como otro espacio de trabajo ni pierde el nombre nuevo. (#2051)
- Al activar la búsqueda en contenido, las carpetas ya no desaparecen antes de escribir qué buscar, y la lista conserva todos los elementos hasta entonces
- Elegir en el menú Ordenar o en «Ordenar por» del menú contextual la columna por la que ya está ordenada la lista ahora invierte el orden, como en el Explorador de archivos
- La búsqueda de todo el equipo también omite las carpetas de archivos temporales donde las variables TEMP y TMP las hayan movido (#2371)
- Al mover una carpeta que contiene una carpeta oculta de sistema, la ubicación anterior deja de estar excluida de la búsqueda: los cambios en una carpeta normal creada allí se encuentran, y el contenido de la carpeta oculta movida sigue fuera
- Ordenar una búsqueda de «Este equipo» por fecha o tamaño ahora tiene en cuenta todo lo que coincidió: buscar `.mp3` y ordenar por fecha podía omitir los archivos más recientes cuando coincidían más de 1.000. Una búsqueda solo con filtros también coloca los archivos de las unidades de red en su lugar entre los demás
- En Windows 10 1809 (LTSC 2019), la ventana vuelve a poder cambiar de tamaño por sus bordes izquierdo, derecho e inferior y sus esquinas, no solo por el superior (#1868)
- Escritorio, Descargas y las demás carpetas de usuario que moviste a otra unidad conservan sus nombres e iconos en la lista, la barra de ruta y los títulos de las pestañas (#1820)
- El archivo de registro ya no guarda las carpetas que abres: los nombres personales de las rutas se ocultan al escribirse (#2027)
- La Papelera de reciclaje abierta ahora sigue los archivos eliminados o restaurados desde el Explorador y otros programas, en todas las unidades, y Actualizar vuelve a listarla (#1881)
- Al arrastrar archivos, pulsar o soltar Mayús, Ctrl o Ctrl+Mayús cambia al instante la línea de mover, copiar o acceso directo de la tarjeta de arrastre, sin mover el ratón (#1474)
- Abrir de nuevo un acceso directo a una carpeta desde fuera de Arke ahora trae al frente la pestaña que ya muestra su destino, en lugar de abrir otra pestaña cada vez (#1891)
- Elegir una opción de una lista desplegable en Configuración con el teclado ya no cierra Arke cuando la elección hace que la página se actualice
- Con dos monitores, los menús contextuales y las listas desplegables se abren en el monitor en el que hiciste clic, y no de vez en cuando en el otro (#2180)
- Un doble clic en la barra de título enviado por una macro o herramienta de ratón ahora maximiza y restaura la ventana, igual que uno real (#1754)
- Abrir carpetas y recursos compartidos de red y mover o cambiar ventanas ya no escriben en el disco cada vez: las pestañas, la posición de las ventanas, las carpetas recientes y los recursos compartidos de red abiertos últimamente se guardan en un archivo propio junto a la configuración y se escriben solo cuando cambian, al cambiar a otro programa, cerrar una ventana, salir o cuando el PC se suspende o se apaga; el archivo de configuración solo se escribe cuando cambia un ajuste (#977)

## 0.14.1 (2026-12-22)

### Correcciones

- Las carpetas que el árbol de la barra lateral abre para seguir la carpeta actual ahora permanecen abiertas cuando vas a otra carpeta, hasta que las cierres tú mismo (#2192)
- La rama de una unidad de red en el árbol de la barra lateral permanece abierta después de salir de la unidad (#2193)
- Los archivos pegados o arrastrados desde otro equipo mediante una herramienta para compartir el portapapeles ahora avisan a la herramienta de que llegaron, igual que el Explorador de archivos, para que termine de enviarlos; Cancelar detiene un pegado que aún espera a la herramienta (#1705)
- La ventana de candidatos del método de entrada se muestra junto al texto que se escribe en todos los cuadros de texto, incluido el cuadro de cambio de nombre de la lista de archivos, en lugar de en el lugar equivocado o no mostrarse (#2140)
- Escribir chino con un método de entrada en un cuadro de texto, incluido el cuadro de búsqueda, ya no se convierte en letras simples: el método de entrada permanece activo mientras el cuadro tiene el foco del teclado (D#2075)
- Al cerrar una ventana se liberan sus gráficos, los gestos del panel táctil y la compatibilidad con lectores de pantalla mientras la ventana aún existe, en el orden que espera Windows; esto es probablemente lo que a veces dejaba a Arke sin responder tras cerrar su última ventana, y si vuelve a ocurrir, el registro indica en qué paso se detuvo (#1409)
- Si una actualización falla a medias, por ejemplo porque un programa de seguridad elimina la nueva versión, ya no falta el archivo del programa de Arke, que hacía que el Explorador respondiera a cada carpeta con «Clase no registrada» (#2169)
- Tras cerrar las ventanas de Arke, los archivos copiados en Arke ya no dejan esperando a otros programas en el portapapeles, lo que podía impedir copiar archivos desde una sesión de Escritorio remoto (#1888)

## 0.14.0 (2026-12-21)

### Novedades

- En la vista de iconos, un acceso directo a una imagen o un vídeo muestra la miniatura de su destino con la flecha de acceso directo, como en el Explorador de archivos (#1660)
- Una carpeta compartida se puede añadir como ubicación de red sin letra de unidad: elija «Ninguna» como letra, y aparecerá en Red con su nombre y seguirá tras reiniciar (#1291)
- Configuración › Exploración › Vista predeterminada tiene un deslizador para el tamaño con que se abren los iconos y, con Fotos, para el tamaño de las imágenes, en carpetas que no tienen un tamaño propio (#1287, #1737)
- Un doble clic en una pestaña puede cerrarla: actívelo en Configuración › Pestañas y ventanas › Pestañas. Las pestañas fijadas nunca se cierran así (#471)

### Correcciones

- Abrir \\tsclient en una sesión de Escritorio remoto muestra las unidades redirigidas desde su propio equipo en lugar de fallar con «La dirección de red no es válida» (#1804)
- Una pestaña en una unidad o un recurso compartido de red muestra el icono de la unidad en lugar de una carpeta, y también lo hacen las ubicaciones recientes de la barra de ruta y los menús Atrás y Adelante
- Al comprimir archivos con el mismo nombre y distintas extensiones, como `trip.docx` y `trip.pdf`, el zip recibe su nombre en lugar del de la carpeta
- Mientras hay un diálogo abierto sobre un panel (nombres ya en uso, una confirmación), las teclas del panel como Ctrl+L, F5 o Ctrl+V ya no llegan al panel que queda detrás
- Un vínculo simbólico a un archivo muestra el icono o la miniatura de su destino con la flecha de acceso directo, en lugar de una página en blanco (#1854)
- En Windows 11, «Cambiar…» en Propiedades vuelve a mostrar las aplicaciones en lugar de limitarse a remitir a Configuración (#1865)
- En Windows 10, al elegir una aplicación para abrir un archivo se ofrece «Usar siempre esta aplicación» (#1004), y «Cambiar…» en Propiedades lista las aplicaciones en lugar de remitir a Configuración (#1019)
- Una actualización ya no vuelve a crear un acceso directo de escritorio o del menú Inicio que haya eliminado o movido (#1712)
- Las pestañas muestran el icono personalizado de una carpeta, igual que los favoritos de la barra lateral (#1176)
- Copiar un archivo de 256 MB o más a una unidad redirigida mediante Escritorio remoto funciona en lugar de fallar con «El parámetro no es correcto» (#1804)
- La flecha de acceso directo se ve igual en todos los elementos: en la miniatura de una imagen y en los vínculos simbólicos ahora también es la flecha azul de Windows, como en los accesos directos de al lado
- En un Windows sin su componente PDF, la vista previa de PDF lo indica en lugar de afirmar que el archivo puede estar protegido o dañado, y las miniaturas de PDF dejan de pedirlo (#1729)
- Una carpeta fijada a Acceso rápido desde «Más opciones» aparece de inmediato en la barra lateral, sin necesidad de activar la ventana de nuevo (#1735)
- La lista del historial de la barra de ruta ahora muestra las últimas carpetas de una ruta larga y omite la parte central, para distinguir ubicaciones que empiezan igual; la ruta completa está en la información sobre herramientas (#1724)
- Los elementos seleccionados destacan más en el tema oscuro (#1308)
- Al cambiar una carpeta a Fotos o Iconos se usa el tamaño predeterminado de Configuración › Exploración, salvo que la carpeta tenga un tamaño propio (#1737)
- El informe de problemas también oculta los nombres en una segunda ruta de la misma línea del registro (#1646)
- Abrir Inicio en un lado de una pestaña dividida ocupa solo ese lado, y la carpeta del otro lado sigue a la vista (#1031)
- En una pestaña dividida, Inicio en la barra lateral se abre en el lado en el que está, aunque el otro lado ya muestre Inicio (#1031)
- Cerrar una división creada al arrastrar una pestaña sobre otra devuelve ambas pestañas, cada una con su fijación y su nombre; una división hecha con el botón sigue conservando solo el lado en uso (#1300)
- Abrir Inicio desde una pestaña fijada crea una pestaña propia, como ocurre con una carpeta, y la pestaña fijada sigue mostrando su carpeta (#1558)
- La indicación de la barra de estado para «Mostrar elementos ocultos» indica la tecla que haya asignado a «Mostrar elementos ocultos» y la omite si la ha borrado (#1778)
- Con «Expandir a la carpeta abierta» activado, el árbol en Este equipo ahora se abre hasta la carpeta actual aunque también sea un favorito, y el favorito sigue siendo la fila marcada (#1486)
- Eliminar o mover una carpeta grande es más rápido: su tamaño ya no se calcula una y otra vez mientras se vacía
- Una carpeta abierta desde el menú Inicio pasa al frente; el menú Inicio ya no se queda abierto sobre Arke (#1824)
- Mantener pulsada la barra espaciadora ya no abre y cierra la Vista rápida una y otra vez: solo el pulsado en sí lo hace (#1801)
- En la vista dividida, Ctrl+rueda y el gesto de pellizcar sobre la parte de la Vista rápida que cubre el otro lado ahora amplían la vista previa, no la lista de archivos del otro lado detrás de ella (#1802)
- Las carpetas con decenas de miles de elementos se abren más rápido
- Los archivos arrastrados desde un programa que los enumera como archivos pero niega tenerlos, como WinSCP, ahora se sueltan en la carpeta en lugar de rechazarse el arrastre (#699)
- En Configuración, una lista desplegable corta muestra todas sus opciones de una vez en lugar de ocultar la última tras un desplazamiento
- Pulsar Intro en una fila atenuada del menú contextual mantiene el menú abierto en lugar de cerrarlo, como hace un clic (#1431)

## 0.13.2 (2026-12-18)

### Correcciones

- «Informar de un problema» ahora abre las incidencias de GitHub propias de Arke+, y los enlaces de comentarios, los metadatos de los paquetes y el aviso de administrador apuntan a este fork.
- Linux: el instalador descarga las versiones de Arke+ y explica que `--package` no está disponible porque Arke+ aún no tiene repositorio de paquetes.
- Linux: en Ajustes › Actualizaciones, un paquete instalado desde un archivo de versión ahora explica que Arke+ aún no tiene repositorio de paquetes y enlaza a la página de versiones.

## 0.13.1 (2026-12-17)

### Correcciones

- Con el panel de vista previa abierto, las flechas Arriba y Abajo en la Vista rápida sobre iconos se mueven por las filas visibles y no por la disposición más ancha sin el panel (#1483)
- Si el instalador ARM64 se inicia en un PC x64, indica qué instalador descargar en su lugar en vez de decir que Windows no es compatible (#1507)
- Cuando los nombres ya están ocupados, pulsar Reemplazar todos, Conservar ambos u Omitir todos mueve el foco del teclado a Continuar, para que Intro inicie la copia en vez de volver a elegir
- Con un menú contextual abierto, Supr y Mayús+Supr ya no eliminan los archivos seleccionados, como en el Explorador de archivos; Eliminar del propio menú (D o su botón) sigue funcionando (#845)
- Iniciar Arke en una unidad desde un script de PowerShell (`Start-Process arke '"D:\"'`) abre la unidad en lugar de una página de error
- «Enviar a» siempre copia, como en el Explorador de archivos: los archivos enviados a un acceso directo a carpeta en la misma unidad o recurso compartido de red se movían allí
- Desactivar «Ver» en los ajustes del menú contextual ahora también oculta «Ordenar por» en el menú contextual de la carpeta (#1372)
- Un disco USB conectado mientras Arke está en ejecución recibe ahora miniaturas sin reiniciar Arke (#1380)
- Al eliminar archivos demasiado grandes para la Papelera de reciclaje en unidades como Google Drive, ahora se pregunta si se deben eliminar permanentemente, como en el Explorador de archivos, en lugar de detenerse en «Se ha producido un error desconocido» (#1132)
- Las miniaturas de la vista de fotos ya no desaparecen ni se quedan en blanco tras desplazarse (#1638)
- Tras eliminar varios elementos, se selecciona el inmediatamente posterior a ellos y no uno más abajo en la lista (#1587)
- Un archivo grande arrastrado desde un programa de archivos comprimidos llega completo a otra unidad: Arke espera a que el programa termine de extraerlo en lugar de mover lo que hay hasta ese momento (#1656)
- Abrir una ventana justo mientras Arke se actualiza en segundo plano ya no le hace esperar unos segundos
- Una pestaña anclada en la barra de pestañas ahora muestra su nombre completo mientras haya espacio, con el alfiler justo al lado, en lugar de cortar los nombres a un ancho fijo (#1513)
- Al abrir una carpeta desde Inicio, como la unidad C:, ya no se selecciona la carpeta de usuario que contiene (#1506)
- Hacer clic en Deshacer o Cerrar en el aviso de la esquina inferior derecha ya no hace clic también en la barra de desplazamiento ni en la lista que hay debajo
- Una línea muy larga en la vista previa de texto de un archivo UTF-16 ya no se corta en medio de un emoji, lo que mostraba un carácter de reemplazo (#1573)
- Una dirección web escrita o pegada en la barra de direcciones se abre en el navegador predeterminado, en lugar de un error sobre un elemento con ese nombre. Las direcciones de un servidor WebDAV guardado siguen abriéndose en Arke; escriba una nueva con davs:// (#1627)
- Ctrl+Intro con varias carpetas seleccionadas abre cada una en una pestaña nueva, hasta ocho a la vez, en lugar de solo una
- Pegar una carpeta dentro de sí misma o de una carpeta que contiene se rechaza antes de mover o copiar nada, y Arke explica por qué
- Tras abrir un espacio de trabajo guardado, un Ctrl+Mayús+T recupera todas las pestañas que reemplazó, por muchas que fueran
- Ctrl+Z y Ctrl+Y también deshacen y rehacen operaciones de archivos en Inicio, en la página de la Papelera de reciclaje y en la barra lateral
- El menú contextual ya no se cierra solo cuando una extensión de menú de un programa toma el foco por un momento (#1707)
- Las carpetas en la nube que contienen archivos solo en línea muestran ahora la marca de nube, como en el Explorador de archivos, en lugar de la marca de verificación de una carpeta que está toda en este PC
- Alt+Intro ya no abre una ventana de Propiedades para elementos en un servidor SFTP o WebDAV, que recorría carpetas y descargaba imágenes allí; el menú nunca lo ofrecía
- Ctrl+N en una carpeta de un servidor SFTP o WebDAV abre una ventana nueva como hace el menú para una carpeta de servidor, sin intentar abrir esa carpeta en ella
- Con dos paneles en la misma carpeta de un servidor SFTP o WebDAV, un cambio hecho en un panel ahora se muestra también en el otro
- En Linux, el icono de Arke aparece en el dock justo después de instalarlo con `install.sh` (#1704)
- En Linux, un enlace simbólico a una carpeta se muestra, ordena y abre como una carpeta (#1703)
- El atajo para buscar en este PC desde cualquier programa ahora se puede grabar con Alt y Mayús más una tecla de puntuación, como Alt+Mayús+. (#1688)
- Un nombre que empieza por un guion y se acorta en una columna estrecha conserva el guion, en lugar de mostrar solo los puntos suspensivos (#1345)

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
- Los avisos del panel ahora aparecen sobre las notas de bienvenida y actualización en vez de debajo, y las notas se apilan en una esquina. «Buscar duplicados» informa de archivos de cualquier tamaño no vacío (incluida una nota repetida de 52 bytes) y lee a los lectores de pantalla lo que omite. La fila del panel conserva «Nueva carpeta» con una selección activa, una pestaña dividida mantiene marcado el panel buscado y los botones de menú en japonés tienen sitio para sus etiquetas; «Etiqueta», «Complementos» y «Copiar enlace en la nube» ya no muestran teclas de acceso numéricas. El botón «Personalizar» de la página de bienvenida funciona con Expandir/Contraer de UI Automation, los interruptores de unidades de Ajustes › Búsqueda se atenúan mientras la búsqueda del PC está apagada, y `arke.exe --api` lee una petición canalizada sin `-`. La capacidad de una unidad se lee con su fila en los lectores de pantalla (ya no está el tooltip que tapaba el «+» de Red) y la barra de estado para lectores de pantalla queda dentro de la ventana.

## 0.12.3 (2026-12-10)

La versión upstream Arke 0.12.3 desde la que empezó esta bifurcación. Las notas completas están en el [registro upstream](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
