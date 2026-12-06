# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Una ricerca. Ogni sorgente. Ogni sistema operativo.
window-title = Freally Sourcerer
search-placeholder = Cerca…
about-version = Versione { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Pronto
status-indexed = Indicizzati ({ $count } file)
status-indexing = Indicizzazione… { $done }/{ $total }
status-paused = In pausa
status-error = Errore
status-result-count-one = { $count } risultato
status-result-count-many = { $count } risultati
status-selection = · { $count } selezionati
status-selection-size = Selezionati: { $size }
status-query-timing = Query: { $ms } ms
status-endpoint-local = DB locale
status-endpoint-remote = Ricerca in { $name }

menu-file = File
menu-edit = Modifica
menu-view = Visualizza
menu-search = Cerca
menu-bookmarks = Segnalibri
menu-tools = Strumenti
menu-help = Aiuto

theme-system = Sistema
theme-light = Chiaro
theme-dark = Scuro

lens-filename = Nome file
lens-content = Contenuto
lens-audio = Audio
lens-similarity = Somiglianza
lens-similarity-section = Forse intendevi

parse-error-empty = Digita una query per iniziare.
parse-error-unknown = Sintassi non riconosciuta qui.

action-open = Apri
action-reveal = Mostra nella cartella
action-copy-path = Copia percorso
action-copy-name = Copia nome
action-delete = Elimina

quick-filter-audio = Audio
quick-filter-video = Video
quick-filter-image = Immagine
quick-filter-document = Documento
quick-filter-executable = Eseguibile
quick-filter-archive = Archivio

wizard-title = Benvenuto in Freally Sourcerer
wizard-step-roots = Scegli cosa indicizzare
wizard-step-hotkey = Scegli una scorciatoia globale
wizard-step-locale = Scegli la lingua
wizard-step-theme = Scegli un tema
wizard-finish = Fine

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Opzioni
settings-search-placeholder = Cerca opzioni…
settings-restore-defaults = Ripristina predefiniti
settings-ok = OK
settings-cancel = Annulla
settings-apply = Applica

# Tree nav groups (PRD §8.1.1).
settings-group-general = Generale
settings-group-indexes = Indici
settings-group-lenses = Lenti
settings-group-network = Rete

# Tree nav leaves.
settings-node-ui = Interfaccia
settings-node-home = Home
settings-node-search = Ricerca
settings-node-results = Risultati
settings-node-view = Visualizzazione
settings-node-context-menu = Menu contestuale
settings-node-fonts-colors = Caratteri e colori
settings-node-keyboard = Tastiera
settings-node-history = Cronologia
settings-node-indexes-top = (primo livello)
settings-node-volumes = Volumi
settings-node-folders = Cartelle
settings-node-file-lists = Elenchi di file
settings-node-exclude = Esclusioni
settings-node-https-server = Cerca da un altro PC
settings-node-etp-api = Altri PC
settings-node-privacy = Privacy e aggiornamenti
settings-node-logs = Log e debug
settings-node-backup = Backup, esportazione, ripristino
settings-node-locale = Lingua
settings-node-about = Informazioni

# §8.2 General → UI.
settings-ui-theme = Tema
settings-ui-run-bg = Esegui in background
settings-ui-run-bg-hint = Chiudere la finestra lascia Sourcerer in esecuzione nell'area di notifica (serve la sua icona per tornarci); File › Esci lo chiude.
settings-ui-show-tray = Mostra icona nell'area di notifica / barra dei menu
settings-ui-single-click-tray = Clic singolo sull'area di notifica / barra dei menu
settings-ui-new-window-from-tray = Apri una nuova finestra dall'icona dell'area di notifica
tray-show = Mostra Freally Sourcerer
settings-ui-new-window-on-launch = Apri una nuova finestra all'avvio di Freally Sourcerer
settings-ui-search-as-you-type = Cerca mentre digiti
settings-ui-select-on-mouse-click = Seleziona la ricerca al clic del mouse
settings-ui-focus-on-activate = Metti a fuoco la ricerca all'attivazione
settings-ui-full-row-select = Selezione dell'intera riga
settings-ui-single-click-open = Apri con clic singolo
settings-ui-underline-titles = Sottolinea i titoli delle icone
settings-ui-row-density = Densità dei risultati
settings-ui-row-density-compact = Compatta (32 px)
settings-ui-row-density-comfortable = Comoda (44 px)
settings-ui-show-timing-badges = Mostra i badge dei tempi per ogni lente
settings-ui-anim-crossfade = Dissolvenza animata al cambio di tema

# §8.3 General → Home.
settings-home-match-case = Maiuscole/minuscole
settings-home-match-whole-word = Parola intera
settings-home-match-path = Confronta il percorso
settings-home-match-diacritics = Considera i segni diacritici
settings-home-match-regex = Espressione regolare
settings-home-search = Ricerca (query predefinita personalizzata)
settings-home-filter = Filtro
settings-home-sort = Ordinamento
settings-home-view = Visualizzazione
settings-home-index = Indice
settings-home-default-lens-visibility = Visibilità predefinita delle lenti
settings-home-default-lens-result-limits = Limiti predefiniti dei risultati per lente

# §8.4 General → Search.
settings-search-fast-ascii = Ricerca ASCII rapida
settings-search-mp-sep = Confronta il percorso quando un termine contiene un separatore di percorso
settings-search-mw-fn = Confronta l'intero nome file quando si usano caratteri jolly
settings-search-lit-ops = Consenti operatori letterali
settings-search-paren = Consenti il raggruppamento con parentesi tonde
settings-search-env = Espandi le variabili d'ambiente
settings-search-fwd-slash = Sostituisci le barre con barre rovesciate
settings-search-precedence = Precedenza degli operatori
settings-search-strict-everything = Modalità sintassi Everything rigorosa
settings-search-auto-regex = Rileva automaticamente le espressioni regolari
settings-search-mod-comp = Completamento dei modificatori
settings-search-parse-tree = Mostra l'albero di parsing al passaggio del mouse

# §8.5 General → Results.
settings-results-hide-empty = Nascondi i risultati quando la ricerca è vuota
settings-results-clear-on-search = Azzera la selezione a ogni ricerca
settings-results-close-on-execute = Chiudi la finestra all'esecuzione
settings-results-dbl-path = Apri il percorso con doppio clic nella colonna del percorso
settings-results-auto-scroll = Scorri automaticamente la vista
settings-results-dquote-copy = Copia tra virgolette doppie come percorso
settings-results-no-ext-rename = Non selezionare l'estensione durante la rinomina
settings-results-sort-date-desc = Ordina prima per data decrescente
settings-results-sort-size-desc = Ordina prima per dimensione decrescente
settings-results-list-focus = Focus sull'elenco dei risultati
settings-results-icon-prio = Priorità di caricamento delle icone
settings-results-thumb-prio = Priorità di caricamento delle miniature
settings-results-ext-prio = Priorità di caricamento delle informazioni estese
settings-results-group-by-lens = Raggruppa i risultati per lente
settings-results-snippet-inline = Mostra l'anteprima dello snippet in linea

# §8.6 General → View.
settings-view-double-buffer = Doppio buffer
settings-view-alt-rows = Colore alternato delle righe
settings-view-row-mouseover = Mostra l'evidenziazione al passaggio del mouse
settings-view-highlight-terms = Evidenzia i termini di ricerca
settings-view-status-show-selected = Mostra l'elemento selezionato nella barra di stato
settings-view-rc-with-sel = Mostra il conteggio dei risultati insieme a quello della selezione
settings-view-status-show-size = Mostra la dimensione nella barra di stato
settings-view-tooltips = Mostra i suggerimenti
settings-view-update-on-scroll = Aggiorna la visualizzazione subito dopo lo scorrimento
settings-view-size-format = Formato della dimensione
settings-view-selection-rect = Rettangolo di selezione
settings-view-audio-badges = Mostra i badge LUFS / codec / durata sulle righe audio
settings-view-similarity-score = Mostra il punteggio di somiglianza sulle righe di somiglianza
settings-view-preview-pane = Riquadro di anteprima
settings-view-hover-preview = Mostra un’anteprima al passaggio del puntatore
settings-view-hover-delay = L’anteprima al passaggio si apre dopo
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = L’anteprima al passaggio riproduce l’audio

# §8.7 General → Context Menu.
settings-context-menu-visibility = Visibilità
settings-context-menu-show = Mostra
settings-context-menu-shift = Mostra solo tenendo premuto Maiusc
settings-context-menu-hide = Nascondi
settings-context-menu-command = Macro di comando
settings-context-menu-open-folders = Apri (cartelle)
settings-context-menu-open-files = Apri (file)
settings-context-menu-open-path = Apri percorso
settings-context-menu-explore = Esplora
settings-context-menu-explore-path = Esplora percorso
settings-context-menu-copy-name = Copia il nome negli appunti
settings-context-menu-copy-path = Copia il percorso negli appunti
settings-context-menu-copy-full-name = Copia il nome completo negli appunti
settings-context-menu-reveal = Mostra in Freally Sourcerer
settings-context-menu-send-to = Invia a Freally Sourcerer (percorso)

# §8.8 General → Fonts & Colors.
settings-fc-font = Carattere
settings-fc-size = Dimensione
settings-fc-state-normal = Normale
settings-fc-state-highlighted = Evidenziato
settings-fc-state-current-sort = Ordinamento corrente
settings-fc-state-current-sort-h = Ordinamento corrente (evidenziato)
settings-fc-state-selected = Selezionato
settings-fc-state-selected-h = Selezionato (evidenziato)
settings-fc-state-inactive-selected = Selezionato inattivo
settings-fc-state-inactive-selected-h = Selezionato inattivo (evidenziato)
settings-fc-foreground = Primo piano
settings-fc-background = Sfondo
settings-fc-bold = Grassetto
settings-fc-italic = Corsivo
settings-fc-default = Predefinito
settings-fc-per-lens-accent = Colore d'accento per lente
settings-fc-theme-inherit = Inverti automaticamente i colori personalizzati al cambio di tema

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Scorciatoia globale
settings-keyboard-hotkey-unavailable = { $chord } non è utilizzabile: un altro programma o il sistema lo usa già.
settings-keyboard-new-window = Scorciatoia nuova finestra
settings-keyboard-show-window = Scorciatoia mostra finestra
settings-keyboard-toggle-window = Scorciatoia mostra/nascondi finestra
settings-keyboard-show-commands = Mostra i comandi che contengono
settings-keyboard-add-chord = + Aggiungi combinazione
settings-keyboard-remove-chord = Rimuovi

# §8.10 History.
settings-history-search-enable = Abilita la cronologia delle ricerche
settings-history-search-keep = Conserva la cronologia delle ricerche per { $days } giorni
settings-history-run-enable = Abilita la cronologia delle esecuzioni
settings-history-run-keep = Conserva la cronologia delle esecuzioni per { $days } giorni
settings-history-clear-now = Cancella ora
settings-history-privacy-mode = Modalità privacy
settings-history-per-lens = Cronologia per lente

# §8.11 Indexes (top-level).
settings-ix-database-location = Posizione del database
settings-ix-multiuser = Nome file del database multiutente
settings-ix-compress = Comprimi il database
settings-ix-recent-changes = Indicizza le modifiche recenti
settings-ix-file-size = Indicizza la dimensione dei file
settings-ix-fast-size-sort = Ordinamento rapido per dimensione
settings-ix-folder-size = Indicizza la dimensione delle cartelle
settings-ix-fast-folder-size-sort = Ordinamento rapido per dimensione delle cartelle
settings-ix-date-created = Indicizza la data di creazione
settings-ix-fast-date-created = Ordinamento rapido per data di creazione
settings-ix-date-modified = Indicizza la data di modifica
settings-ix-fast-date-modified = Ordinamento rapido per data di modifica
settings-ix-date-accessed = Indicizza la data di accesso
settings-ix-fast-date-accessed = Ordinamento rapido per data di accesso
settings-ix-attributes = Indicizza gli attributi
settings-ix-fast-attributes = Ordinamento rapido per attributi
settings-ix-fast-path-sort = Ordinamento rapido per percorso
settings-ix-fast-extension-sort = Ordinamento rapido per estensione
settings-ix-force-rebuild = Forza la ricostruzione
settings-ix-compact = Compatta l'indice
settings-ix-verify = Verifica l'indice
settings-ix-integrity-policy = Criteri di integrità dell'indice
settings-ix-memory-budget = Limite di memoria per l'indicizzatore
settings-ix-throttle = Limitazione dell'indicizzazione in background

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Includi automaticamente i nuovi volumi fissi
settings-vol-auto-removable = Includi automaticamente i nuovi volumi rimovibili
settings-vol-detected = Volumi rilevati
settings-vol-include = Includi nell'indice
settings-vol-include-only = Includi solo (glob/regex)
settings-vol-enable-usn = Abilita il journal USN
settings-vol-enable-fsevents = Abilita il flusso FSEvents
settings-vol-enable-inotify = Abilita inotify (o fanotify con privilegi elevati)
settings-vol-buffer = Dimensione del buffer del journal (KB)
settings-vol-allocation-delta = Delta di allocazione (KB)
settings-vol-load-recent = Carica le modifiche recenti dal journal all'avvio
settings-vol-monitor = Monitora le modifiche
settings-vol-recreate-journal = Ricrea il journal
settings-vol-reset-stream = Reimposta il flusso FSEvents
settings-vol-upgrade-fanotify = Passa a fanotify (polkit)
settings-vol-remove = Rimuovi

# §8.13 Indexes → Folders.
settings-folders-watched = Cartelle monitorate
settings-folders-add = Aggiungi…
settings-folders-rescan-now = Riesegui la scansione ora
settings-folders-rescan-all = Riesegui la scansione di tutto ora
settings-folders-monitor = Tenta di monitorare le modifiche
settings-folders-buffer = Dimensione del buffer
settings-folders-rescan-on-full = Riesegui la scansione quando il buffer è pieno

# §8.14 Indexes → File Lists.
settings-flists-add = Aggiungi…
settings-flists-monitor = Monitora le modifiche
settings-flists-editor = Editor degli elenchi di file…
settings-flists-format = Formato dell'elenco di file
settings-flists-format-text = Testo (un percorso per riga)
settings-flists-format-json = JSON (con metadati)
settings-flists-format-srcb = Bundle Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Escludi file e cartelle nascosti
settings-exclude-system = Escludi file e cartelle di sistema
settings-exclude-list-en = Abilita l'elenco delle esclusioni
settings-exclude-folders = Escludi cartelle
settings-exclude-include-only-files = Includi solo i file (glob)
settings-exclude-files = Escludi file (glob)
settings-exclude-os-recommended = Applica le esclusioni consigliate dal sistema operativo
settings-exclude-by-class = Escludi per classe di estensione

# §8.16 Lenses → Filename.
settings-lf-trigram = Aggressività del pre-filtro a trigrammi
settings-lf-suffix-mem = Limite di memoria dell'array di suffissi
settings-lf-wildcard-limit = Limite di espansione dei caratteri jolly
settings-lf-regex-timeout = Timeout delle espressioni regolari

# §8.17 Lenses → Content.
settings-lc-enable = Abilita la lente del contenuto
settings-lc-time-budget = Tempo massimo per documento
settings-lc-mem-ceiling = Limite di memoria per documento
settings-lc-snippet-len = Lunghezza dello snippet
settings-lc-stop-words = Lingua delle stop-word
settings-lc-re-extract = Riestrai al cambio delle impostazioni
settings-lc-verify-blobs = Verifica i checksum dei blob di testo estratto in lettura

# §8.18 Lenses → Audio.
settings-la-enable = Abilita la lente audio
settings-la-lufs-ref = Standard di riferimento LUFS
settings-la-peak-compute = Calcola il picco tramite
settings-la-silence-thresh = Soglia del silenzio
settings-la-re-extract-modify = Riestrai all'evento di modifica

# §8.19 Lenses → Similarity.
settings-ls-enable = Abilita la lente di somiglianza
settings-ls-sig-size = Dimensione della firma MinHash (k)
settings-ls-bands = Bande LSH
settings-ls-recall = Soglia di richiamo
settings-ls-result-cap = Limite dei risultati

# §8.20 Lenses → Custom.
settings-custom-registry = Registro
settings-custom-trust = Attendibilità
settings-custom-refresh-hashes = Aggiorna gli hash

# §8.21-§8.22 Network.
settings-net-bind = Ascolta sull'indirizzo
settings-net-port = Ascolta sulla porta
settings-net-token-regen = Crea un nuovo token

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Aggiornamento automatico
settings-privacy-prerelease = Canale pre-release
settings-privacy-network-policy = Criteri per le chiamate di rete

# §8.24 Logs & Debug.
settings-logs-level = Livello di log
settings-logs-location = Posizione del file di log
settings-logs-retention = Conservazione dei log
settings-logs-debug-overlay = Mostra l'overlay di debug
settings-logs-open-folder = Apri la cartella dei log
settings-logs-export-bundle = Esporta il pacchetto di diagnostica

# §8.25 Backup, Export, Reset.
settings-backup-export = Esporta le impostazioni
settings-backup-import = Importa le impostazioni
settings-backup-export-bookmarks = Esporta il pacchetto dei segnalibri
settings-backup-import-bookmarks = Importa il pacchetto dei segnalibri
settings-backup-reset-all = Ripristina tutte le impostazioni ai valori predefiniti

# §8.26 Locale.
settings-locale-current = Lingua corrente
settings-locale-rtl-preview = Anteprima RTL
settings-locale-date-format = Formato della data
settings-locale-number-format = Formato dei numeri

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Licenza
settings-about-credits = Riconoscimenti
settings-about-notices = Note open source

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Procedura guidata al primo avvio
wizard-step-of-total = Passaggio { $step } di { $total }
wizard-roots-hint = Aggiungi le cartelle o i volumi che vuoi far monitorare a Freally Sourcerer. Potrai modificarli in seguito dalle impostazioni Indici.
wizard-browse = Sfoglia…
wizard-roots-placeholder = …oppure incolla un percorso
wizard-roots-add = Aggiungi
wizard-roots-remove = Rimuovi
wizard-roots-empty = Nessuna radice ancora configurata.
wizard-locale-hint = Freally Sourcerer è disponibile in 18 lingue. Potrai cambiarla in seguito.
wizard-theme-hint = «Sistema» segue le impostazioni di aspetto del sistema operativo.
wizard-back = Indietro
wizard-next = Avanti

# Status bar polish.
statusbar-hotkey-hint = Scorciatoia: { $hotkey }
statusbar-cycle-theme = Cambia tema
statusbar-indexed-suffix = indicizzati

# Results / lenses.
lens-expand = Espandi la lente
lens-collapse = Comprimi la lente
lens-no-matches = Nessuna corrispondenza in questa lente.

# Preview pane.
preview-header = Anteprima
preview-loading = Caricamento…
preview-select-file = Seleziona un file per visualizzarne l'anteprima.
preview-unavailable = Nessuna anteprima disponibile

# Bookmarks.
bookmarks-label = ★ Segnalibri
bookmarks-empty-hint = Ancora nessun segnalibro. Premi Ctrl+D per salvare la query corrente.
bookmarks-organize-title = Organizza i segnalibri
bookmarks-organize-empty = Ancora nessun segnalibro.
bookmarks-rename = Rinomina
bookmarks-close = Chiudi

# Settings tree extras.
settings-group-history = Cronologia
settings-group-privacy = Privacy e aggiornamenti
settings-group-logs = Log e debug
settings-group-backup = Backup, esportazione, ripristino
settings-tree-custom-lens = Personalizzata
settings-unsaved-changes = modifiche non salvate

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Chiudi
about-notices = Note di terze parti

# Connect endpoint dialog.

# UI panel.
ui-hint = Tema, integrazione con area di notifica / barra dei menu, ricerca mentre digiti, densità delle righe. Parità diretta con voidtools-Everything più le aggiunte di Freally Sourcerer contrassegnate con (+).
ui-section-theme = Tema
ui-theme-system-default = Sistema (predefinito)
ui-section-tray = Area di notifica / barra dei menu
ui-section-search-behavior = Comportamento della ricerca
ui-section-result-rows = Righe dei risultati
ui-single-click-system-default = Impostazioni di sistema (predefinito)
ui-single-click-always = Sempre clic singolo
ui-single-click-always-double = Sempre doppio clic
ui-underline-always = Sempre
ui-underline-on-hover = Al passaggio del mouse
ui-underline-never = Mai

# Home panel.
home-hint = Valori predefiniti caricati all'avvio dell'app: ogni menu a discesa può mantenere «Usa ultimo valore» o fissare un valore. La visibilità delle lenti e i limiti dei risultati sono aggiunte di Freally Sourcerer (+).
home-section-match = Impostazioni di confronto predefinite
home-section-search-sort = Impostazioni di ricerca e ordinamento predefinite
home-search-placeholder = Vuoto per impostazione predefinita
home-section-index = Sorgente dell'indice
home-file-list-path = Percorso dell'elenco di file
home-https-endpoint = URL dell'endpoint API HTTPS
home-endpoint-token = Token (impronta mostrata)

# Backup panel.
backup-section-settings = Impostazioni (+)
backup-section-bookmarks = Segnalibri + estrattori personalizzati (+)
backup-section-reset = Ripristino
backup-toast-exported = Impostazioni esportate in { $path }
backup-toast-export-failed = Esportazione non riuscita: { $error }
backup-toast-imported = Impostazioni importate
backup-toast-import-failed = Importazione non riuscita: { $error }
backup-toast-bookmarks-exported = Segnalibri esportati
backup-toast-bookmarks-export-failed = Esportazione dei segnalibri non riuscita: { $error }
backup-toast-bookmarks-imported = Segnalibri importati
backup-toast-bookmarks-import-failed = Importazione dei segnalibri non riuscita: { $error }
backup-confirm-reset = Ripristinare tutte le impostazioni ai valori predefiniti? L'operazione non può essere annullata (la finestra di dialogo resta aperta).
backup-confirm-import-commands = Questo file di impostazioni aggiunge comandi personalizzati in grado di eseguire programmi sul computer: { $programs }. Importarli?
backup-toast-reset = Tutte le impostazioni ripristinate

# Keyboard panel.
keyboard-section-global = Scorciatoie globali
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Comandi
keyboard-placeholder-command = ID comando (es. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Cronologia delle ricerche
history-section-run = Cronologia delle esecuzioni
history-section-privacy = Privacy (+)
history-record-filename = Registra la cronologia della lente nome file
history-record-content = Registra la cronologia della lente contenuto
history-record-audio = Registra la cronologia della lente audio
history-record-similarity = Registra la cronologia della lente somiglianza

# Locale panel.
locale-section-language = Lingua (+)
locale-section-time-date = Ora / data (+)
locale-date-os = Predefinito del sistema operativo
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Personalizzato
locale-date-custom-format = Formato personalizzato
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Numeri (+)
locale-number-os = Predefinito del sistema operativo
locale-number-custom = Personalizzato
locale-thousands-sep = Separatore delle migliaia
locale-decimal-sep = Separatore decimale

# Folders panel.
folders-hint = Cartelle monitorate aggiuntive oltre ai volumi predefiniti.
folders-list-title = Cartelle monitorate
folders-empty = Nessuna cartella ancora aggiunta.
folders-remove = Rimuovi
folders-section-title-dynamic = Impostazioni per { $path }
folders-section-schedule = Pianificazione della scansione
folders-schedule-daily = Ogni giorno alle HH:MM
folders-schedule-hours = Ogni N ore
folders-schedule-minutes = Ogni N minuti
folders-minutes = Minuti
folders-network-note = Una cartella su un'altra macchina: non ha un registro delle modifiche che questo PC possa leggere, quindi viene riscansionata secondo la sua pianificazione (ogni 30 minuti se non la cambi), mai monitorata.
folders-schedule-never = Mai
folders-hour = Ora
folders-minute = Minuto
folders-hours = Ore
folders-id-label = ID cartella (sola lettura)
folders-select-prompt = Seleziona una cartella per configurarla.
folders-section-extras = Extra di Freally Sourcerer (+)
folders-extras-note = In questa build la nuova scansione alla ripresa dalla sospensione è abilitata per impostazione predefinita; l'interruttore si unirà ai controlli a livello di cartella nella rifinitura della Fase 13.

# Volumes panel.
volumes-hint = Equivalente multipiattaforma dei pannelli NTFS / ReFS di voidtools-Everything. Rileva automaticamente NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Inclusione automatica
volumes-list-title = Volumi rilevati
volumes-detecting = Rilevamento in corso…
volumes-empty = Nessun volume rilevato.
volumes-select-prompt = Seleziona un volume per configurarlo.

# About panel polish.
about-section-version = Versione (+)
about-section-license = Licenza (+)
about-license-text = Software libero sotto la GNU AGPL, versione 3. Una licenza commerciale è disponibile su richiesta.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Riconoscimenti (+)
about-credits-inspired = Ispirato a Everything di voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Repository del progetto

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Contiene i comandi per lavorare con Freally Sourcerer.
menu-file-new-window = Nuova finestra di ricerca
menu-file-open-list = Apri elenco di file…
menu-file-close-list = Chiudi elenco di file
menu-file-close = Chiudi
menu-file-export-results = Esporta risultati…
menu-file-exit = Esci

# Edit menu.
menu-edit-hint = Contiene i comandi per modificare i risultati della ricerca.
menu-edit-cut = Taglia
menu-edit-copy = Copia
menu-edit-paste = Incolla
menu-edit-copy-to-folder = Copia nella cartella…
menu-edit-move-to-folder = Sposta nella cartella…
menu-edit-select-all = Seleziona tutto
menu-edit-invert-selection = Inverti la selezione
menu-edit-delete = Elimina…
menu-edit-select-dupes = Seleziona i duplicati
menu-edit-keep-oldest = Mantieni il più vecchio
menu-edit-keep-newest = Mantieni il più recente
menu-edit-keep-shortest = Mantieni il percorso più corto
delete-confirm-bin-one = Spostare questo file nel Cestino?
delete-confirm-bin-many = Spostare questi { $count } file nel Cestino?
delete-confirm-trash-one = Spostare questo file nel Cestino?
delete-confirm-trash-many = Spostare questi { $count } file nel Cestino?
menu-edit-advanced = Avanzate
menu-edit-copy-full-name = Copia il nome completo
menu-edit-copy-path = Copia il percorso
menu-edit-copy-filename = Copia il nome file
menu-edit-copy-as-json = Copia come JSON
menu-edit-copy-with-metadata = Copia con i metadati

# View menu.
menu-view-hint = Contiene i comandi per gestire la visualizzazione.
menu-view-filters = Filtri
menu-view-preview = Anteprima
menu-view-status-bar = Barra di stato
menu-view-thumbs-xl = Miniature extra grandi
menu-view-thumbs-l = Miniature grandi
menu-view-thumbs-m = Miniature medie
menu-view-details = Dettagli
menu-view-window-size = Dimensione della finestra
menu-view-window-size-hint = Contiene i comandi per regolare la dimensione della finestra.
menu-view-window-small = Piccola
menu-view-window-medium = Media
menu-view-window-large = Grande
menu-view-window-auto = Adattamento automatico
menu-view-zoom = Zoom
menu-view-zoom-hint = Contiene i comandi per regolare la dimensione di caratteri e icone.
menu-view-zoom-in = Aumenta lo zoom
menu-view-zoom-out = Riduci lo zoom
menu-view-zoom-reset = Reimposta
menu-view-sort-by = Ordina per
menu-view-sort-by-hint = Contiene i comandi per ordinare l'elenco dei risultati.
menu-view-sort-name = Nome
menu-view-sort-path = Percorso
menu-view-sort-size = Dimensione
menu-view-sort-ext = Estensione
menu-view-sort-type = Tipo
menu-view-sort-modified = Data di modifica
menu-view-sort-attributes = Attributi
menu-view-sort-run-count = Numero di esecuzioni
menu-view-sort-run-date = Data di esecuzione
menu-view-sort-length = Durata
menu-view-sort-similarity = Punteggio di somiglianza
menu-view-sort-asc = Crescente
menu-view-sort-desc = Decrescente
menu-view-go-to = Vai a
menu-view-refresh = Aggiorna
menu-view-theme = Tema
menu-view-theme-hint = Passa tra i temi sistema, chiaro o scuro.
menu-view-lenses = Lenti
menu-view-lenses-hint = Attiva o disattiva la visibilità di ogni lente nell'elenco dei risultati.
menu-view-on-top = In primo piano
menu-view-on-top-hint = Contiene i comandi per mantenere questa finestra sopra le altre.
menu-view-on-top-never = Mai
menu-view-on-top-always = Sempre
menu-view-on-top-while-searching = Durante la ricerca

# Search menu.
menu-search-hint = Contiene le opzioni di ricerca.
menu-search-match-case = Maiuscole/minuscole
menu-search-match-whole-word = Parola intera
menu-search-match-path = Confronta il percorso
menu-search-match-diacritics = Considera i segni diacritici
menu-search-enable-regex = Abilita le espressioni regolari
menu-search-advanced = Ricerca avanzata…
menu-search-add-to-filters = Aggiungi ai filtri…
menu-search-organize-filters = Organizza i filtri…
menu-search-filter-everything = Tutto
menu-search-filter-archive = Compresso (archivio)
menu-search-filter-folder = Cartella
menu-search-filter-custom = Filtro personalizzato…

# Bookmarks menu.
menu-bookmarks-hint = Contiene i comandi per lavorare con i segnalibri.
menu-bookmarks-add = Aggiungi ai segnalibri
menu-bookmarks-organize = Organizza i segnalibri…

# Tools menu.
menu-tools-hint = Contiene i comandi degli strumenti.
menu-tools-connect = Connetti a un altro Sourcerer…
menu-tools-disconnect = Disconnetti dall'altro Sourcerer
menu-tools-file-list-editor = Editor degli elenchi di file…
menu-tools-index-maintenance = Manutenzione dell'indice
menu-tools-index-maintenance-hint = Strumenti di manutenzione dell'indice.
menu-tools-verify-index = Verifica indice…
menu-tools-compact-index = Compatta indice…
menu-tools-rebuild-index = Forza la ricostruzione dell'indice…
menu-tools-custom-extractor = Gestione estrattori personalizzati…
menu-tools-custom-extractor-hint = Gestisci gli estrattori personalizzati in sandbox Wasm.
menu-tools-options = Opzioni…

# Help menu.
menu-help-hint = Contiene i comandi di aiuto.
menu-help-help = Guida di Freally Sourcerer
menu-help-search-syntax = Sintassi di ricerca
menu-help-regex-syntax = Sintassi delle espressioni regolari
menu-help-audio-ref = Riferimento dei modificatori audio
menu-help-similarity-ref = Riferimento dei modificatori di somiglianza
menu-help-cli-options = Opzioni della riga di comando
menu-help-website = Sito web di Freally Sourcerer
menu-help-check-updates = Verifica aggiornamenti…
menu-help-sponsor = Sostieni / Dona
menu-help-about = Informazioni su Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Nome
column-path = Percorso
column-size = Dimensione
column-modified = Modificato
column-type = Tipo
column-ext = Est.
column-sort-by = Ordina per { $name }
column-resize = Ridimensiona la colonna { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Comportamento
section-rendering = Rendering
section-status-bar = Barra di stato
section-display-format = Formato di visualizzazione
section-loading-priority = Priorità di caricamento
section-compatibility = Compatibilità
section-storage = Archiviazione
section-index-fields = Campi dell'indice
section-maintenance = Manutenzione
section-logging = Registrazione log
section-tools = Strumenti
section-privacy = Privacy
section-auto-update = Aggiornamento automatico (+)
section-bind = Server
section-lens = Lente
section-budgets = Limiti
section-other = Altro
section-per-format-mode = Modalità per formato
section-loudness = Volume sonoro
section-tuning = Ottimizzazione (+)
section-minhash-lsh = Parametri MinHash + LSH (+)
section-top-level = Primo livello
section-file-globs = Glob dei file
section-file-list-settings = Impostazioni per l'elenco di file selezionato
section-editor-format = Editor + formato (E + +)
section-api-server = PC collegati
section-freally-extras = Extra di Freally Sourcerer (+)
section-freally-additions = Aggiunte di Freally Sourcerer (+)
section-freally-extensions = Estensioni di Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Usa ultimo valore
opt-use-last-value-default = Usa ultimo valore (predefinito)
opt-low = Bassa
opt-normal-default = Normale (predefinito)
opt-high = Alta
opt-disabled = Disabilitato
opt-off = Disattivato
opt-on-battery = Quando si è a batteria
opt-always = Sempre
opt-clamp-default = Limita (predefinito)
opt-wrap = Avvolgi
opt-none = Nessuno
opt-strict-refuse = Rigoroso (rifiuta le query in caso di corruzione)
opt-lenient-warn = Tollerante (avvisa ma esegue la query)
opt-system-default = Predefinito del sistema
opt-drag-select = Selezione con trascinamento
opt-auto-binary = Auto (binario)
opt-auto-decimal = Auto (decimale)

# Unit suffixes shown next to number inputs.
unit-days = giorni
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Immediato
opt-lazy-default = Differito (predefinito)
opt-on = Attivato
opt-on-default = Attivato (predefinito)
opt-all = Tutti
opt-weekly = Settimanale
opt-monthly = Mensile
opt-name-asc = Nome cresc.
opt-name-desc = Nome decr.
opt-size-asc = Dimensione cresc.
opt-size-desc = Dimensione decr.
opt-modified-asc = Data di modifica cresc.
opt-modified-desc = Data di modifica decr.
opt-compact = Compatta
opt-comfortable = Comoda
opt-details = Dettagli
opt-thumbnails = Miniature
opt-local-db-default = Database locale (predefinito)
opt-file-list = Elenco di file
opt-https-endpoint = Endpoint API HTTPS
opt-right-default = Destra (predefinito)
opt-bottom = In basso
opt-or-and-default = OR > AND (predefinito)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (predefinito)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = True peak (sovracampionamento 4×, predefinito)
opt-sample-peak = Sample peak
opt-auto-per-doc = Auto (per documento)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (predefinito)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } copie · { $bytes }
dupe-group-same-contents = Stesso contenuto · { $size }
status-comparing-contents = Confronto dei contenuti: { $done } di { $total } file
status-file-list = Elenco file: { $name }
status-file-list-truncated = Mostra le prime 5.000 voci
refine-label = Nei risultati
refine-input-label = Restringi i risultati attuali
refine-placeholder = Digita per restringere, Invio per aggiungere
refine-count = { $shown } di { $total }
refine-remove-chip = Rimuovi il filtro { $term }
refine-clear = Cancella
refine-close = Chiudi la barra di affinamento
menu-search-within-results = Cerca nei risultati
ctx-menu-label = Azioni sul risultato
ctx-open = Apri
ctx-reveal = Mostra nel gestore file
ctx-view-hits = Vedi le corrispondenze nel contesto
ctx-open-with = Apri con
ctx-open-with-none = Nessuna applicazione registrata
ctx-loading = Caricamento…
ctx-copy-contents = Copia il contenuto
ctx-copy-as-file = Copia come file
ctx-copy-path-list = Copia l’elenco dei percorsi
ctx-quote-lines = Uno per riga
ctx-quote-quoted = Tra virgolette
ctx-quote-space = Separati da spazi
ctx-quote-escaped = Con escape per la shell
ctx-terminal-here = Apri terminale qui
ctx-delete = Elimina…
verb-failed = { $verb } non riuscito: { $error }
hitviewer-title = Corrispondenze in { $name }
hitviewer-no-matches = Nessuna corrispondenza
hitviewer-match-position = Corrispondenza { $current } di { $total }
hitviewer-prev = Precedente
hitviewer-next = Successivo
hitviewer-loading = Estrazione…
hitviewer-extractor = Estratto da { $id }
hitviewer-truncated = Documento troncato per la visualizzazione
hitviewer-keys = F3 avanti · Maiusc+F3 indietro · Esc chiudi
close = Chiudi
toast-dismiss = Ignora
toast-file-list-opened = Aperto { $name } — { $count } voci
toast-file-list-open-failed = Impossibile aprire l’elenco file: { $error }
toast-export-done = Esportati { $written } risultati come { $format }
toast-export-lossy = Esportati { $written } di { $total } risultati come { $format }
toast-export-failed = Esportazione non riuscita: { $error }
toast-search-failed = Ricerca non riuscita: { $error }
toast-new-window-failed = Impossibile aprire una nuova finestra di ricerca: { $error }
toast-settings-save-failed = Impossibile salvare le impostazioni: { $error }
toast-settings-reset-failed = Impossibile ripristinare i valori predefiniti: { $error }
toast-index-root-failed = Impossibile aggiungere { $path } all’indice: { $error }
report-button = Segnala
report-unavailable = Impossibile aprire la pagina di segnalazione.
report-crashed = L’ultima volta Freally Sourcerer si è chiuso in modo imprevisto.
report-dismiss = Ignora
settings-privacy-reports = Le segnalazioni di errore vengono proposte solo quando Freally Sourcerer ha un problema o si chiude in modo imprevisto. «Segnala» apre la pagina di segnalazione su freallyproducts.com nel tuo browser e mostra esattamente cosa contiene la segnalazione: il punto dell’app in cui si è verificato l’errore, la versione dell’app e il tuo sistema operativo, e di ogni percorso di file resta solo il nome del file. Non viene inviato nulla finché non sei tu a inviarla da quella pagina.
logs-crash-drills = Prove di segnalazione arresto
logs-simulate-crash = Simula una segnalazione di arresto
logs-force-crash = Forza un arresto di prova ed esci
updates-check-now = Cerca aggiornamenti ora
updates-checking = Controllo…
updates-last-checked = Ultimo controllo
updates-never-checked = Mai
updates-current = Stai usando l’ultima versione ({ $current }).
updates-available = La versione { $version } è disponibile. Stai usando { $current }.
updates-confirm-title = Installa aggiornamento
updates-confirm-body = Freally Sourcerer { $version } è disponibile.\n\nStai usando { $current }. Vuoi chiudere Freally Sourcerer e installare la nuova versione adesso?
updates-confirm-yes = Sì, installa
updates-confirm-no = Non ora
updates-installing = Download e installazione di { $version }… Freally Sourcerer si chiuderà.
updates-failed = Aggiornamento non riuscito: { $error }
updates-notes-heading = Novità
toast-copied-paths = Copiati { $count } percorsi
toast-copied-contents = Copiato il contenuto di { $name }
toast-copied-files = Copiati { $count } file
settings-node-custom-commands = Comandi personalizzati
settings-custom-commands-hint = I comandi aggiunti qui compaiono nel menu contestuale dei risultati. Usa { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } ed { "{" }ext{ "}" } negli argomenti.
settings-custom-commands-empty = Ancora nessun comando personalizzato.
settings-custom-commands-unnamed = Comando senza nome
settings-custom-commands-name = Nome
settings-custom-commands-program = Programma
settings-custom-commands-args = Argomenti
settings-custom-commands-extensions = Solo per le estensioni
settings-custom-commands-add = Aggiungi comando
did-you-mean-label = Forse cercavi
menu-search-match-phonetic = Corrispondenza fonetica CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Stato dell’indice…
health-title = Stato dell’indice
health-loading = Lettura dello stato dell’indice…
health-all-good = Tutte le posizioni monitorate sono aggiornate.
health-no-watched-roots = Nessuna cartella è ancora indicizzata.
health-col-volume = Posizione
health-col-status = Stato
health-col-lag = Ritardo
health-col-last-event = Ultima modifica
health-col-applied = Applicati
health-col-dropped = Persi
health-col-queue = Coda
health-status-live = In diretta
health-status-scan-only = Solo scansione
health-lag-value = { $last } ms (picco { $max } ms)
health-no-events-yet = Ancora nessuna modifica
health-never = Mai
health-ago = { $secs } s fa
health-legend = Il ritardo è il tempo tra una modifica sul disco e la sua comparsa nei risultati. «Applicati» conta gli eventi indicizzati, con gli eventi uniti tra parentesi.
health-extraction-untracked = L’arretrato di estrazione dei contenuti non è ancora monitorato.
health-extraction-backlog = Arretrato di estrazione dei contenuti: { $count }
health-fix-rebuild = Ricostruisci indice
health-advice-journal-stream-reset = Il sistema operativo ha scartato il flusso di modifiche su { $root }. Le modifiche avvenute nel frattempo mancano dall’indice: una ricostruzione le ripristina.
health-advice-events-dropped = { $count } modifiche su { $root } sono arrivate più velocemente di quanto potessero essere indicizzate e sono andate perse. Una ricostruzione le ripristina.
health-advice-not-monitoring = Le modifiche su { $root } non vengono monitorate, quindi i risultati si aggiornano solo dopo una nuova scansione.
health-advice-high-lag = Le modifiche su { $root } impiegano fino a { $count } ms per comparire nei risultati.
health-advice-queue-saturated = La coda delle modifiche per { $root } è quasi piena ({ $count } in attesa); le modifiche potrebbero iniziare a essere perse.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = non collegato — { $name }
results-similarity-score = somiglianza { $score }
results-offline-badge-title = L’unità che contiene questo file non è collegata. La voce proviene dal catalogo che Freally Sourcerer conserva di quel dispositivo.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Annulla
menu-edit-redo = Ripeti
menu-edit-bulk-rename = Rinomina…
rename-title = Rinomina { $count } selezionati
rename-find = Trova
rename-replace = Sostituisci con
rename-use-regex = Espressione regolare
rename-ignore-case = Ignora maiuscole
rename-part = Applica a
rename-part-stem = Nome senza estensione
rename-part-full = Nome completo
rename-case = Maiuscole
rename-case-none = Invariate
rename-case-lower = minuscolo
rename-case-upper = MAIUSCOLO
rename-case-title = Iniziali Maiuscole
rename-counter-start = Contatore da
rename-hint = Usa { "{" }n{ "}" } per un contatore e { "{" }n:03{ "}" } per riempirlo. Con le espressioni regolari, $1 inserisce un gruppo.
rename-col-before = Prima
rename-col-after = Dopo
rename-col-status = Stato
rename-status-ok = Verrà rinominato
rename-status-unchanged = Invariato
rename-status-invalid = Nome non valido
rename-status-collision = Due file avrebbero lo stesso nome
rename-status-exists = Un file ha già questo nome
rename-invalid-empty = Il nome sarebbe vuoto
rename-invalid-path-separator = Il nome non può contenere separatori di cartella
rename-invalid-dot-name = Il nome non può essere . o ..
rename-invalid-forbidden-character = Il nome contiene un carattere non consentito
rename-invalid-reserved-name = Il nome è riservato dal sistema operativo
rename-invalid-bad-pattern = Il criterio di ricerca non è valido
rename-summary = Verranno rinominati { $count } file.
rename-blocked = Correggi le righe evidenziate prima di rinominare. Fino ad allora non cambia nulla.
rename-apply = Rinomina
rename-toast-done = { $count } file rinominati
rename-nothing-selected = Seleziona prima alcuni risultati.
ops-toast-undone = Annullato — { $count } file ripristinati
ops-toast-redone = Ripetuto — { $count } file rinominati di nuovo
about-portable-on = La modalità portatile è attiva
about-portable-hint = Indice, impostazioni e segnalibri restano in questa cartella. Nulla viene scritto su questo computer.
settings-results-natural-sort = Ordinamento naturale (file2 prima di file10)
menu-search-ignore-punctuation = Ignora la punteggiatura
menu-search-ignore-whitespace = Ignora gli spazi
regex-builder-title = Costruttore di espressioni regolari
regex-builder-placeholder = Scrivi un pattern, es. ^report-\d+
regex-builder-match-count = { $matched } su { $total } nomi mostrati corrispondono
regex-builder-no-results = Fai prima una ricerca: il costruttore prova il pattern sui nomi a schermo.
regex-builder-cheatsheet = Riepilogo
regex-builder-flavor-note = Sintassi Rust. Niente retroriferimenti né lookaround: il motore di ricerca non li supporta.
regex-builder-use = Usa questo pattern
regex-cheat-any = Un carattere qualsiasi
regex-cheat-classes = Cifra, carattere di parola, spazio
regex-cheat-set = Uno dell’insieme, o nessuno dell’insieme
regex-cheat-repeat = Zero o più, uno o più, facoltativo
regex-cheat-count = Esattamente, almeno, o un intervallo
regex-cheat-anchor = Inizio e fine del nome
regex-cheat-alt = L’uno o l’altro
regex-cheat-inline-flag = Ignora maiuscole da qui in poi
regex-cheat-noncapturing = Raggruppa senza catturare
regex-cheat-escape = Fai l’escape di un carattere speciale
quicklook-title = Anteprima grande
quicklook-position = { $at } di { $total }
quicklook-hint = Le frecce scorrono i risultati · Spazio o Esc chiude
quicklook-open-native = Apri in Occhiata di macOS
menu-view-sidebar = Barra laterale
sidebar-title = Barra laterale
sidebar-bookmarks = Segnalibri
sidebar-filters = Filtri
sidebar-volumes = Volumi
sidebar-recent = Ricerche recenti
sidebar-no-bookmarks = Ancora nessun segnalibro
sidebar-no-volumes = Nessun volume indicizzato
sidebar-no-recent = Ancora niente
sidebar-clear-recent = Svuota
menu-tools-permission-health = Stato dei permessi…
permissions-title = Stato dei permessi
permissions-all-clear = Tutto ciò che hai chiesto di indicizzare era leggibile.
permissions-summary = { $denied } cartelle non sono state lette perché l'accesso è stato negato e { $other } non sono riuscite per altri motivi. I file al loro interno non sono nell'indice e non compariranno nei risultati.
permissions-truncated = Altre { $dropped } sono state conteggiate ma non elencate.
permissions-how-to-fix = Come risolvere
permissions-by-volume = Dove
permissions-group-counts = { $denied } negate · { $other } altre
permissions-macos-granted = Freally Sourcerer ha già l'accesso completo al disco. Le cartelle qui sotto sono protette da altro: controlla proprietario e permessi.
permissions-macos-steps = macOS protegge queste cartelle finché non concedi l'accesso completo al disco. Apri Privacy e sicurezza → Accesso completo al disco, attiva Freally Sourcerer, chiudi e riapri Freally Sourcerer e riesegui la scansione.
permissions-macos-open-settings = Apri le impostazioni Accesso completo al disco
permissions-macos-undetermined = Freally Sourcerer non ha potuto stabilire se l'accesso completo al disco è già concesso, quindi il problema potrebbe essere un altro.
permissions-linux-steps = Il tuo utente non può leggere questi percorsi. Controlla proprietario e modo della cartella, oppure monta il filesystem con permessi attraversabili dal tuo account. Indicizzare percorsi di sistema può richiedere privilegi elevati per il daemon.
permissions-windows-steps = Una regola di accesso di Windows nega il tuo account. Apri Proprietà → Sicurezza della cartella per vedere quale regola si applica, oppure esegui il servizio di indicizzazione come utente autorizzato a leggerla.
permissions-generic-steps = Il sistema operativo ha rifiutato di leggere questi percorsi. Controlla i permessi.
status-paths-skipped = { $count } cartelle saltate
media-open-externally = Apri nel lettore di sistema
media-play-pause = Riproduci o metti in pausa
media-seek = Cerca
media-loop = Ripeti
media-volume = Volume

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — la lente delle proprietà. I nomi delle proprietà derivano dalla chiave del registro e non vengono tradotti.
lens-property = Proprietà
settings-lp-blurb = Legge le intestazioni dei file — dimensioni immagine, EXIF, autori dei documenti, architettura dei binari — la prima volta che una ricerca le chiede, poi conserva la risposta finché il file non cambia.
settings-lp-enable = Attiva la lente delle proprietà
settings-lp-budget = Tempo massimo di estrazione per file
section-lp-groups = Gruppi di proprietà
section-lp-columns = Colonne
settings-lp-auto-layouts = Cambia le colonne automaticamente quando si sceglie un solo tipo
section-lp-sqlite = Database SQLite
settings-lp-sqlite-blurb = I nomi di tabelle e colonne vengono sempre indicizzati. Il contenuto delle righe no, a meno che non lo attivi: un database nella cartella dei download sono i dati applicativi di qualcuno.
settings-lp-sqlite-rows = Indicizza le prime righe delle colonne di testo
column-add = Aggiungi colonna
column-remove = Rimuovi la colonna { $name }
stats-title = Statistiche dei risultati
stats-open-hint = Mostra le statistiche di questi risultati
stats-loading = Riepilogo in corso…
stats-failed = Impossibile riepilogare questi risultati: { $error }
stats-truncated = Sono state contate le prime 200.000 corrispondenze; ogni numero qui sotto è un minimo.
stats-files = File
stats-folders = Cartelle
stats-total-bytes = Dimensione totale
stats-dupe-groups = Gruppi di duplicati
stats-dupe-freed = Liberato tenendone uno per gruppo
stats-extremes = Estremi
stats-largest = Il più grande
stats-oldest = Il più vecchio
stats-newest = Il più recente
stats-by-kind = Per tipo
stats-by-extension = Per estensione
yes = Sì
no = No

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Larghezza
property-height = Altezza
property-dimensions = Dimensioni
property-aspect-ratio = Rapporto d'aspetto
property-orientation = Orientamento
property-megapixels = Megapixel
property-bit-depth = Profondità di bit
property-color-space = Spazio colore
property-has-alpha = Con trasparenza
property-animated = Animato
property-frame-count = Numero di fotogrammi
property-progressive = Progressivo
property-icc-profile = Profilo ICC
property-date-taken = Data di scatto
property-camera-make = Marca della fotocamera
property-camera-model = Modello della fotocamera
property-iso = ISO
property-aperture = Apertura
property-focal-length = Lunghezza focale
property-flash = Flash
property-has-gps = Con GPS
property-video-codec = Codec video
property-container = Contenitore
property-duration = Durata
property-resolution = Risoluzione
property-framerate = Frequenza fotogrammi
property-video-bitrate = Bitrate video
property-audio-tracks = Tracce audio
property-subtitle-tracks = Tracce di sottotitoli
property-author = Autore
property-title = Titolo
property-subject = Oggetto
property-keywords = Parole chiave
property-page-count = Numero di pagine
property-word-count = Numero di parole
property-created-with = Creato con
property-binary-type = Tipo di binario
property-product-name = Nome del prodotto
property-company = Azienda
property-file-version = Versione del file
property-product-version = Versione del prodotto
property-signature = Firma
property-publisher = Editore
property-package-name = Nome del pacchetto
property-package-version = Versione del pacchetto
property-package-arch = Architettura del pacchetto
property-package-vendor = Fornitore del pacchetto
property-package-format = Formato del pacchetto
property-bundle-id = ID del pacchetto
property-link-target = Destinazione del collegamento
property-link-args = Argomenti del collegamento
property-link-type = Tipo di collegamento
property-broken-link = Collegamento interrotto
property-entry-count = Numero di voci
property-compression-ratio = Rapporto di compressione
property-encrypted-archive = Archivio cifrato
property-multi-volume = Multivolume
property-uncompressed-size = Dimensione non compressa
property-font-family = Famiglia di caratteri
property-font-style = Stile del carattere
property-font-weight = Peso del carattere
property-glyph-count = Numero di glifi
property-font-scripts = Sistemi di scrittura
property-font-embedding = Incorporamento
property-from = Da
property-mail-to = A
property-mail-date = Data di invio
property-attachment-count = Numero di allegati
property-message-count = Numero di messaggi
property-table-count = Numero di tabelle
property-table-names = Nomi delle tabelle
property-column-names = Nomi delle colonne
property-row-count = Numero di righe
property-artist = Artista
property-album-artist = Artista dell'album
property-album = Album
property-genre = Genere
property-year = Anno
property-track = Traccia
property-composer = Compositore
property-loop = Loop
property-root-note = Nota fondamentale
property-tempo = Tempo
property-beats = Battiti

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Contratto di licenza con l'utente finale
eula-version = Versione { $version }
eula-intro = Leggi il contratto qui sotto. Devi accettarlo prima di usare Freally Sourcerer.
eula-scroll-hint = Scorri fino alla fine per abilitare "Accetto".
eula-thanks = Grazie per la lettura.
eula-agree = Accetto
eula-decline = Rifiuta ed esci
eula-error = Impossibile registrare l'accettazione: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Riduci a icona
titlebar-maximize = Ingrandisci
titlebar-restore = Ripristina
titlebar-close = Chiudi

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Anteprima di { $name }
peek-play = Riproduci

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tag…
ctx-note = Nota…
ctx-add-to-collection = Aggiungi a una raccolta
ctx-new-collection = Nuova raccolta…
ctx-remove-from-collection = Togli dalla raccolta
tags-title-one = Tag di { $name }
tags-title-many = Tag di { $count } file
tags-none = Ancora nessun tag.
tags-remove = Togli { $tag }
tags-keep = Tieni { $tag }
tags-add-label = Aggiungi tag
tags-add-placeholder = lavoro, urgente
tags-hint = Separa i tag con virgole. I tag sono conservati accanto all'indice, mai nel file.
note-title = Nota per { $name }
note-label = Nota
note-hint = Una nota vuota toglie la nota.
collection-new-title = Nuova raccolta
collection-rename-title = Rinomina { $name }
collection-name-label = Nome
collection-name-quote = Un nome non può contenere virgolette doppie.
collection-delete-confirm = Eliminare la raccolta { $name }? I suoi file restano dove sono.
sidebar-collections = Raccolte
sidebar-no-collections = Ancora nessuna: clic destro su un risultato, poi Aggiungi a una raccolta.
sidebar-collection-rename = Rinomina { $name }
sidebar-collection-delete = Elimina { $name }
annotation-failed = Non salvato: { $error }
toast-tags-saved-one = Tag salvati
toast-tags-saved-many = Tag salvati su { $count } file
toast-note-saved = Nota salvata
toast-note-removed = Nota tolta
toast-added-to-collection = { $count } aggiunti a { $name }
toast-removed-from-collection = { $count } tolti da { $name }
toast-collection-renamed = Rinominata in { $name }
toast-collection-deleted = { $name } eliminata

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Organizza le macro…
macros-title = Macro
macros-hint = Una macro sta per una ricerca: dalle un nome qui, poi scrivi il nome seguito dai due punti in una ricerca, come work:. Scrivi $1$ nella sua ricerca perché accetti un valore, come by:lovelace.
macros-empty = Ancora nessuna macro.
macros-name = Nome
macros-add = Aggiungi
macros-save = Salva
macros-edit = Modifica
macros-refused = Non salvata: { $reason }
macros-query = Cerca

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Salva istantanea…
menu-search-snapshots = Istantanee…
snapshots-title = Istantanee
snapshots-save-label = Salva la ricerca sullo schermo come
snapshots-save = Salva istantanea
snapshots-empty = Ancora nessuna istantanea.
snapshots-meta = File: { $count } · presa { $date }
snapshots-compare = Confronta con adesso
snapshots-since = Da «{ $name }»
snapshots-added = Aggiunti: { $count }
snapshots-gone = Spariti: { $count }
snapshots-changed = Modificati: { $count }
snapshots-unchanged = Da allora non è cambiato nulla.
snapshots-refused = Non eseguito: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Monitora questa ricerca…
monitors-title = Monitoraggi
monitors-add-label = Monitora la ricerca sullo schermo come
monitors-add = Monitora
monitors-empty = Ancora nessun monitoraggio.
monitors-new-count = Nuovi: { $count }
monitors-paused = In pausa finché la modalità privacy è attiva
monitors-open = Apri
monitors-opened = Nuovi dall'ultima volta: { $count }
monitors-none-new = Niente di nuovo dall'ultima volta.
monitors-refused = Non eseguito: { $reason }
monitors-toast = { $name }: { $count } nuovi
sidebar-monitors = Monitoraggi
sidebar-no-monitors = Nessun monitoraggio

## Build 9 (TASK-053): file hashes
checksum-ask = Per trovare questo checksum si leggono { $files } file ({ $size }). Leggerli adesso?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Cerca
tui-hint = ↑↓ sposta · Tab lente successiva · Invio stampa il percorso · Esc esci
tui-type-to-search = Digita per cercare
tui-searching = Ricerca in corso…
tui-no-matches = Nessun risultato
tui-error = L'indicizzatore non ha risposto: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Cataloghi
catalogues-hint = Ogni unità che Sourcerer ha indicizzato, collegata o no. I file di un'unità scollegata restano trovabili; rinomina un catalogo per distinguere le unità, o dimentica quella che non ricollegherai.
catalogues-empty = Nessuna unità è stata ancora indicizzata.
catalogues-online = Collegata
catalogues-offline = Non collegata
catalogues-name = Nome
catalogues-rename = Rinomina
catalogues-mount = Montata su
catalogues-last-seen = Vista per ultimo
catalogues-holds = Contiene
catalogues-totals = File: { $files } · { $size }
catalogues-forget = Dimentica…
catalogues-forget-plugged-in = Un'unità collegata non può essere dimenticata.
catalogues-forget-confirm = Dimenticare «{ $name }»? I suoi file escono dall'indice di Sourcerer (file: { $files }, { $size }); i file sull'unità non vengono toccati. Se la ricolleghi, viene indicizzata di nuovo.
catalogues-forgotten = «{ $name }» dimenticata (file: { $files }).
catalogues-failed = Impossibile modificare i cataloghi: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Accessibilità
a11y-hint = I colori che hanno un significato vengono ridipinti per la modalità scelta; ogni significato ha anche una parola o un segno.
a11y-color-vision = Visione dei colori
a11y-color-vision-none = Standard
a11y-color-vision-red-green = Rosso-verde
a11y-color-vision-blue-yellow = Blu-giallo
a11y-color-vision-mono = Monocromatico
a11y-contrast = Contrasto
a11y-contrast-system = Come il sistema
a11y-contrast-normal = Normale
a11y-contrast-high = Alto
a11y-motion = Movimento
a11y-motion-system = Come il sistema
a11y-motion-on = Ridotto
a11y-motion-off = Completo
a11y-text-size = Dimensione del testo

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Lascia che gli altri tuoi PC sulla stessa rete di casa cerchino nell'indice di questo PC. Vedono i nomi di file e cartelle, dove si trovano, dimensioni e date, mai il contenuto di un file. Entra solo un PC con un indirizzo di rete privato che ha il token. Nulla è in ascolto finché non lo attivi, e nulla viene annunciato sulla rete.
lan-enable = Lascia che altri PC cerchino in questo
lan-listening = In ascolto su { $address }.
lan-not-listening = Non in ascolto: { $error }
lan-off = Spento: nulla è in ascolto.
lan-started = Ora altri PC possono cercare in questo.
lan-fingerprint = Il certificato di questo PC (l'altro PC mostra lo stesso alla prima connessione):
lan-token-section = Token
lan-token-once = Il token, mostrato solo questa volta. Copialo sull'altro PC:
lan-token-copy = Copia il token
lan-token-copied = Token copiato.
lan-token-kept = Un token è impostato. Si vede solo quando viene creato: creane uno nuovo se ti serve di nuovo (quello vecchio smette di funzionare).
lan-token-none = Un token viene creato la prima volta che lo attivi.
lan-token-made = Nuovo token creato; quello vecchio non funziona più.
lan-failed = Non riuscito: { $error }
lan-remotes-intro = I PC a cui questo si è collegato e il certificato che ognuno ha mostrato la prima volta. Dimenticane uno per ricollegarti dopo che ha creato un nuovo certificato.
lan-remotes-none = Ancora nessuno. Strumenti › Connetti a un altro Sourcerer… si collega a uno.
lan-remotes-forget = Dimentica
lan-remotes-forget-named = Dimentica { $name }
lan-remotes-searched = in ricerca ora
connect-title = Connetti a un altro Sourcerer
connect-address = Indirizzo:
connect-token = Token:
connect-hint = L'indirizzo dell'altro PC sulla tua rete di casa, per esempio 192.168.1.20 (aggiungi :porta se non è 7437), e il token mostrato nelle sue Opzioni › Cerca da un altro PC. Lascia vuoto il token per un PC a cui ti sei già collegato.
connect-go = Connetti
connect-trust-question = Ha risposto questo certificato. Confrontalo con quello in Opzioni › Cerca da un altro PC su quel PC e collegati solo se coincidono:
connect-trust = Coincidono: connetti
connect-connected = Ora la ricerca è in { $name }.
connect-error-address = Questo non è un indirizzo.
connect-error-unreachable = Impossibile raggiungerlo: { $error }
connect-error-changed = Il suo certificato è cambiato dall'ultima connessione. Se quel PC ne ha creato uno nuovo, dimenticalo in Opzioni › Altri PC, poi collegati di nuovo.
connect-error-token = Il token è stato rifiutato.
connect-error-tries = Troppi token sbagliati: riprova tra un minuto.
connect-error-not-connected = Nessun collegamento a un altro PC.
connect-error-refused = Ha rifiutato: { $error }
results-remote-badge = su { $name }
results-remote-badge-title = Trovato su un altro PC: si apre su quel PC, non su questo
remote-open-there = { $name } è su { $pc }: aprilo su quel PC.
