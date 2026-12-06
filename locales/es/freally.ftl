# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Una búsqueda. Todas las fuentes. Todos los sistemas.
window-title = Freally Sourcerer
search-placeholder = Buscar…
about-version = Versión { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Listo
status-indexed = Indexado ({ $count } archivos)
status-indexing = Indexando… { $done }/{ $total }
status-paused = En pausa
status-error = Error
status-result-count-one = { $count } resultado
status-result-count-many = { $count } resultados
status-selection = · { $count } seleccionados
status-selection-size = Seleccionado: { $size }
status-query-timing = Consulta: { $ms } ms
status-endpoint-local = BD local
status-endpoint-remote = Buscando en { $name }

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-search = Buscar
menu-bookmarks = Marcadores
menu-tools = Herramientas
menu-help = Ayuda

theme-system = Sistema
theme-light = Claro
theme-dark = Oscuro

lens-filename = Nombre de archivo
lens-content = Contenido
lens-audio = Audio
lens-similarity = Similitud
lens-similarity-section = Quizás buscabas

parse-error-empty = Escribe una consulta para comenzar.
parse-error-unknown = Sintaxis no reconocida cerca de aquí.

action-open = Abrir
action-reveal = Mostrar en la carpeta
action-copy-path = Copiar ruta
action-copy-name = Copiar nombre
action-delete = Eliminar

quick-filter-audio = Audio
quick-filter-video = Vídeo
quick-filter-image = Imagen
quick-filter-document = Documento
quick-filter-executable = Ejecutable
quick-filter-archive = Archivo comprimido

wizard-title = Te damos la bienvenida a Freally Sourcerer
wizard-step-roots = Elige qué indexar
wizard-step-hotkey = Elige una tecla de acceso global
wizard-step-locale = Elige tu idioma
wizard-step-theme = Elige un tema
wizard-finish = Finalizar

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Opciones
settings-search-placeholder = Buscar opciones…
settings-restore-defaults = Restablecer valores predeterminados
settings-ok = Aceptar
settings-cancel = Cancelar
settings-apply = Aplicar

# Tree nav groups (PRD §8.1.1).
settings-group-general = General
settings-group-indexes = Índices
settings-group-lenses = Lentes
settings-group-network = Red

# Tree nav leaves.
settings-node-ui = Interfaz
settings-node-home = Inicio
settings-node-search = Búsqueda
settings-node-results = Resultados
settings-node-view = Vista
settings-node-context-menu = Menú contextual
settings-node-fonts-colors = Fuentes y colores
settings-node-keyboard = Teclado
settings-node-history = Historial
settings-node-indexes-top = (nivel superior)
settings-node-volumes = Volúmenes
settings-node-folders = Carpetas
settings-node-file-lists = Listas de archivos
settings-node-exclude = Excluir
settings-node-https-server = Buscar desde otro PC
settings-node-etp-api = Otros PC
settings-node-privacy = Privacidad y actualizaciones
settings-node-logs = Registros y depuración
settings-node-backup = Copia de seguridad, exportación y restablecimiento
settings-node-locale = Configuración regional
settings-node-about = Acerca de

# §8.2 General → UI.
settings-ui-theme = Tema
settings-ui-run-bg = Ejecutar en segundo plano
settings-ui-run-bg-hint = Al cerrar la ventana, Sourcerer sigue funcionando en la bandeja (necesita el icono de la bandeja para volver); Archivo › Salir lo cierra.
settings-ui-show-tray = Mostrar icono en la bandeja / barra de menús
settings-ui-single-click-tray = Un clic en la bandeja / barra de menús
settings-ui-new-window-from-tray = Abrir una ventana nueva desde el icono de la bandeja
tray-show = Mostrar Freally Sourcerer
settings-ui-new-window-on-launch = Abrir una ventana nueva al iniciar Freally Sourcerer
settings-ui-search-as-you-type = Buscar mientras escribes
settings-ui-select-on-mouse-click = Seleccionar la búsqueda al hacer clic
settings-ui-focus-on-activate = Enfocar la búsqueda al activar
settings-ui-full-row-select = Seleccionar la fila completa
settings-ui-single-click-open = Abrir con un solo clic
settings-ui-underline-titles = Subrayar los títulos de los iconos
settings-ui-row-density = Densidad de resultados
settings-ui-row-density-compact = Compacta (32 px)
settings-ui-row-density-comfortable = Cómoda (44 px)
settings-ui-show-timing-badges = Mostrar distintivos de tiempo por lente
settings-ui-anim-crossfade = Fundido animado al cambiar de tema

# §8.3 General → Home.
settings-home-match-case = Coincidir mayúsculas y minúsculas
settings-home-match-whole-word = Coincidir palabra completa
settings-home-match-path = Coincidir ruta
settings-home-match-diacritics = Coincidir signos diacríticos
settings-home-match-regex = Coincidir expresión regular
settings-home-search = Búsqueda (consulta predeterminada personalizada)
settings-home-filter = Filtro
settings-home-sort = Ordenar
settings-home-view = Vista
settings-home-index = Índice
settings-home-default-lens-visibility = Visibilidad predeterminada de las lentes
settings-home-default-lens-result-limits = Límites predeterminados de resultados por lente

# §8.4 General → Search.
settings-search-fast-ascii = Búsqueda ASCII rápida
settings-search-mp-sep = Coincidir la ruta cuando un término contiene un separador de ruta
settings-search-mw-fn = Coincidir el nombre de archivo completo al usar comodines
settings-search-lit-ops = Permitir operadores literales
settings-search-paren = Permitir agrupación con paréntesis
settings-search-env = Expandir variables de entorno
settings-search-fwd-slash = Sustituir las barras diagonales por barras invertidas
settings-search-precedence = Precedencia de operadores
settings-search-strict-everything = Modo de sintaxis estricta de Everything
settings-search-auto-regex = Detectar expresiones regulares automáticamente
settings-search-mod-comp = Completado de modificadores
settings-search-parse-tree = Mostrar el árbol de análisis al pasar el cursor

# §8.5 General → Results.
settings-results-hide-empty = Ocultar los resultados cuando la búsqueda está vacía
settings-results-clear-on-search = Borrar la selección al buscar
settings-results-close-on-execute = Cerrar la ventana al ejecutar
settings-results-dbl-path = Abrir la ruta con doble clic en la columna de ruta
settings-results-auto-scroll = Desplazar la vista automáticamente
settings-results-dquote-copy = Copiar entre comillas dobles como ruta
settings-results-no-ext-rename = No seleccionar la extensión al cambiar el nombre
settings-results-sort-date-desc = Ordenar primero por fecha descendente
settings-results-sort-size-desc = Ordenar primero por tamaño descendente
settings-results-list-focus = Foco en la lista de resultados
settings-results-icon-prio = Prioridad de carga de iconos
settings-results-thumb-prio = Prioridad de carga de miniaturas
settings-results-ext-prio = Prioridad de carga de información ampliada
settings-results-group-by-lens = Agrupar los resultados por lente
settings-results-snippet-inline = Mostrar la vista previa del fragmento en línea

# §8.6 General → View.
settings-view-double-buffer = Doble búfer
settings-view-alt-rows = Alternar el color de las filas
settings-view-row-mouseover = Resaltar la fila al pasar el cursor
settings-view-highlight-terms = Resaltar los términos de búsqueda
settings-view-status-show-selected = Mostrar el elemento seleccionado en la barra de estado
settings-view-rc-with-sel = Mostrar el recuento de resultados junto al de la selección
settings-view-status-show-size = Mostrar el tamaño en la barra de estado
settings-view-tooltips = Mostrar información sobre herramientas
settings-view-update-on-scroll = Actualizar la vista de inmediato tras desplazarse
settings-view-size-format = Formato de tamaño
settings-view-selection-rect = Rectángulo de selección
settings-view-audio-badges = Mostrar distintivos de LUFS / códec / duración en las filas de audio
settings-view-similarity-score = Mostrar la puntuación de similitud en las filas de similitud
settings-view-preview-pane = Panel de vista previa
settings-view-hover-preview = Mostrar una vista previa al pasar el puntero
settings-view-hover-delay = La vista previa al pasar se abre tras
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = La vista previa al pasar reproduce el sonido

# §8.7 General → Context Menu.
settings-context-menu-visibility = Visibilidad
settings-context-menu-show = Mostrar
settings-context-menu-shift = Mostrar solo al mantener Mayús
settings-context-menu-hide = Ocultar
settings-context-menu-command = Macro de comando
settings-context-menu-open-folders = Abrir (carpetas)
settings-context-menu-open-files = Abrir (archivos)
settings-context-menu-open-path = Abrir ruta
settings-context-menu-explore = Explorar
settings-context-menu-explore-path = Explorar ruta
settings-context-menu-copy-name = Copiar el nombre al portapapeles
settings-context-menu-copy-path = Copiar la ruta al portapapeles
settings-context-menu-copy-full-name = Copiar el nombre completo al portapapeles
settings-context-menu-reveal = Mostrar en Freally Sourcerer
settings-context-menu-send-to = Enviar a Freally Sourcerer (ruta)

# §8.8 General → Fonts & Colors.
settings-fc-font = Fuente
settings-fc-size = Tamaño
settings-fc-state-normal = Normal
settings-fc-state-highlighted = Resaltado
settings-fc-state-current-sort = Orden actual
settings-fc-state-current-sort-h = Orden actual (resaltado)
settings-fc-state-selected = Seleccionado
settings-fc-state-selected-h = Seleccionado (resaltado)
settings-fc-state-inactive-selected = Seleccionado inactivo
settings-fc-state-inactive-selected-h = Seleccionado inactivo (resaltado)
settings-fc-foreground = Primer plano
settings-fc-background = Fondo
settings-fc-bold = Negrita
settings-fc-italic = Cursiva
settings-fc-default = Predeterminado
settings-fc-per-lens-accent = Color de acento por lente
settings-fc-theme-inherit = Invertir colores personalizados al cambiar de tema

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Tecla de acceso global
settings-keyboard-hotkey-unavailable = { $chord } no se puede usar: otro programa o el sistema ya lo usa.
settings-keyboard-new-window = Tecla de acceso para ventana nueva
settings-keyboard-show-window = Tecla de acceso para mostrar la ventana
settings-keyboard-toggle-window = Tecla de acceso para alternar la ventana
settings-keyboard-show-commands = Mostrar comandos que contengan
settings-keyboard-add-chord = + Añadir combinación
settings-keyboard-remove-chord = Quitar

# §8.10 History.
settings-history-search-enable = Habilitar el historial de búsqueda
settings-history-search-keep = Conservar el historial de búsqueda durante { $days } días
settings-history-run-enable = Habilitar el historial de ejecución
settings-history-run-keep = Conservar el historial de ejecución durante { $days } días
settings-history-clear-now = Borrar ahora
settings-history-privacy-mode = Modo de privacidad
settings-history-per-lens = Historial por lente

# §8.11 Indexes (top-level).
settings-ix-database-location = Ubicación de la base de datos
settings-ix-multiuser = Nombre de archivo de la base de datos multiusuario
settings-ix-compress = Comprimir la base de datos
settings-ix-recent-changes = Indexar cambios recientes
settings-ix-file-size = Indexar el tamaño de archivo
settings-ix-fast-size-sort = Orden rápido por tamaño
settings-ix-folder-size = Indexar el tamaño de carpeta
settings-ix-fast-folder-size-sort = Orden rápido por tamaño de carpeta
settings-ix-date-created = Indexar la fecha de creación
settings-ix-fast-date-created = Orden rápido por fecha de creación
settings-ix-date-modified = Indexar la fecha de modificación
settings-ix-fast-date-modified = Orden rápido por fecha de modificación
settings-ix-date-accessed = Indexar la fecha de acceso
settings-ix-fast-date-accessed = Orden rápido por fecha de acceso
settings-ix-attributes = Indexar los atributos
settings-ix-fast-attributes = Orden rápido por atributos
settings-ix-fast-path-sort = Orden rápido por ruta
settings-ix-fast-extension-sort = Orden rápido por extensión
settings-ix-force-rebuild = Forzar reconstrucción
settings-ix-compact = Compactar el índice
settings-ix-verify = Verificar el índice
settings-ix-integrity-policy = Política de integridad del índice
settings-ix-memory-budget = Presupuesto de memoria para el indexador
settings-ix-throttle = Limitación de la indexación en segundo plano

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Incluir automáticamente los nuevos volúmenes fijos
settings-vol-auto-removable = Incluir automáticamente los nuevos volúmenes extraíbles
settings-vol-detected = Volúmenes detectados
settings-vol-include = Incluir en el índice
settings-vol-include-only = Incluir solo (glob/regex)
settings-vol-enable-usn = Habilitar el diario USN
settings-vol-enable-fsevents = Habilitar el flujo FSEvents
settings-vol-enable-inotify = Habilitar inotify (o fanotify si hay privilegios elevados)
settings-vol-buffer = Tamaño del búfer del diario (KB)
settings-vol-allocation-delta = Delta de asignación (KB)
settings-vol-load-recent = Cargar los cambios recientes del diario al iniciar
settings-vol-monitor = Supervisar cambios
settings-vol-recreate-journal = Recrear el diario
settings-vol-reset-stream = Restablecer el flujo FSEvents
settings-vol-upgrade-fanotify = Actualizar a fanotify (polkit)
settings-vol-remove = Quitar

# §8.13 Indexes → Folders.
settings-folders-watched = Carpetas supervisadas
settings-folders-add = Añadir…
settings-folders-rescan-now = Volver a escanear ahora
settings-folders-rescan-all = Volver a escanear todo ahora
settings-folders-monitor = Intentar supervisar cambios
settings-folders-buffer = Tamaño del búfer
settings-folders-rescan-on-full = Volver a escanear cuando el búfer se llene

# §8.14 Indexes → File Lists.
settings-flists-add = Añadir…
settings-flists-monitor = Supervisar cambios
settings-flists-editor = Editor de listas de archivos…
settings-flists-format = Formato de la lista de archivos
settings-flists-format-text = Texto (una ruta por línea)
settings-flists-format-json = JSON (con metadatos)
settings-flists-format-srcb = Paquete de Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Excluir los archivos y carpetas ocultos
settings-exclude-system = Excluir los archivos y carpetas del sistema
settings-exclude-list-en = Habilitar la lista de exclusión
settings-exclude-folders = Excluir carpetas
settings-exclude-include-only-files = Incluir solo archivos (glob)
settings-exclude-files = Excluir archivos (glob)
settings-exclude-os-recommended = Aplicar las exclusiones recomendadas por el sistema
settings-exclude-by-class = Excluir por clase de extensión

# §8.16 Lenses → Filename.
settings-lf-trigram = Agresividad del prefiltro de trigramas
settings-lf-suffix-mem = Presupuesto de memoria del arreglo de sufijos
settings-lf-wildcard-limit = Límite de expansión de comodines
settings-lf-regex-timeout = Tiempo de espera de la expresión regular

# §8.17 Lenses → Content.
settings-lc-enable = Habilitar la lente de contenido
settings-lc-time-budget = Presupuesto de tiempo por documento
settings-lc-mem-ceiling = Límite de memoria por documento
settings-lc-snippet-len = Longitud del fragmento
settings-lc-stop-words = Idioma de las palabras vacías
settings-lc-re-extract = Volver a extraer al cambiar la configuración
settings-lc-verify-blobs = Verificar las sumas de comprobación del texto extraído al leer

# §8.18 Lenses → Audio.
settings-la-enable = Habilitar la lente de audio
settings-la-lufs-ref = Estándar de referencia LUFS
settings-la-peak-compute = Calcular el pico mediante
settings-la-silence-thresh = Umbral de silencio
settings-la-re-extract-modify = Volver a extraer en el evento de modificación

# §8.19 Lenses → Similarity.
settings-ls-enable = Habilitar la lente de similitud
settings-ls-sig-size = Tamaño de la firma MinHash (k)
settings-ls-bands = Bandas LSH
settings-ls-recall = Umbral de exhaustividad
settings-ls-result-cap = Tope de resultados

# §8.20 Lenses → Custom.
settings-custom-registry = Registro
settings-custom-trust = Confianza
settings-custom-refresh-hashes = Actualizar los hashes

# §8.21-§8.22 Network.
settings-net-bind = Escuchar en la dirección
settings-net-port = Escuchar en el puerto
settings-net-token-regen = Crear un token nuevo

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Actualización automática
settings-privacy-prerelease = Canal de versiones preliminares
settings-privacy-network-policy = Política de llamadas de red

# §8.24 Logs & Debug.
settings-logs-level = Nivel de registro
settings-logs-location = Ubicación del archivo de registro
settings-logs-retention = Retención de registros
settings-logs-debug-overlay = Mostrar la superposición de depuración
settings-logs-open-folder = Abrir la carpeta de registros
settings-logs-export-bundle = Exportar el paquete de diagnóstico

# §8.25 Backup, Export, Reset.
settings-backup-export = Exportar la configuración
settings-backup-import = Importar la configuración
settings-backup-export-bookmarks = Exportar el paquete de marcadores
settings-backup-import-bookmarks = Importar el paquete de marcadores
settings-backup-reset-all = Restablecer toda la configuración a los valores predeterminados

# §8.26 Locale.
settings-locale-current = Configuración regional actual
settings-locale-rtl-preview = Vista previa de derecha a izquierda
settings-locale-date-format = Formato de fecha
settings-locale-number-format = Formato de número

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Licencia
settings-about-credits = Créditos
settings-about-notices = Avisos de código abierto

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Asistente de primera ejecución
wizard-step-of-total = Paso { $step } de { $total }
wizard-roots-hint = Añade las carpetas o volúmenes que quieres que Freally Sourcerer supervise. Puedes cambiarlo más adelante en la configuración de Índices.
wizard-browse = Examinar…
wizard-roots-placeholder = …o pega una ruta
wizard-roots-add = Añadir
wizard-roots-remove = Quitar
wizard-roots-empty = Aún no se ha configurado ninguna raíz.
wizard-locale-hint = Freally Sourcerer está disponible en 18 idiomas. Puedes cambiarlo más adelante.
wizard-theme-hint = El sistema sigue la configuración de apariencia de tu sistema operativo.
wizard-back = Atrás
wizard-next = Siguiente

# Status bar polish.
statusbar-hotkey-hint = Tecla de acceso: { $hotkey }
statusbar-cycle-theme = Alternar tema
statusbar-indexed-suffix = indexados

# Results / lenses.
lens-expand = Expandir la lente
lens-collapse = Contraer la lente
lens-no-matches = No hay coincidencias en esta lente.

# Preview pane.
preview-header = Vista previa
preview-loading = Cargando…
preview-select-file = Selecciona un archivo para ver la vista previa.
preview-unavailable = No hay vista previa disponible

# Bookmarks.
bookmarks-label = ★ Marcadores
bookmarks-empty-hint = Aún no hay marcadores. Pulsa Ctrl+D para guardar la consulta actual.
bookmarks-organize-title = Organizar marcadores
bookmarks-organize-empty = Aún no hay marcadores.
bookmarks-rename = Cambiar nombre
bookmarks-close = Cerrar

# Settings tree extras.
settings-group-history = Historial
settings-group-privacy = Privacidad y actualizaciones
settings-group-logs = Registros y depuración
settings-group-backup = Copia de seguridad, exportación y restablecimiento
settings-tree-custom-lens = Personalizada
settings-unsaved-changes = cambios sin guardar

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Cerrar
about-notices = Avisos de terceros

# Connect endpoint dialog.

# UI panel.
ui-hint = Tema, integración con la bandeja / barra de menús, búsqueda mientras escribes, densidad de filas. Paridad directa con voidtools-Everything más las funciones añadidas de Freally Sourcerer marcadas con (+).
ui-section-theme = Tema
ui-theme-system-default = Sistema (predeterminado)
ui-section-tray = Bandeja / barra de menús
ui-section-search-behavior = Comportamiento de búsqueda
ui-section-result-rows = Filas de resultados
ui-single-click-system-default = Configuración del sistema (predeterminado)
ui-single-click-always = Siempre con un solo clic
ui-single-click-always-double = Siempre con doble clic
ui-underline-always = Siempre
ui-underline-on-hover = Al pasar el cursor
ui-underline-never = Nunca

# Home panel.
home-hint = Valores predeterminados cargados al iniciar la aplicación: cada menú desplegable puede mantener «Usar el último valor» o fijar un valor concreto. La visibilidad de las lentes y los límites de resultados son funciones añadidas de Freally Sourcerer (+).
home-section-match = Valores predeterminados de coincidencia
home-section-search-sort = Valores predeterminados de búsqueda y orden
home-search-placeholder = Vacío de forma predeterminada
home-section-index = Origen del índice
home-file-list-path = Ruta de la lista de archivos
home-https-endpoint = URL del extremo de la API HTTPS
home-endpoint-token = Token (se muestra la huella)

# Backup panel.
backup-section-settings = Configuración (+)
backup-section-bookmarks = Marcadores + extractores personalizados (+)
backup-section-reset = Restablecer
backup-toast-exported = Configuración exportada a { $path }
backup-toast-export-failed = Error al exportar: { $error }
backup-toast-imported = Configuración importada
backup-toast-import-failed = Error al importar: { $error }
backup-toast-bookmarks-exported = Marcadores exportados
backup-toast-bookmarks-export-failed = Error al exportar los marcadores: { $error }
backup-toast-bookmarks-imported = Marcadores importados
backup-toast-bookmarks-import-failed = Error al importar los marcadores: { $error }
backup-confirm-reset = ¿Restablecer toda la configuración a los valores predeterminados? Esta acción no se puede deshacer (el cuadro de diálogo permanece abierto).
backup-confirm-import-commands = Este archivo de configuración añade comandos personalizados que pueden ejecutar programas en su equipo: { $programs }. ¿Importarlos?
backup-toast-reset = Se ha restablecido toda la configuración

# Keyboard panel.
keyboard-section-global = Teclas de acceso globales
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Comandos
keyboard-placeholder-command = id de comando (p. ej. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Historial de búsqueda
history-section-run = Historial de ejecución
history-section-privacy = Privacidad (+)
history-record-filename = Registrar el historial de la lente de nombre de archivo
history-record-content = Registrar el historial de la lente de contenido
history-record-audio = Registrar el historial de la lente de audio
history-record-similarity = Registrar el historial de la lente de similitud

# Locale panel.
locale-section-language = Idioma (+)
locale-section-time-date = Hora / fecha (+)
locale-date-os = Predeterminado del sistema
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Personalizado
locale-date-custom-format = Formato personalizado
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Números (+)
locale-number-os = Predeterminado del sistema
locale-number-custom = Personalizado
locale-thousands-sep = Separador de miles
locale-decimal-sep = Separador decimal

# Folders panel.
folders-hint = Carpetas supervisadas adicionales más allá de los volúmenes predeterminados.
folders-list-title = Carpetas supervisadas
folders-empty = Aún no se ha añadido ninguna carpeta.
folders-remove = Quitar
folders-section-title-dynamic = Configuración de { $path }
folders-section-schedule = Programación de reescaneo
folders-schedule-daily = Cada día a las HH:MM
folders-schedule-hours = Cada N horas
folders-schedule-minutes = Cada N minutos
folders-minutes = Minutos
folders-network-note = Una carpeta en otro equipo: no tiene un diario de cambios que este PC pueda leer, así que se vuelve a escanear según su programación (cada 30 minutos salvo que lo cambies), nunca se vigila.
folders-schedule-never = Nunca
folders-hour = Hora
folders-minute = Minuto
folders-hours = Horas
folders-id-label = ID de carpeta (solo lectura)
folders-select-prompt = Selecciona una carpeta para configurarla.
folders-section-extras = Extras de Freally Sourcerer (+)
folders-extras-note = El reescaneo al reanudar tras la suspensión está habilitado de forma predeterminada en esta versión; la opción se sumará a los controles a nivel de carpeta en la fase de pulido de la Phase 13.

# Volumes panel.
volumes-hint = Equivalente multiplataforma de los paneles NTFS / ReFS de voidtools-Everything. Detecta automáticamente NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Inclusión automática
volumes-list-title = Volúmenes detectados
volumes-detecting = Detectando…
volumes-empty = No se han detectado volúmenes.
volumes-select-prompt = Selecciona un volumen para configurarlo.

# About panel polish.
about-section-version = Versión (+)
about-section-license = Licencia (+)
about-license-text = Software libre bajo la GNU AGPL, versión 3. Hay una licencia comercial disponible a petición.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Créditos (+)
about-credits-inspired = Inspirado en Everything de voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Repositorio del proyecto

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Contiene comandos para trabajar con Freally Sourcerer.
menu-file-new-window = Nueva ventana de búsqueda
menu-file-open-list = Abrir lista de archivos…
menu-file-close-list = Cerrar lista de archivos
menu-file-close = Cerrar
menu-file-export-results = Exportar resultados…
menu-file-exit = Salir

# Edit menu.
menu-edit-hint = Contiene comandos para editar los resultados de búsqueda.
menu-edit-cut = Cortar
menu-edit-copy = Copiar
menu-edit-paste = Pegar
menu-edit-copy-to-folder = Copiar a la carpeta…
menu-edit-move-to-folder = Mover a la carpeta…
menu-edit-select-all = Seleccionar todo
menu-edit-invert-selection = Invertir la selección
menu-edit-delete = Eliminar…
menu-edit-select-dupes = Seleccionar duplicados
menu-edit-keep-oldest = Conservar el más antiguo
menu-edit-keep-newest = Conservar el más reciente
menu-edit-keep-shortest = Conservar la ruta más corta
delete-confirm-bin-one = ¿Mover este archivo a la Papelera de reciclaje?
delete-confirm-bin-many = ¿Mover estos { $count } archivos a la Papelera de reciclaje?
delete-confirm-trash-one = ¿Mover este archivo a la Papelera?
delete-confirm-trash-many = ¿Mover estos { $count } archivos a la Papelera?
menu-edit-advanced = Avanzado
menu-edit-copy-full-name = Copiar el nombre completo
menu-edit-copy-path = Copiar la ruta
menu-edit-copy-filename = Copiar el nombre de archivo
menu-edit-copy-as-json = Copiar como JSON
menu-edit-copy-with-metadata = Copiar con metadatos

# View menu.
menu-view-hint = Contiene comandos para manipular la vista.
menu-view-filters = Filtros
menu-view-preview = Vista previa
menu-view-status-bar = Barra de estado
menu-view-thumbs-xl = Miniaturas extragrandes
menu-view-thumbs-l = Miniaturas grandes
menu-view-thumbs-m = Miniaturas medianas
menu-view-details = Detalles
menu-view-window-size = Tamaño de la ventana
menu-view-window-size-hint = Contiene comandos para ajustar el tamaño de la ventana.
menu-view-window-small = Pequeña
menu-view-window-medium = Mediana
menu-view-window-large = Grande
menu-view-window-auto = Ajuste automático
menu-view-zoom = Zoom
menu-view-zoom-hint = Contiene comandos para ajustar el tamaño de la fuente y los iconos.
menu-view-zoom-in = Acercar
menu-view-zoom-out = Alejar
menu-view-zoom-reset = Restablecer
menu-view-sort-by = Ordenar por
menu-view-sort-by-hint = Contiene comandos para ordenar la lista de resultados.
menu-view-sort-name = Nombre
menu-view-sort-path = Ruta
menu-view-sort-size = Tamaño
menu-view-sort-ext = Extensión
menu-view-sort-type = Tipo
menu-view-sort-modified = Fecha de modificación
menu-view-sort-attributes = Atributos
menu-view-sort-run-count = Recuento de ejecuciones
menu-view-sort-run-date = Fecha de ejecución
menu-view-sort-length = Duración
menu-view-sort-similarity = Puntuación de similitud
menu-view-sort-asc = Ascendente
menu-view-sort-desc = Descendente
menu-view-go-to = Ir a
menu-view-refresh = Actualizar
menu-view-theme = Tema
menu-view-theme-hint = Cambia entre los temas del sistema, claro u oscuro.
menu-view-lenses = Lentes
menu-view-lenses-hint = Activa o desactiva la visibilidad de cada lente en la lista de resultados.
menu-view-on-top = Encima
menu-view-on-top-hint = Contiene comandos para mantener esta ventana encima de las demás.
menu-view-on-top-never = Nunca
menu-view-on-top-always = Siempre
menu-view-on-top-while-searching = Al buscar

# Search menu.
menu-search-hint = Contiene los conmutadores de búsqueda.
menu-search-match-case = Coincidir mayúsculas y minúsculas
menu-search-match-whole-word = Coincidir palabra completa
menu-search-match-path = Coincidir ruta
menu-search-match-diacritics = Coincidir signos diacríticos
menu-search-enable-regex = Habilitar expresiones regulares
menu-search-advanced = Búsqueda avanzada…
menu-search-add-to-filters = Añadir a los filtros…
menu-search-organize-filters = Organizar los filtros…
menu-search-filter-everything = Everything
menu-search-filter-archive = Comprimido (archivo)
menu-search-filter-folder = Carpeta
menu-search-filter-custom = Filtro personalizado…

# Bookmarks menu.
menu-bookmarks-hint = Contiene comandos para trabajar con marcadores.
menu-bookmarks-add = Añadir a marcadores
menu-bookmarks-organize = Organizar marcadores…

# Tools menu.
menu-tools-hint = Contiene comandos de herramientas.
menu-tools-connect = Conectar con otro Sourcerer…
menu-tools-disconnect = Desconectar del otro Sourcerer
menu-tools-file-list-editor = Editor de listas de archivos…
menu-tools-index-maintenance = Mantenimiento del índice
menu-tools-index-maintenance-hint = Herramientas de mantenimiento del índice.
menu-tools-verify-index = Verificar el índice…
menu-tools-compact-index = Compactar el índice…
menu-tools-rebuild-index = Forzar la reconstrucción del índice…
menu-tools-custom-extractor = Administrador de extractores personalizados…
menu-tools-custom-extractor-hint = Administra los extractores personalizados aislados con Wasm.
menu-tools-options = Opciones…

# Help menu.
menu-help-hint = Contiene comandos de ayuda.
menu-help-help = Ayuda de Freally Sourcerer
menu-help-search-syntax = Sintaxis de búsqueda
menu-help-regex-syntax = Sintaxis de expresiones regulares
menu-help-audio-ref = Referencia de modificadores de audio
menu-help-similarity-ref = Referencia de modificadores de similitud
menu-help-cli-options = Opciones de línea de comandos
menu-help-website = Sitio web de Freally Sourcerer
menu-help-check-updates = Buscar actualizaciones…
menu-help-sponsor = Patrocinar / Donar
menu-help-about = Acerca de Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Nombre
column-path = Ruta
column-size = Tamaño
column-modified = Modificado
column-type = Tipo
column-ext = Ext
column-sort-by = Ordenar por { $name }
column-resize = Cambiar el tamaño de la columna { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Comportamiento
section-rendering = Representación
section-status-bar = Barra de estado
section-display-format = Formato de visualización
section-loading-priority = Prioridad de carga
section-compatibility = Compatibilidad
section-storage = Almacenamiento
section-index-fields = Campos del índice
section-maintenance = Mantenimiento
section-logging = Registro
section-tools = Herramientas
section-privacy = Privacidad
section-auto-update = Actualización automática (+)
section-bind = Servidor
section-lens = Lente
section-budgets = Presupuestos
section-other = Otros
section-per-format-mode = Modo por formato
section-loudness = Sonoridad
section-tuning = Ajuste (+)
section-minhash-lsh = Parámetros de MinHash + LSH (+)
section-top-level = Nivel superior
section-file-globs = Globs de archivos
section-file-list-settings = Configuración de la lista de archivos seleccionada
section-editor-format = Editor + formato (E + +)
section-api-server = PC conectados
section-freally-extras = Extras de Freally Sourcerer (+)
section-freally-additions = Funciones añadidas de Freally Sourcerer (+)
section-freally-extensions = Extensiones de Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Usar el último valor
opt-use-last-value-default = Usar el último valor (predeterminado)
opt-low = Baja
opt-normal-default = Normal (predeterminado)
opt-high = Alta
opt-disabled = Deshabilitado
opt-off = Desactivado
opt-on-battery = Con batería
opt-always = Siempre
opt-clamp-default = Fijar (predeterminado)
opt-wrap = Ajustar
opt-none = Ninguno
opt-strict-refuse = Estricto (rechazar consultas si hay corrupción)
opt-lenient-warn = Flexible (avisar pero consultar)
opt-system-default = Predeterminado del sistema
opt-drag-select = Selección por arrastre
opt-auto-binary = Automático (binario)
opt-auto-decimal = Automático (decimal)

# Unit suffixes shown next to number inputs.
unit-days = días
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Inmediato
opt-lazy-default = Diferido (predeterminado)
opt-on = Activado
opt-on-default = Activado (predeterminado)
opt-all = Todos
opt-weekly = Semanal
opt-monthly = Mensual
opt-name-asc = Nombre asc.
opt-name-desc = Nombre desc.
opt-size-asc = Tamaño asc.
opt-size-desc = Tamaño desc.
opt-modified-asc = Fecha de modificación asc.
opt-modified-desc = Fecha de modificación desc.
opt-compact = Compacta
opt-comfortable = Cómoda
opt-details = Detalles
opt-thumbnails = Miniaturas
opt-local-db-default = Base de datos local (predeterminado)
opt-file-list = Lista de archivos
opt-https-endpoint = Extremo de la API HTTPS
opt-right-default = Derecha (predeterminado)
opt-bottom = Abajo
opt-or-and-default = OR > AND (predeterminado)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (predeterminado)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Cine de difusión (-23)
opt-true-peak = Pico real (sobremuestreo 4×, predeterminado)
opt-sample-peak = Pico de muestra
opt-auto-per-doc = Automático (por documento)
opt-log-error = Error
opt-log-warn = Advertencia
opt-log-info-default = Información (predeterminado)
opt-log-debug = Depuración
opt-log-trace = Traza


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } copias · { $bytes }
dupe-group-same-contents = Mismo contenido · { $size }
status-comparing-contents = Comparando contenido: { $done } de { $total } archivos
status-file-list = Lista de archivos: { $name }
status-file-list-truncated = Mostrando las primeras 5000 entradas
refine-label = Dentro de resultados
refine-input-label = Acotar los resultados actuales
refine-placeholder = Escribe para acotar, Intro para añadir
refine-count = { $shown } de { $total }
refine-remove-chip = Quitar el filtro { $term }
refine-clear = Limpiar
refine-close = Cerrar la barra de refinamiento
menu-search-within-results = Buscar dentro de los resultados
ctx-menu-label = Acciones del resultado
ctx-open = Abrir
ctx-reveal = Mostrar en el gestor de archivos
ctx-view-hits = Ver coincidencias en contexto
ctx-open-with = Abrir con
ctx-open-with-none = No hay aplicaciones registradas
ctx-loading = Cargando…
ctx-copy-contents = Copiar contenido
ctx-copy-as-file = Copiar como archivo
ctx-copy-path-list = Copiar lista de rutas
ctx-quote-lines = Una por línea
ctx-quote-quoted = Entre comillas
ctx-quote-space = Separadas por espacios
ctx-quote-escaped = Escapadas para shell
ctx-terminal-here = Abrir terminal aquí
ctx-delete = Eliminar…
verb-failed = { $verb } falló: { $error }
hitviewer-title = Coincidencias en { $name }
hitviewer-no-matches = Sin coincidencias
hitviewer-match-position = Coincidencia { $current } de { $total }
hitviewer-prev = Anterior
hitviewer-next = Siguiente
hitviewer-loading = Extrayendo…
hitviewer-extractor = Extraído por { $id }
hitviewer-truncated = Documento truncado para su visualización
hitviewer-keys = F3 siguiente · Mayús+F3 anterior · Esc cerrar
close = Cerrar
toast-dismiss = Descartar
toast-file-list-opened = Se abrió { $name } — { $count } entradas
toast-file-list-open-failed = No se pudo abrir la lista de archivos: { $error }
toast-export-done = Se exportaron { $written } resultados como { $format }
toast-export-lossy = Se exportaron { $written } de { $total } resultados como { $format }
toast-export-failed = Error al exportar: { $error }
toast-search-failed = Error al buscar: { $error }
toast-new-window-failed = No se pudo abrir una nueva ventana de búsqueda: { $error }
toast-settings-save-failed = No se pudieron guardar los ajustes: { $error }
toast-settings-reset-failed = No se pudieron restaurar los valores predeterminados: { $error }
toast-index-root-failed = No se pudo añadir { $path } al índice: { $error }
report-button = Informar
report-unavailable = No se pudo abrir la página del informe.
report-crashed = Freally Sourcerer se cerró inesperadamente la última vez.
report-dismiss = Descartar
settings-privacy-reports = Los informes de errores solo se ofrecen cuando Freally Sourcerer falla o se cierra inesperadamente. «Informar» abre la página de informes en freallyproducts.com en tu navegador y muestra exactamente lo que contiene el informe: dónde falló la app, la versión de la app y tu sistema operativo, y de cada ruta de archivo solo queda el nombre del archivo. No se envía nada a menos que lo envíes tú desde esa página.
logs-crash-drills = Pruebas de informe de fallo
logs-simulate-crash = Simular un informe de fallo
logs-force-crash = Forzar un fallo de prueba y salir
updates-check-now = Buscar actualizaciones ahora
updates-checking = Comprobando…
updates-last-checked = Última comprobación
updates-never-checked = Nunca
updates-current = Estás usando la última versión ({ $current }).
updates-available = La versión { $version } está disponible. Estás usando { $current }.
updates-confirm-title = Instalar actualización
updates-confirm-body = Freally Sourcerer { $version } está disponible.\n\nEstás usando { $current }. ¿Quieres cerrar Freally Sourcerer e instalar la nueva versión ahora?
updates-confirm-yes = Sí, instalar
updates-confirm-no = Ahora no
updates-installing = Descargando e instalando { $version }… Freally Sourcerer se cerrará.
updates-failed = Error al actualizar: { $error }
updates-notes-heading = Novedades
toast-copied-paths = Se copiaron { $count } rutas
toast-copied-contents = Se copió el contenido de { $name }
toast-copied-files = Se copiaron { $count } archivos
settings-node-custom-commands = Comandos personalizados
settings-custom-commands-hint = Los comandos que añadas aquí aparecen en el menú contextual de los resultados. Usa { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } y { "{" }ext{ "}" } en los argumentos.
settings-custom-commands-empty = Todavía no hay comandos personalizados.
settings-custom-commands-unnamed = Comando sin nombre
settings-custom-commands-name = Nombre
settings-custom-commands-program = Programa
settings-custom-commands-args = Argumentos
settings-custom-commands-extensions = Solo para las extensiones
settings-custom-commands-add = Añadir comando
did-you-mean-label = Quizás quisiste decir
menu-search-match-phonetic = Coincidir fonética CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Estado del índice…
health-title = Estado del índice
health-loading = Leyendo el estado del índice…
health-all-good = Todas las ubicaciones vigiladas están al día.
health-no-watched-roots = Todavía no se indexa ninguna carpeta.
health-col-volume = Ubicación
health-col-status = Estado
health-col-lag = Retraso
health-col-last-event = Último cambio
health-col-applied = Aplicados
health-col-dropped = Descartados
health-col-queue = Cola
health-status-live = En vivo
health-status-scan-only = Solo escaneo
health-lag-value = { $last } ms (máx. { $max } ms)
health-no-events-yet = Aún sin cambios
health-never = Nunca
health-ago = hace { $secs } s
health-legend = El retraso es el tiempo entre un cambio en el disco y su aparición en los resultados. «Aplicados» cuenta los eventos indexados, con los eventos fusionados entre paréntesis.
health-extraction-untracked = La cola de extracción de contenido aún no se supervisa.
health-extraction-backlog = Cola de extracción de contenido: { $count }
health-fix-rebuild = Reconstruir índice
health-advice-journal-stream-reset = El sistema operativo descartó el flujo de cambios de { $root }. Los cambios ocurridos mientras tanto faltan en el índice; reconstruirlo los recupera.
health-advice-events-dropped = { $count } cambios en { $root } llegaron más rápido de lo que se podían indexar y se descartaron. Reconstruir el índice los recupera.
health-advice-not-monitoring = Los cambios en { $root } no se están vigilando, así que los resultados solo se actualizan al volver a escanear la carpeta.
health-advice-high-lag = Los cambios en { $root } tardan hasta { $count } ms en aparecer en los resultados.
health-advice-queue-saturated = La cola de cambios de { $root } está casi llena ({ $count } en espera); podrían empezar a descartarse cambios.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = sin conexión — { $name }
results-similarity-score = similitud { $score }
results-offline-badge-title = La unidad donde está este archivo no está conectada. La entrada procede del catálogo que Freally Sourcerer guarda de ese dispositivo.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Deshacer
menu-edit-redo = Rehacer
menu-edit-bulk-rename = Renombrar…
rename-title = Renombrar { $count } seleccionados
rename-find = Buscar
rename-replace = Reemplazar por
rename-use-regex = Expresión regular
rename-ignore-case = Ignorar mayúsculas
rename-part = Aplicar a
rename-part-stem = Nombre sin extensión
rename-part-full = Nombre completo
rename-case = Mayúsculas
rename-case-none = Sin cambios
rename-case-lower = minúsculas
rename-case-upper = MAYÚSCULAS
rename-case-title = Tipo Título
rename-counter-start = Contador desde
rename-hint = Use { "{" }n{ "}" } para un contador y { "{" }n:03{ "}" } para rellenarlo. Con expresiones regulares, $1 inserta un grupo.
rename-col-before = Antes
rename-col-after = Después
rename-col-status = Estado
rename-status-ok = Se renombrará
rename-status-unchanged = Sin cambios
rename-status-invalid = Nombre no válido
rename-status-collision = Dos archivos tendrían el mismo nombre
rename-status-exists = Ya hay un archivo con ese nombre
rename-invalid-empty = El nombre quedaría vacío
rename-invalid-path-separator = El nombre no puede contener separadores de carpeta
rename-invalid-dot-name = El nombre no puede ser . ni ..
rename-invalid-forbidden-character = El nombre contiene un carácter no permitido
rename-invalid-reserved-name = El nombre está reservado por el sistema
rename-invalid-bad-pattern = El patrón de búsqueda no es válido
rename-summary = Se renombrarán { $count } archivos.
rename-blocked = Corrija las filas marcadas antes de renombrar. Hasta entonces no se cambia nada.
rename-apply = Renombrar
rename-toast-done = { $count } archivos renombrados
rename-nothing-selected = Seleccione primero algunos resultados.
ops-toast-undone = Deshecho — { $count } archivos restaurados
ops-toast-redone = Rehecho — { $count } archivos renombrados de nuevo
about-portable-on = El modo portátil está activado
about-portable-hint = Tu índice, ajustes y marcadores permanecen en esta carpeta. No se escribe nada en este equipo.
settings-results-natural-sort = Orden natural (file2 antes que file10)
menu-search-ignore-punctuation = Ignorar puntuación
menu-search-ignore-whitespace = Ignorar espacios
regex-builder-title = Constructor de expresiones regulares
regex-builder-placeholder = Escribe un patrón, p. ej. ^informe-\d+
regex-builder-match-count = { $matched } de { $total } nombres mostrados coinciden
regex-builder-no-results = Haz una búsqueda primero: el constructor prueba tu patrón con los nombres en pantalla.
regex-builder-cheatsheet = Chuleta
regex-builder-flavor-note = Sintaxis de Rust. Sin retrorreferencias ni anticipación: el motor de búsqueda no las admite.
regex-builder-use = Usar este patrón
regex-cheat-any = Cualquier carácter
regex-cheat-classes = Dígito, carácter de palabra, espacio
regex-cheat-set = Uno del conjunto, o ninguno del conjunto
regex-cheat-repeat = Cero o más, uno o más, opcional
regex-cheat-count = Exactamente, al menos, o un intervalo
regex-cheat-anchor = Inicio y final del nombre
regex-cheat-alt = Uno u otro
regex-cheat-inline-flag = Ignorar mayúsculas desde aquí
regex-cheat-noncapturing = Agrupar sin capturar
regex-cheat-escape = Escapar un carácter especial
quicklook-title = Vista previa grande
quicklook-position = { $at } de { $total }
quicklook-hint = Las flechas recorren los resultados · Espacio o Esc cierra
quicklook-open-native = Abrir en Vista rápida de macOS
menu-view-sidebar = Barra lateral
sidebar-title = Barra lateral
sidebar-bookmarks = Marcadores
sidebar-filters = Filtros
sidebar-volumes = Volúmenes
sidebar-recent = Búsquedas recientes
sidebar-no-bookmarks = Aún no hay marcadores
sidebar-no-volumes = No hay volúmenes indexados
sidebar-no-recent = Nada todavía
sidebar-clear-recent = Borrar
menu-tools-permission-health = Estado de permisos…
permissions-title = Estado de permisos
permissions-all-clear = Todo lo que pediste indexar se pudo leer.
permissions-summary = No se pudieron leer { $denied } carpetas por acceso denegado, y { $other } fallaron por otros motivos. Los archivos que contienen no están en el índice y no aparecerán en los resultados.
permissions-truncated = Se contaron { $dropped } más que no se listan.
permissions-how-to-fix = Cómo solucionarlo
permissions-by-volume = Dónde
permissions-group-counts = { $denied } denegadas · { $other } otras
permissions-macos-granted = Freally Sourcerer ya tiene Acceso total al disco. Las carpetas de abajo están protegidas por otra cosa: revisa su propietario y sus permisos.
permissions-macos-steps = macOS protege estas carpetas hasta que concedas Acceso total al disco. Abre Privacidad y seguridad → Acceso total al disco, activa Freally Sourcerer, cierra y vuelve a abrir Freally Sourcerer y vuelve a escanear.
permissions-macos-open-settings = Abrir ajustes de Acceso total al disco
permissions-macos-undetermined = Freally Sourcerer no pudo determinar si ya tiene Acceso total al disco, así que quizá no sea este el problema.
permissions-linux-steps = Tu usuario no puede leer estas rutas. Revisa el propietario y el modo de la carpeta, o monta el sistema de archivos con permisos que tu cuenta pueda recorrer. Indexar rutas del sistema puede requerir que el daemon se ejecute con privilegios elevados.
permissions-windows-steps = Una regla de acceso de Windows deniega tu cuenta. Abre Propiedades → Seguridad de la carpeta para ver qué regla se aplica, o ejecuta el servicio de índice como un usuario que pueda leerla.
permissions-generic-steps = El sistema operativo se negó a leer estas rutas. Revisa sus permisos.
status-paths-skipped = { $count } carpetas omitidas
media-open-externally = Abrir en el reproductor del sistema
media-play-pause = Reproducir o pausar
media-seek = Buscar
media-loop = Repetir
media-volume = Volumen

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — la lente de propiedades. Los nombres de propiedad se derivan de la clave del registro y no se traducen.
lens-property = Propiedades
settings-lp-blurb = Lee las cabeceras de los archivos — dimensiones de imagen, EXIF, autores de documentos, arquitectura de binarios — la primera vez que una consulta pregunta por ellos, y guarda la respuesta hasta que el archivo cambie.
settings-lp-enable = Activar la lente de propiedades
settings-lp-budget = Tiempo máximo de extracción por archivo
section-lp-groups = Grupos de propiedades
section-lp-columns = Columnas
settings-lp-auto-layouts = Cambiar las columnas automáticamente al elegir un solo tipo
section-lp-sqlite = Bases de datos SQLite
settings-lp-sqlite-blurb = Los nombres de tablas y columnas siempre se indexan. El contenido de las filas no, salvo que active esto: una base de datos en la carpeta de descargas son los datos de la aplicación de alguien.
settings-lp-sqlite-rows = Indexar las primeras filas de las columnas de texto
column-add = Añadir columna
column-remove = Quitar la columna { $name }
stats-title = Estadísticas de resultados
stats-open-hint = Mostrar estadísticas de estos resultados
stats-loading = Resumiendo…
stats-failed = No se pudieron resumir estos resultados: { $error }
stats-truncated = Se contaron las primeras 200 000 coincidencias; cada cifra de abajo es un mínimo.
stats-files = Archivos
stats-folders = Carpetas
stats-total-bytes = Tamaño total
stats-dupe-groups = Grupos de duplicados
stats-dupe-freed = Liberado al conservar uno de cada
stats-extremes = Extremos
stats-largest = El mayor
stats-oldest = El más antiguo
stats-newest = El más reciente
stats-by-kind = Por tipo
stats-by-extension = Por extensión
yes = Sí
no = No

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Ancho
property-height = Alto
property-dimensions = Dimensiones
property-aspect-ratio = Relación de aspecto
property-orientation = Orientación
property-megapixels = Megapíxeles
property-bit-depth = Profundidad de bits
property-color-space = Espacio de color
property-has-alpha = Con transparencia
property-animated = Animado
property-frame-count = Número de fotogramas
property-progressive = Progresivo
property-icc-profile = Perfil ICC
property-date-taken = Fecha de captura
property-camera-make = Marca de la cámara
property-camera-model = Modelo de la cámara
property-iso = ISO
property-aperture = Apertura
property-focal-length = Distancia focal
property-flash = Flash
property-has-gps = Con GPS
property-video-codec = Códec de vídeo
property-container = Contenedor
property-duration = Duración
property-resolution = Resolución
property-framerate = Velocidad de fotogramas
property-video-bitrate = Tasa de bits de vídeo
property-audio-tracks = Pistas de audio
property-subtitle-tracks = Pistas de subtítulos
property-author = Autor
property-title = Título
property-subject = Asunto
property-keywords = Palabras clave
property-page-count = Número de páginas
property-word-count = Número de palabras
property-created-with = Creado con
property-binary-type = Tipo de binario
property-product-name = Nombre del producto
property-company = Empresa
property-file-version = Versión del archivo
property-product-version = Versión del producto
property-signature = Firma
property-publisher = Editor
property-package-name = Nombre del paquete
property-package-version = Versión del paquete
property-package-arch = Arquitectura del paquete
property-package-vendor = Proveedor del paquete
property-package-format = Formato del paquete
property-bundle-id = ID del paquete
property-link-target = Destino del acceso directo
property-link-args = Argumentos del acceso directo
property-link-type = Tipo de acceso directo
property-broken-link = Acceso directo roto
property-entry-count = Número de entradas
property-compression-ratio = Tasa de compresión
property-encrypted-archive = Archivo cifrado
property-multi-volume = Multivolumen
property-uncompressed-size = Tamaño sin comprimir
property-font-family = Familia tipográfica
property-font-style = Estilo de fuente
property-font-weight = Grosor de fuente
property-glyph-count = Número de glifos
property-font-scripts = Sistemas de escritura
property-font-embedding = Incrustación
property-from = De
property-mail-to = Para
property-mail-date = Fecha de envío
property-attachment-count = Número de adjuntos
property-message-count = Número de mensajes
property-table-count = Número de tablas
property-table-names = Nombres de tablas
property-column-names = Nombres de columnas
property-row-count = Número de filas
property-artist = Artista
property-album-artist = Artista del álbum
property-album = Álbum
property-genre = Género
property-year = Año
property-track = Pista
property-composer = Compositor
property-loop = Bucle
property-root-note = Nota raíz
property-tempo = Tempo
property-beats = Tiempos

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Acuerdo de licencia de usuario final
eula-version = Versión { $version }
eula-intro = Revisa el acuerdo a continuación. Debes aceptarlo antes de usar Freally Sourcerer.
eula-scroll-hint = Desplázate hasta el final para habilitar "Acepto".
eula-thanks = Gracias por leer.
eula-agree = Acepto
eula-decline = Rechazar y salir
eula-error = No se pudo registrar la aceptación: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimizar
titlebar-maximize = Maximizar
titlebar-restore = Restaurar
titlebar-close = Cerrar

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Vista previa de { $name }
peek-play = Reproducir

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Etiquetas…
ctx-note = Nota…
ctx-add-to-collection = Añadir a colección
ctx-new-collection = Nueva colección…
ctx-remove-from-collection = Quitar de la colección
tags-title-one = Etiquetas de { $name }
tags-title-many = Etiquetas de { $count } archivos
tags-none = Aún no hay etiquetas.
tags-remove = Quitar { $tag }
tags-keep = Conservar { $tag }
tags-add-label = Añadir etiquetas
tags-add-placeholder = trabajo, urgente
tags-hint = Separa las etiquetas con comas. Se guardan junto al índice, nunca en el archivo.
note-title = Nota de { $name }
note-label = Nota
note-hint = Una nota vacía quita la nota.
collection-new-title = Nueva colección
collection-rename-title = Cambiar el nombre de { $name }
collection-name-label = Nombre
collection-name-quote = Un nombre no puede contener comillas dobles.
collection-delete-confirm = ¿Eliminar la colección { $name }? Sus archivos se quedan donde están.
sidebar-collections = Colecciones
sidebar-no-collections = Aún ninguna: haz clic derecho en un resultado y elige Añadir a colección.
sidebar-collection-rename = Cambiar el nombre de { $name }
sidebar-collection-delete = Eliminar { $name }
annotation-failed = No guardado: { $error }
toast-tags-saved-one = Etiquetas guardadas
toast-tags-saved-many = Etiquetas guardadas en { $count } archivos
toast-note-saved = Nota guardada
toast-note-removed = Nota quitada
toast-added-to-collection = Se añadieron { $count } a { $name }
toast-removed-from-collection = Se quitaron { $count } de { $name }
toast-collection-renamed = Ahora se llama { $name }
toast-collection-deleted = Se eliminó { $name }

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Organizar las macros…
macros-title = Macros
macros-hint = Una macro representa una búsqueda: dale un nombre aquí y luego escribe ese nombre y dos puntos en una búsqueda, como work:. Escribe $1$ en su búsqueda para que acepte un valor, como by:lovelace.
macros-empty = Aún no hay macros.
macros-name = Nombre
macros-add = Añadir
macros-save = Guardar
macros-edit = Editar
macros-refused = No se guardó: { $reason }
macros-query = Buscar

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Guardar instantánea…
menu-search-snapshots = Instantáneas…
snapshots-title = Instantáneas
snapshots-save-label = Guardar la búsqueda en pantalla como
snapshots-save = Guardar instantánea
snapshots-empty = Aún no hay instantáneas.
snapshots-meta = Archivos: { $count } · tomada { $date }
snapshots-compare = Comparar con ahora
snapshots-since = Desde «{ $name }»
snapshots-added = Añadidos: { $count }
snapshots-gone = Desaparecidos: { $count }
snapshots-changed = Cambiados: { $count }
snapshots-unchanged = Nada ha cambiado desde entonces.
snapshots-refused = No se hizo: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Vigilar esta búsqueda…
monitors-title = Vigilancias
monitors-add-label = Vigilar la búsqueda en pantalla como
monitors-add = Vigilar
monitors-empty = Aún no hay vigilancias.
monitors-new-count = Nuevos: { $count }
monitors-paused = En pausa mientras el modo de privacidad está activado
monitors-open = Abrir
monitors-opened = Nuevos desde la última vez: { $count }
monitors-none-new = Nada nuevo desde la última vez.
monitors-refused = No se hizo: { $reason }
monitors-toast = { $name }: { $count } nuevos
sidebar-monitors = Vigilancias
sidebar-no-monitors = Sin vigilancias

## Build 9 (TASK-053): file hashes
checksum-ask = Para encontrar esta suma de comprobación se leen { $files } archivos ({ $size }). ¿Leerlos ahora?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Buscar
tui-hint = ↑↓ mover · Tab siguiente lente · Enter imprimir la ruta · Esc salir
tui-type-to-search = Escribe para buscar
tui-searching = Buscando…
tui-no-matches = Sin coincidencias
tui-error = El indexador no respondió: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Catálogos
catalogues-hint = Cada unidad que Sourcerer ha indexado, conectada o no. Los archivos de una unidad desconectada siguen encontrándose; cambia el nombre de un catálogo para distinguir las unidades, u olvida una que no volverás a conectar.
catalogues-empty = Aún no se ha indexado ninguna unidad.
catalogues-online = Conectada
catalogues-offline = Desconectada
catalogues-name = Nombre
catalogues-rename = Cambiar nombre
catalogues-mount = Montada en
catalogues-last-seen = Vista por última vez
catalogues-holds = Contiene
catalogues-totals = Archivos: { $files } · { $size }
catalogues-forget = Olvidar…
catalogues-forget-plugged-in = No se puede olvidar una unidad conectada.
catalogues-forget-confirm = ¿Olvidar «{ $name }»? Sus archivos salen del índice de Sourcerer (archivos: { $files }, { $size }); los archivos de la unidad no se tocan. Si se vuelve a conectar, se indexa de nuevo.
catalogues-forgotten = Se olvidó «{ $name }» (archivos: { $files }).
catalogues-failed = No se pudieron cambiar los catálogos: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Accesibilidad
a11y-hint = Los colores que tienen un significado se repintan para el modo que elijas; cada significado lleva además una palabra o una marca.
a11y-color-vision = Visión del color
a11y-color-vision-none = Estándar
a11y-color-vision-red-green = Rojo-verde
a11y-color-vision-blue-yellow = Azul-amarillo
a11y-color-vision-mono = Monocromo
a11y-contrast = Contraste
a11y-contrast-system = Como el sistema
a11y-contrast-normal = Normal
a11y-contrast-high = Alto
a11y-motion = Movimiento
a11y-motion-system = Como el sistema
a11y-motion-on = Reducido
a11y-motion-off = Completo
a11y-text-size = Tamaño del texto

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Deja que tus otros PC de la misma red doméstica busquen en el índice de este PC. Ven los nombres de archivos y carpetas, dónde están, su tamaño y su fecha, nunca lo que hay dentro de un archivo. Solo entra un PC con una dirección de red privada que tenga el token. Nada escucha hasta que lo actives, y nada se anuncia en la red.
lan-enable = Dejar que otros PC busquen en este
lan-listening = Escuchando en { $address }.
lan-not-listening = No escucha: { $error }
lan-off = Apagado: nada escucha.
lan-started = Ahora otros PC pueden buscar en este.
lan-fingerprint = El certificado de este PC (el otro PC muestra el mismo al conectarse por primera vez):
lan-token-section = Token
lan-token-once = El token, mostrado solo esta vez. Cópialo en el otro PC:
lan-token-copy = Copiar el token
lan-token-copied = Token copiado.
lan-token-kept = Hay un token. Solo se muestra al crearlo: crea uno nuevo si lo vuelves a necesitar (el anterior deja de funcionar).
lan-token-none = Se crea un token la primera vez que lo actives.
lan-token-made = Token nuevo creado; el anterior ya no funciona.
lan-failed = Error: { $error }
lan-remotes-intro = Los PC con los que este se ha conectado y el certificado que mostró cada uno la primera vez. Olvida uno para volver a conectarte cuando haya creado un certificado nuevo.
lan-remotes-none = Ninguno todavía. Herramientas › Conectar con otro Sourcerer… conecta con uno.
lan-remotes-forget = Olvidar
lan-remotes-forget-named = Olvidar { $name }
lan-remotes-searched = en búsqueda
connect-title = Conectar con otro Sourcerer
connect-address = Dirección:
connect-token = Token:
connect-hint = La dirección del otro PC en tu red doméstica, por ejemplo 192.168.1.20 (añade :puerto si no es 7437), y el token que muestra en Opciones › Buscar desde otro PC. Deja el token vacío para un PC con el que ya te conectaste.
connect-go = Conectar
connect-trust-question = Respondió este certificado. Compáralo con el de Opciones › Buscar desde otro PC en ese PC y conéctate solo si coinciden:
connect-trust = Coinciden: conectar
connect-connected = Buscando ahora en { $name }.
connect-error-address = Eso no es una dirección.
connect-error-unreachable = No se pudo llegar: { $error }
connect-error-changed = Su certificado ha cambiado desde la última conexión. Si ese PC creó uno nuevo, olvídalo en Opciones › Otros PC y vuelve a conectarte.
connect-error-token = Se rechazó el token.
connect-error-tries = Demasiados tokens incorrectos: inténtalo de nuevo en un minuto.
connect-error-not-connected = No hay conexión con otro PC.
connect-error-refused = Se negó: { $error }
results-remote-badge = en { $name }
results-remote-badge-title = Encontrado en otro PC: se abre en ese PC, no en este
remote-open-there = { $name } está en { $pc }: ábrelo en ese PC.
