# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Eén zoekopdracht. Elke bron. Elk besturingssysteem.
window-title = Freally Sourcerer
search-placeholder = Zoeken…
about-version = Versie { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Gereed
status-indexed = Geïndexeerd ({ $count } bestanden)
status-indexing = Indexeren… { $done }/{ $total }
status-paused = Gepauzeerd
status-error = Fout
status-result-count-one = { $count } resultaat
status-result-count-many = { $count } resultaten
status-selection = · { $count } geselecteerd
status-selection-size = Geselecteerd: { $size }
status-query-timing = Zoekopdracht: { $ms } ms
status-endpoint-local = Lokale database
status-endpoint-remote = Doorzoekt { $name }

menu-file = Bestand
menu-edit = Bewerken
menu-view = Beeld
menu-search = Zoeken
menu-bookmarks = Bladwijzers
menu-tools = Extra
menu-help = Help

theme-system = Systeem
theme-light = Licht
theme-dark = Donker

lens-filename = Bestandsnaam
lens-content = Inhoud
lens-audio = Audio
lens-similarity = Gelijkenis
lens-similarity-section = Misschien bedoelt u

parse-error-empty = Typ een zoekopdracht om te beginnen.
parse-error-unknown = Onbekende syntaxis hier in de buurt.

action-open = Openen
action-reveal = Tonen in map
action-copy-path = Pad kopiëren
action-copy-name = Naam kopiëren
action-delete = Verwijderen

quick-filter-audio = Audio
quick-filter-video = Video
quick-filter-image = Afbeelding
quick-filter-document = Document
quick-filter-executable = Uitvoerbaar bestand
quick-filter-archive = Archief

wizard-title = Welkom bij Freally Sourcerer
wizard-step-roots = Kies wat je wilt indexeren
wizard-step-hotkey = Kies een globale sneltoets
wizard-step-locale = Kies je taal
wizard-step-theme = Kies een thema
wizard-finish = Voltooien

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Opties
settings-search-placeholder = Opties zoeken…
settings-restore-defaults = Standaardwaarden herstellen
settings-ok = OK
settings-cancel = Annuleren
settings-apply = Toepassen

# Tree nav groups (PRD §8.1.1).
settings-group-general = Algemeen
settings-group-indexes = Indexen
settings-group-lenses = Lenzen
settings-group-network = Netwerk

# Tree nav leaves.
settings-node-ui = UI
settings-node-home = Start
settings-node-search = Zoeken
settings-node-results = Resultaten
settings-node-view = Beeld
settings-node-context-menu = Contextmenu
settings-node-fonts-colors = Lettertypen en kleuren
settings-node-keyboard = Toetsenbord
settings-node-history = Geschiedenis
settings-node-indexes-top = (hoofdniveau)
settings-node-volumes = Volumes
settings-node-folders = Mappen
settings-node-file-lists = Bestandslijsten
settings-node-exclude = Uitsluiten
settings-node-https-server = Zoeken vanaf een andere pc
settings-node-etp-api = Andere pc's
settings-node-privacy = Privacy en updates
settings-node-logs = Logboeken en foutopsporing
settings-node-backup = Back-up, export, reset
settings-node-locale = Landinstelling
settings-node-about = Over

# §8.2 General → UI.
settings-ui-theme = Thema
settings-ui-run-bg = Op de achtergrond uitvoeren
settings-ui-run-bg-hint = Het venster sluiten laat Sourcerer in het systeemvak doordraaien (het pictogram daar is nodig om terug te komen); Bestand › Afsluiten sluit het.
settings-ui-show-tray = Pictogram in systeemvak/menubalk tonen
settings-ui-single-click-tray = Enkele klik op systeemvak/menubalk
settings-ui-new-window-from-tray = Nieuw venster openen via systeemvakpictogram
tray-show = Freally Sourcerer weergeven
settings-ui-new-window-on-launch = Nieuw venster openen bij het starten van Freally Sourcerer
settings-ui-search-as-you-type = Zoeken tijdens het typen
settings-ui-select-on-mouse-click = Zoekopdracht selecteren bij muisklik
settings-ui-focus-on-activate = Zoekbalk focussen bij activeren
settings-ui-full-row-select = Volledige rij selecteren
settings-ui-single-click-open = Openen met enkele klik
settings-ui-underline-titles = Pictogramtitels onderstrepen
settings-ui-row-density = Resultaatdichtheid
settings-ui-row-density-compact = Compact (32 px)
settings-ui-row-density-comfortable = Comfortabel (44 px)
settings-ui-show-timing-badges = Tijdsindicatoren per lens tonen
settings-ui-anim-crossfade = Geanimeerde overgang tussen thema's

# §8.3 General → Home.
settings-home-match-case = Hoofdlettergevoelig
settings-home-match-whole-word = Heel woord zoeken
settings-home-match-path = Pad doorzoeken
settings-home-match-diacritics = Diakritische tekens meenemen
settings-home-match-regex = Reguliere expressie gebruiken
settings-home-search = Zoeken (aangepaste standaardzoekopdracht)
settings-home-filter = Filter
settings-home-sort = Sorteren
settings-home-view = Beeld
settings-home-index = Index
settings-home-default-lens-visibility = Standaard zichtbaarheid van lenzen
settings-home-default-lens-result-limits = Standaard resultaatlimieten per lens

# §8.4 General → Search.
settings-search-fast-ascii = Snel ASCII-zoeken
settings-search-mp-sep = Pad doorzoeken wanneer een zoekterm een padscheidingsteken bevat
settings-search-mw-fn = Volledige bestandsnaam zoeken bij gebruik van jokertekens
settings-search-lit-ops = Letterlijke operatoren toestaan
settings-search-paren = Groeperen met ronde haakjes toestaan
settings-search-env = Omgevingsvariabelen uitvouwen
settings-search-fwd-slash = Voorwaartse schuine strepen vervangen door backslashes
settings-search-precedence = Operatorvoorrang
settings-search-strict-everything = Strikte Everything-syntaxismodus
settings-search-auto-regex = Reguliere expressie automatisch detecteren
settings-search-mod-comp = Aanvullingen voor modifiers
settings-search-parse-tree = Ontledingsboom tonen bij zweven

# §8.5 General → Results.
settings-results-hide-empty = Resultaten verbergen wanneer de zoekopdracht leeg is
settings-results-clear-on-search = Selectie wissen bij zoeken
settings-results-close-on-execute = Venster sluiten bij uitvoeren
settings-results-dbl-path = Pad openen met dubbelklik in padkolom
settings-results-auto-scroll = Weergave automatisch scrollen
settings-results-dquote-copy = Met dubbele aanhalingstekens kopiëren als pad
settings-results-no-ext-rename = Extensie niet selecteren bij hernoemen
settings-results-sort-date-desc = Datum eerst aflopend sorteren
settings-results-sort-size-desc = Grootte eerst aflopend sorteren
settings-results-list-focus = Focus op resultaatlijst
settings-results-icon-prio = Prioriteit voor laden van pictogrammen
settings-results-thumb-prio = Prioriteit voor laden van miniaturen
settings-results-ext-prio = Prioriteit voor laden van uitgebreide informatie
settings-results-group-by-lens = Resultaten groeperen per lens
settings-results-snippet-inline = Fragmentvoorbeeld inline tonen

# §8.6 General → View.
settings-view-double-buffer = Dubbele buffering
settings-view-alt-rows = Afwisselende rijkleur
settings-view-row-mouseover = Rij markeren bij muisover
settings-view-highlight-terms = Gemarkeerde zoektermen tonen
settings-view-status-show-selected = Geselecteerd item in statusbalk tonen
settings-view-rc-with-sel = Resultaataantal samen met selectieaantal tonen
settings-view-status-show-size = Grootte in statusbalk tonen
settings-view-tooltips = Knopinfo tonen
settings-view-update-on-scroll = Weergave direct bijwerken na scrollen
settings-view-size-format = Grootteformaat
settings-view-selection-rect = Selectierechthoek
settings-view-audio-badges = LUFS-/codec-/lengte-indicatoren op audiorijen tonen
settings-view-similarity-score = Gelijkenisscore op gelijkenisrijen tonen
settings-view-preview-pane = Voorbeeldvenster
settings-view-hover-preview = Een voorbeeld tonen bij zweven
settings-view-hover-delay = Zweefvoorbeeld opent na
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = Zweefvoorbeeld speelt geluid af

# §8.7 General → Context Menu.
settings-context-menu-visibility = Zichtbaarheid
settings-context-menu-show = Tonen
settings-context-menu-shift = Alleen tonen wanneer Shift ingedrukt is
settings-context-menu-hide = Verbergen
settings-context-menu-command = Opdrachtmacro
settings-context-menu-open-folders = Openen (mappen)
settings-context-menu-open-files = Openen (bestanden)
settings-context-menu-open-path = Pad openen
settings-context-menu-explore = Verkennen
settings-context-menu-explore-path = Pad verkennen
settings-context-menu-copy-name = Naam naar klembord kopiëren
settings-context-menu-copy-path = Pad naar klembord kopiëren
settings-context-menu-copy-full-name = Volledige naam naar klembord kopiëren
settings-context-menu-reveal = Tonen in Freally Sourcerer
settings-context-menu-send-to = Naar Freally Sourcerer sturen (pad)

# §8.8 General → Fonts & Colors.
settings-fc-font = Lettertype
settings-fc-size = Grootte
settings-fc-state-normal = Normaal
settings-fc-state-highlighted = Gemarkeerd
settings-fc-state-current-sort = Huidige sortering
settings-fc-state-current-sort-h = Huidige sortering (gemarkeerd)
settings-fc-state-selected = Geselecteerd
settings-fc-state-selected-h = Geselecteerd (gemarkeerd)
settings-fc-state-inactive-selected = Inactief geselecteerd
settings-fc-state-inactive-selected-h = Inactief geselecteerd (gemarkeerd)
settings-fc-foreground = Voorgrond
settings-fc-background = Achtergrond
settings-fc-bold = Vet
settings-fc-italic = Cursief
settings-fc-default = Standaard
settings-fc-per-lens-accent = Accent per lens
settings-fc-theme-inherit = Aangepaste kleuren automatisch omkeren bij thema-wisseling

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Globale sneltoets
settings-keyboard-hotkey-unavailable = { $chord } kan niet worden gebruikt: een ander programma of het systeem gebruikt deze al.
settings-keyboard-new-window = Sneltoets nieuw venster
settings-keyboard-show-window = Sneltoets venster tonen
settings-keyboard-toggle-window = Sneltoets venster wisselen
settings-keyboard-show-commands = Opdrachten tonen die bevatten
settings-keyboard-add-chord = + Toetsencombinatie toevoegen
settings-keyboard-remove-chord = Verwijderen

# §8.10 History.
settings-history-search-enable = Zoekgeschiedenis inschakelen
settings-history-search-keep = Zoekgeschiedenis { $days } dagen bewaren
settings-history-run-enable = Uitvoeringsgeschiedenis inschakelen
settings-history-run-keep = Uitvoeringsgeschiedenis { $days } dagen bewaren
settings-history-clear-now = Nu wissen
settings-history-privacy-mode = Privacymodus
settings-history-per-lens = Geschiedenis per lens

# §8.11 Indexes (top-level).
settings-ix-database-location = Databaselocatie
settings-ix-multiuser = Bestandsnaam multi-userdatabase
settings-ix-compress = Database comprimeren
settings-ix-recent-changes = Recente wijzigingen indexeren
settings-ix-file-size = Bestandsgrootte indexeren
settings-ix-fast-size-sort = Snel sorteren op grootte
settings-ix-folder-size = Mapgrootte indexeren
settings-ix-fast-folder-size-sort = Snel sorteren op mapgrootte
settings-ix-date-created = Aanmaakdatum indexeren
settings-ix-fast-date-created = Snel sorteren op aanmaakdatum
settings-ix-date-modified = Wijzigingsdatum indexeren
settings-ix-fast-date-modified = Snel sorteren op wijzigingsdatum
settings-ix-date-accessed = Toegangsdatum indexeren
settings-ix-fast-date-accessed = Snel sorteren op toegangsdatum
settings-ix-attributes = Kenmerken indexeren
settings-ix-fast-attributes = Snel sorteren op kenmerken
settings-ix-fast-path-sort = Snel sorteren op pad
settings-ix-fast-extension-sort = Snel sorteren op extensie
settings-ix-force-rebuild = Opnieuw opbouwen forceren
settings-ix-compact = Index comprimeren
settings-ix-verify = Index verifiëren
settings-ix-integrity-policy = Beleid voor indexintegriteit
settings-ix-memory-budget = Geheugenbudget voor indexeerprogramma
settings-ix-throttle = Beperking van achtergrondindexering

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Nieuwe vaste volumes automatisch opnemen
settings-vol-auto-removable = Nieuwe verwisselbare volumes automatisch opnemen
settings-vol-detected = Gedetecteerde volumes
settings-vol-include = Opnemen in index
settings-vol-include-only = Alleen opnemen (glob/regex)
settings-vol-enable-usn = USN Journal inschakelen
settings-vol-enable-fsevents = FSEvents-stream inschakelen
settings-vol-enable-inotify = inotify inschakelen (of fanotify indien verhoogd)
settings-vol-buffer = Journalbuffergrootte (KB)
settings-vol-allocation-delta = Toewijzingsdelta (KB)
settings-vol-load-recent = Recente wijzigingen uit journal laden bij opstarten
settings-vol-monitor = Wijzigingen bewaken
settings-vol-recreate-journal = Journal opnieuw maken
settings-vol-reset-stream = FSEvents-stream resetten
settings-vol-upgrade-fanotify = Upgraden naar fanotify (polkit)
settings-vol-remove = Verwijderen

# §8.13 Indexes → Folders.
settings-folders-watched = Bewaakte mappen
settings-folders-add = Toevoegen…
settings-folders-rescan-now = Nu opnieuw scannen
settings-folders-rescan-all = Alles nu opnieuw scannen
settings-folders-monitor = Wijzigingen proberen te bewaken
settings-folders-buffer = Buffergrootte
settings-folders-rescan-on-full = Opnieuw scannen bij volle buffer

# §8.14 Indexes → File Lists.
settings-flists-add = Toevoegen…
settings-flists-monitor = Wijzigingen bewaken
settings-flists-editor = Editor voor bestandslijsten…
settings-flists-format = Indeling bestandslijst
settings-flists-format-text = Tekst (één pad per regel)
settings-flists-format-json = JSON (met metadata)
settings-flists-format-srcb = Freally Bundle (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Verborgen bestanden en mappen uitsluiten
settings-exclude-system = Systeembestanden en -mappen uitsluiten
settings-exclude-list-en = Uitsluitlijst inschakelen
settings-exclude-folders = Mappen uitsluiten
settings-exclude-include-only-files = Alleen bestanden opnemen (glob)
settings-exclude-files = Bestanden uitsluiten (glob)
settings-exclude-os-recommended = Door besturingssysteem aanbevolen uitsluitingen toepassen
settings-exclude-by-class = Uitsluiten op extensieklasse

# §8.16 Lenses → Filename.
settings-lf-trigram = Agressiviteit van trigram-voorfilter
settings-lf-suffix-mem = Geheugenbudget voor suffixarray
settings-lf-wildcard-limit = Limiet voor jokertekenuitbreiding
settings-lf-regex-timeout = Time-out voor reguliere expressie

# §8.17 Lenses → Content.
settings-lc-enable = Inhoudslens inschakelen
settings-lc-time-budget = Tijdsbudget per document
settings-lc-mem-ceiling = Geheugenplafond per document
settings-lc-snippet-len = Fragmentlengte
settings-lc-stop-words = Taal voor stopwoorden
settings-lc-re-extract = Opnieuw extraheren bij instellingswijziging
settings-lc-verify-blobs = Controlesommen van geëxtraheerde-tekstblobs verifiëren bij lezen

# §8.18 Lenses → Audio.
settings-la-enable = Audiolens inschakelen
settings-la-lufs-ref = LUFS-referentiestandaard
settings-la-peak-compute = Piek berekenen via
settings-la-silence-thresh = Stiltedrempel
settings-la-re-extract-modify = Opnieuw extraheren bij wijzigingsgebeurtenis

# §8.19 Lenses → Similarity.
settings-ls-enable = Gelijkenislens inschakelen
settings-ls-sig-size = MinHash-signatuurgrootte (k)
settings-ls-bands = LSH-banden
settings-ls-recall = Recall-drempel
settings-ls-result-cap = Resultaatlimiet

# §8.20 Lenses → Custom.
settings-custom-registry = Register
settings-custom-trust = Vertrouwen
settings-custom-refresh-hashes = Hashes vernieuwen

# §8.21-§8.22 Network.
settings-net-bind = Luisteren op adres
settings-net-port = Luisteren op poort
settings-net-token-regen = Nieuw token maken

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Automatisch bijwerken
settings-privacy-prerelease = Pre-releasekanaal
settings-privacy-network-policy = Beleid voor netwerkaanvragen

# §8.24 Logs & Debug.
settings-logs-level = Logniveau
settings-logs-location = Locatie van logbestand
settings-logs-retention = Bewaartermijn logboeken
settings-logs-debug-overlay = Foutopsporingsoverlay tonen
settings-logs-open-folder = Logmap openen
settings-logs-export-bundle = Diagnostiekbundel exporteren

# §8.25 Backup, Export, Reset.
settings-backup-export = Instellingen exporteren
settings-backup-import = Instellingen importeren
settings-backup-export-bookmarks = Bladwijzerbundel exporteren
settings-backup-import-bookmarks = Bladwijzerbundel importeren
settings-backup-reset-all = Alle instellingen terugzetten naar standaardwaarden

# §8.26 Locale.
settings-locale-current = Huidige landinstelling
settings-locale-rtl-preview = RTL-voorbeeld
settings-locale-date-format = Datumnotatie
settings-locale-number-format = Getalnotatie

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Licentie
settings-about-credits = Met dank aan
settings-about-notices = Open-sourcevermeldingen

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Wizard voor eerste keer opstarten
wizard-step-of-total = Stap { $step } van { $total }
wizard-roots-hint = Voeg de mappen of volumes toe die je door Freally Sourcerer wilt laten bewaken. Je kunt dit later wijzigen via de indexinstellingen.
wizard-browse = Bladeren…
wizard-roots-placeholder = …of plak een pad
wizard-roots-add = Toevoegen
wizard-roots-remove = Verwijderen
wizard-roots-empty = Nog geen bronnen geconfigureerd.
wizard-locale-hint = Freally Sourcerer is beschikbaar in 18 talen. Je kunt later wisselen.
wizard-theme-hint = Systeem volgt de weergave-instelling van je besturingssysteem.
wizard-back = Terug
wizard-next = Volgende

# Status bar polish.
statusbar-hotkey-hint = Sneltoets: { $hotkey }
statusbar-cycle-theme = Door thema's bladeren
statusbar-indexed-suffix = geïndexeerd

# Results / lenses.
lens-expand = Lens uitvouwen
lens-collapse = Lens samenvouwen
lens-no-matches = Geen overeenkomsten in deze lens.

# Preview pane.
preview-header = Voorbeeld
preview-loading = Laden…
preview-select-file = Selecteer een bestand voor een voorbeeld.
preview-unavailable = Geen voorbeeld beschikbaar

# Bookmarks.
bookmarks-label = ★ Bladwijzers
bookmarks-empty-hint = Nog geen bladwijzers. Druk op Ctrl+D om de huidige zoekopdracht op te slaan.
bookmarks-organize-title = Bladwijzers ordenen
bookmarks-organize-empty = Nog geen bladwijzers.
bookmarks-rename = Hernoemen
bookmarks-close = Sluiten

# Settings tree extras.
settings-group-history = Geschiedenis
settings-group-privacy = Privacy en updates
settings-group-logs = Logboeken en foutopsporing
settings-group-backup = Back-up, export, reset
settings-tree-custom-lens = Aangepast
settings-unsaved-changes = niet-opgeslagen wijzigingen

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Sluiten
about-notices = Kennisgevingen van derden

# Connect endpoint dialog.

# UI panel.
ui-hint = Thema, integratie met systeemvak/menubalk, zoeken tijdens het typen, rijdichtheid. Directe pariteit met voidtools Everything plus toevoegingen van Freally Sourcerer, gemarkeerd met (+).
ui-section-theme = Thema
ui-theme-system-default = Systeem (standaard)
ui-section-tray = Systeemvak/menubalk
ui-section-search-behavior = Zoekgedrag
ui-section-result-rows = Resultaatrijen
ui-single-click-system-default = Systeeminstellingen (standaard)
ui-single-click-always = Altijd enkele klik
ui-single-click-always-double = Altijd dubbelklik
ui-underline-always = Altijd
ui-underline-on-hover = Bij zweven
ui-underline-never = Nooit

# Home panel.
home-hint = Standaardwaarden geladen bij het starten van de app — elk vervolgkeuzemenu kan op "Laatste waarde gebruiken" blijven staan of een vaste waarde vastzetten. Lenszichtbaarheid/resultaatlimieten zijn toevoegingen van Freally Sourcerer (+).
home-section-match = Standaardwaarden voor overeenkomst
home-section-search-sort = Standaardwaarden voor zoeken en sorteren
home-search-placeholder = Standaard leeg
home-section-index = Indexbron
home-file-list-path = Pad naar bestandslijst
home-https-endpoint = URL van HTTPS-API-eindpunt
home-endpoint-token = Token (vingerafdruk getoond)

# Backup panel.
backup-section-settings = Instellingen (+)
backup-section-bookmarks = Bladwijzers + aangepaste extractors (+)
backup-section-reset = Reset
backup-toast-exported = Instellingen geëxporteerd naar { $path }
backup-toast-export-failed = Export mislukt: { $error }
backup-toast-imported = Instellingen geïmporteerd
backup-toast-import-failed = Import mislukt: { $error }
backup-toast-bookmarks-exported = Bladwijzers geëxporteerd
backup-toast-bookmarks-export-failed = Export van bladwijzers mislukt: { $error }
backup-toast-bookmarks-imported = Bladwijzers geïmporteerd
backup-toast-bookmarks-import-failed = Import van bladwijzers mislukt: { $error }
backup-confirm-reset = Alle instellingen terugzetten naar standaardwaarden? Dit kan niet ongedaan worden gemaakt (het dialoogvenster blijft open).
backup-confirm-import-commands = Dit instellingenbestand voegt aangepaste opdrachten toe die programma's op uw computer kunnen uitvoeren: { $programs }. Importeren?
backup-toast-reset = Alle instellingen gereset

# Keyboard panel.
keyboard-section-global = Globale sneltoetsen
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Opdrachten
keyboard-placeholder-command = opdracht-id (bijv. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Zoekgeschiedenis
history-section-run = Uitvoeringsgeschiedenis
history-section-privacy = Privacy (+)
history-record-filename = Geschiedenis van bestandsnaamlens vastleggen
history-record-content = Geschiedenis van inhoudslens vastleggen
history-record-audio = Geschiedenis van audiolens vastleggen
history-record-similarity = Geschiedenis van gelijkenislens vastleggen

# Locale panel.
locale-section-language = Taal (+)
locale-section-time-date = Tijd/datum (+)
locale-date-os = Standaard besturingssysteem
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Aangepast
locale-date-custom-format = Aangepaste notatie
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Getallen (+)
locale-number-os = Standaard besturingssysteem
locale-number-custom = Aangepast
locale-thousands-sep = Scheidingsteken voor duizendtallen
locale-decimal-sep = Decimaalscheidingsteken

# Folders panel.
folders-hint = Aanvullende bewaakte mappen naast de standaardvolumes.
folders-list-title = Bewaakte mappen
folders-empty = Nog geen mappen toegevoegd.
folders-remove = Verwijderen
folders-section-title-dynamic = Instellingen voor { $path }
folders-section-schedule = Schema voor opnieuw scannen
folders-schedule-daily = Elke dag om HH:MM
folders-schedule-hours = Elke N uur
folders-schedule-minutes = Elke N minuten
folders-minutes = Minuten
folders-network-note = Een map op een andere computer: die heeft geen wijzigingslogboek dat deze pc kan lezen, dus wordt hij volgens schema opnieuw gescand (elke 30 minuten tenzij je dat wijzigt), nooit bewaakt.
folders-schedule-never = Nooit
folders-hour = Uur
folders-minute = Minuut
folders-hours = Uren
folders-id-label = Map-ID (alleen-lezen)
folders-select-prompt = Selecteer een map om deze te configureren.
folders-section-extras = Freally Sourcerer-extra's (+)
folders-extras-note = Opnieuw scannen bij hervatten uit slaapstand is in deze build standaard ingeschakeld; de schakelaar wordt in de afwerkingsronde van fase 13 toegevoegd aan de bedieningselementen op mapniveau.

# Volumes panel.
volumes-hint = Platformonafhankelijke tegenhanger van de NTFS-/ReFS-panelen van voidtools Everything. Detecteert automatisch NTFS/ReFS/exFAT/FAT32 (Win), APFS/HFS+ (macOS), ext4/Btrfs/ZFS/XFS/F2FS (Linux).
volumes-section-auto-include = Automatisch opnemen
volumes-list-title = Gedetecteerde volumes
volumes-detecting = Detecteren…
volumes-empty = Geen volumes gedetecteerd.
volumes-select-prompt = Selecteer een volume om dit te configureren.

# About panel polish.
about-section-version = Versie (+)
about-section-license = Licentie (+)
about-license-text = Vrije software onder de GNU AGPL, versie 3. Een commerciële licentie is op aanvraag beschikbaar.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Met dank aan (+)
about-credits-inspired = Geïnspireerd door Everything van voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Projectrepository

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Bevat opdrachten om met Freally Sourcerer te werken.
menu-file-new-window = Nieuw zoekvenster
menu-file-open-list = Bestandslijst openen…
menu-file-close-list = Bestandslijst sluiten
menu-file-close = Sluiten
menu-file-export-results = Resultaten exporteren…
menu-file-exit = Afsluiten

# Edit menu.
menu-edit-hint = Bevat opdrachten om zoekresultaten te bewerken.
menu-edit-cut = Knippen
menu-edit-copy = Kopiëren
menu-edit-paste = Plakken
menu-edit-copy-to-folder = Naar map kopiëren…
menu-edit-move-to-folder = Naar map verplaatsen…
menu-edit-select-all = Alles selecteren
menu-edit-invert-selection = Selectie omkeren
menu-edit-delete = Verwijderen…
menu-edit-select-dupes = Duplicaten selecteren
menu-edit-keep-oldest = Het oudste houden
menu-edit-keep-newest = Het nieuwste houden
menu-edit-keep-shortest = Het kortste pad houden
delete-confirm-bin-one = Dit bestand naar de Prullenbak verplaatsen?
delete-confirm-bin-many = Deze { $count } bestanden naar de Prullenbak verplaatsen?
delete-confirm-trash-one = Dit bestand naar de Prullenbak verplaatsen?
delete-confirm-trash-many = Deze { $count } bestanden naar de Prullenbak verplaatsen?
menu-edit-advanced = Geavanceerd
menu-edit-copy-full-name = Volledige naam kopiëren
menu-edit-copy-path = Pad kopiëren
menu-edit-copy-filename = Bestandsnaam kopiëren
menu-edit-copy-as-json = Kopiëren als JSON
menu-edit-copy-with-metadata = Kopiëren met metadata

# View menu.
menu-view-hint = Bevat opdrachten om de weergave aan te passen.
menu-view-filters = Filters
menu-view-preview = Voorbeeld
menu-view-status-bar = Statusbalk
menu-view-thumbs-xl = Extra grote miniaturen
menu-view-thumbs-l = Grote miniaturen
menu-view-thumbs-m = Middelgrote miniaturen
menu-view-details = Details
menu-view-window-size = Venstergrootte
menu-view-window-size-hint = Bevat opdrachten om de grootte van het venster aan te passen.
menu-view-window-small = Klein
menu-view-window-medium = Middel
menu-view-window-large = Groot
menu-view-window-auto = Automatisch aanpassen
menu-view-zoom = Zoomen
menu-view-zoom-hint = Bevat opdrachten om de letter- en pictogramgrootte aan te passen.
menu-view-zoom-in = Inzoomen
menu-view-zoom-out = Uitzoomen
menu-view-zoom-reset = Resetten
menu-view-sort-by = Sorteren op
menu-view-sort-by-hint = Bevat opdrachten om de resultaatlijst te sorteren.
menu-view-sort-name = Naam
menu-view-sort-path = Pad
menu-view-sort-size = Grootte
menu-view-sort-ext = Extensie
menu-view-sort-type = Type
menu-view-sort-modified = Wijzigingsdatum
menu-view-sort-attributes = Kenmerken
menu-view-sort-run-count = Aantal uitvoeringen
menu-view-sort-run-date = Datum uitgevoerd
menu-view-sort-length = Lengte
menu-view-sort-similarity = Gelijkenisscore
menu-view-sort-asc = Oplopend
menu-view-sort-desc = Aflopend
menu-view-go-to = Ga naar
menu-view-refresh = Vernieuwen
menu-view-theme = Thema
menu-view-theme-hint = Wisselen tussen systeem-, lichte of donkere thema's.
menu-view-lenses = Lenzen
menu-view-lenses-hint = Zichtbaarheid van elke lens in de resultaatlijst in-/uitschakelen.
menu-view-on-top = Op voorgrond
menu-view-on-top-hint = Bevat opdrachten om dit venster boven andere vensters te houden.
menu-view-on-top-never = Nooit
menu-view-on-top-always = Altijd
menu-view-on-top-while-searching = Tijdens zoeken

# Search menu.
menu-search-hint = Bevat zoekschakelaars.
menu-search-match-case = Hoofdlettergevoelig
menu-search-match-whole-word = Heel woord zoeken
menu-search-match-path = Pad doorzoeken
menu-search-match-diacritics = Diakritische tekens meenemen
menu-search-enable-regex = Reguliere expressie inschakelen
menu-search-advanced = Geavanceerd zoeken…
menu-search-add-to-filters = Aan filters toevoegen…
menu-search-organize-filters = Filters ordenen…
menu-search-filter-everything = Everything
menu-search-filter-archive = Gecomprimeerd (archief)
menu-search-filter-folder = Map
menu-search-filter-custom = Aangepast filter…

# Bookmarks menu.
menu-bookmarks-hint = Bevat opdrachten om met bladwijzers te werken.
menu-bookmarks-add = Aan bladwijzers toevoegen
menu-bookmarks-organize = Bladwijzers ordenen…

# Tools menu.
menu-tools-hint = Bevat opdrachten voor extra functies.
menu-tools-connect = Verbinden met een andere Sourcerer…
menu-tools-disconnect = Verbinding met de andere Sourcerer verbreken
menu-tools-file-list-editor = Editor voor bestandslijsten…
menu-tools-index-maintenance = Indexonderhoud
menu-tools-index-maintenance-hint = Hulpmiddelen voor indexonderhoud.
menu-tools-verify-index = Index verifiëren…
menu-tools-compact-index = Index comprimeren…
menu-tools-rebuild-index = Opnieuw opbouwen van index forceren…
menu-tools-custom-extractor = Beheer aangepaste extractors…
menu-tools-custom-extractor-hint = Wasm-sandboxed aangepaste extractors beheren.
menu-tools-options = Opties…

# Help menu.
menu-help-hint = Bevat helpopdrachten.
menu-help-help = Freally Sourcerer Help
menu-help-search-syntax = Zoeksyntaxis
menu-help-regex-syntax = Syntaxis reguliere expressies
menu-help-audio-ref = Naslagwerk audiomodifiers
menu-help-similarity-ref = Naslagwerk gelijkenismodifiers
menu-help-cli-options = Opdrachtregelopties
menu-help-website = Freally Sourcerer-website
menu-help-check-updates = Controleren op updates…
menu-help-sponsor = Sponsoren/doneren
menu-help-about = Over Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Naam
column-path = Pad
column-size = Grootte
column-modified = Gewijzigd
column-type = Type
column-ext = Ext
column-sort-by = Sorteren op { $name }
column-resize = Kolom { $name } vergroten/verkleinen

# Section subtitle bars used inside multiple settings panels.
section-behavior = Gedrag
section-rendering = Weergave
section-status-bar = Statusbalk
section-display-format = Weergavenotatie
section-loading-priority = Laadprioriteit
section-compatibility = Compatibiliteit
section-storage = Opslag
section-index-fields = Indexvelden
section-maintenance = Onderhoud
section-logging = Logboekregistratie
section-tools = Extra
section-privacy = Privacy
section-auto-update = Automatisch bijwerken (+)
section-bind = Server
section-lens = Lens
section-budgets = Budgetten
section-other = Overig
section-per-format-mode = Modus per formaat
section-loudness = Luidheid
section-tuning = Afstemming (+)
section-minhash-lsh = MinHash + LSH-parameters (+)
section-top-level = Hoofdniveau
section-file-globs = Bestandsglobs
section-file-list-settings = Instellingen voor geselecteerde bestandslijst
section-editor-format = Editor + formaat (E + +)
section-api-server = Verbonden pc's
section-freally-extras = Freally Sourcerer-extra's (+)
section-freally-additions = Freally Sourcerer-toevoegingen (+)
section-freally-extensions = Freally Sourcerer-uitbreidingen (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Laatste waarde gebruiken
opt-use-last-value-default = Laatste waarde gebruiken (standaard)
opt-low = Laag
opt-normal-default = Normaal (standaard)
opt-high = Hoog
opt-disabled = Uitgeschakeld
opt-off = Uit
opt-on-battery = Bij accugebruik
opt-always = Altijd
opt-clamp-default = Begrenzen (standaard)
opt-wrap = Omslaan
opt-none = Geen
opt-strict-refuse = Strikt (zoekopdrachten weigeren bij beschadiging)
opt-lenient-warn = Soepel (waarschuwen maar zoeken)
opt-system-default = Standaard besturingssysteem
opt-drag-select = Slepen om te selecteren
opt-auto-binary = Automatisch (binair)
opt-auto-decimal = Automatisch (decimaal)

# Unit suffixes shown next to number inputs.
unit-days = dagen
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Direct
opt-lazy-default = Lui (standaard)
opt-on = Aan
opt-on-default = Aan (standaard)
opt-all = Alles
opt-weekly = Wekelijks
opt-monthly = Maandelijks
opt-name-asc = Naam oplopend
opt-name-desc = Naam aflopend
opt-size-asc = Grootte oplopend
opt-size-desc = Grootte aflopend
opt-modified-asc = Wijzigingsdatum oplopend
opt-modified-desc = Wijzigingsdatum aflopend
opt-compact = Compact
opt-comfortable = Comfortabel
opt-details = Details
opt-thumbnails = Miniaturen
opt-local-db-default = Lokale database (standaard)
opt-file-list = Bestandslijst
opt-https-endpoint = HTTPS-API-eindpunt
opt-right-default = Rechts (standaard)
opt-bottom = Onder
opt-or-and-default = OR > AND (standaard)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (standaard)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = True peak (4× oversampling, standaard)
opt-sample-peak = Sample peak
opt-auto-per-doc = Automatisch (per document)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (standaard)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } kopieën · { $bytes }
dupe-group-same-contents = Zelfde inhoud · { $size }
status-comparing-contents = Inhoud vergelijken: { $done } van { $total } bestanden
status-file-list = Bestandslijst: { $name }
status-file-list-truncated = Toont de eerste 5.000 items
refine-label = Binnen resultaten
refine-input-label = De huidige resultaten verfijnen
refine-placeholder = Typ om te verfijnen, Enter om toe te voegen
refine-count = { $shown } van { $total }
refine-remove-chip = Verfijning { $term } verwijderen
refine-clear = Wissen
refine-close = Verfijnbalk sluiten
menu-search-within-results = Binnen resultaten zoeken
ctx-menu-label = Acties voor resultaat
ctx-open = Openen
ctx-reveal = Tonen in bestandsbeheer
ctx-view-hits = Treffers in context bekijken
ctx-open-with = Openen met
ctx-open-with-none = Geen geregistreerde toepassingen
ctx-loading = Laden…
ctx-copy-contents = Inhoud kopiëren
ctx-copy-as-file = Als bestand kopiëren
ctx-copy-path-list = Padlijst kopiëren
ctx-quote-lines = Eén per regel
ctx-quote-quoted = Tussen aanhalingstekens
ctx-quote-space = Gescheiden door spaties
ctx-quote-escaped = Shell-escaped
ctx-terminal-here = Terminal hier openen
ctx-delete = Verwijderen…
verb-failed = { $verb } mislukt: { $error }
hitviewer-title = Treffers in { $name }
hitviewer-no-matches = Geen treffers
hitviewer-match-position = Treffer { $current } van { $total }
hitviewer-prev = Vorige
hitviewer-next = Volgende
hitviewer-loading = Bezig met extraheren…
hitviewer-extractor = Geëxtraheerd door { $id }
hitviewer-truncated = Document ingekort voor weergave
hitviewer-keys = F3 volgende · Shift+F3 vorige · Esc sluiten
close = Sluiten
toast-dismiss = Sluiten
toast-file-list-opened = { $name } geopend — { $count } items
toast-file-list-open-failed = Kon de bestandslijst niet openen: { $error }
toast-export-done = { $written } resultaten geëxporteerd als { $format }
toast-export-lossy = { $written } van { $total } resultaten geëxporteerd als { $format }
toast-export-failed = Export mislukt: { $error }
toast-search-failed = Zoeken mislukt: { $error }
toast-new-window-failed = Kan geen nieuw zoekvenster openen: { $error }
toast-settings-save-failed = Kan instellingen niet opslaan: { $error }
toast-settings-reset-failed = Kan standaardwaarden niet herstellen: { $error }
toast-index-root-failed = Kan { $path } niet aan de index toevoegen: { $error }
report-button = Melden
report-unavailable = De meldpagina kon niet worden geopend.
report-crashed = Freally Sourcerer is de vorige keer onverwacht gestopt.
report-dismiss = Negeren
settings-privacy-reports = Foutrapporten worden alleen aangeboden wanneer Freally Sourcerer een fout maakt of crasht. ‘Melden’ opent de meldpagina op freallyproducts.com in uw browser en toont precies wat het rapport bevat: waar in de app het misging, de app-versie en uw besturingssysteem, waarbij van elk bestandspad alleen de bestandsnaam overblijft. Er wordt niets verstuurd tenzij u het zelf vanaf die pagina verstuurt.
logs-crash-drills = Crashrapport-oefeningen
logs-simulate-crash = Een crashrapport simuleren
logs-force-crash = Een testcrash forceren en afsluiten
updates-check-now = Nu op updates controleren
updates-checking = Bezig met controleren…
updates-last-checked = Laatst gecontroleerd
updates-never-checked = Nooit
updates-current = U gebruikt de nieuwste release ({ $current }).
updates-available = Versie { $version } is beschikbaar. U gebruikt { $current }.
updates-confirm-title = Update installeren
updates-confirm-body = Freally Sourcerer { $version } is beschikbaar.\n\nU gebruikt { $current }. Wilt u Freally Sourcerer sluiten en de nieuwe versie nu installeren?
updates-confirm-yes = Ja, installeren
updates-confirm-no = Nu niet
updates-installing = { $version } wordt gedownload en geïnstalleerd… Freally Sourcerer wordt gesloten.
updates-failed = Bijwerken mislukt: { $error }
updates-notes-heading = Wat is er nieuw
toast-copied-paths = { $count } paden gekopieerd
toast-copied-contents = Inhoud van { $name } gekopieerd
toast-copied-files = { $count } bestanden gekopieerd
settings-node-custom-commands = Aangepaste opdrachten
settings-custom-commands-hint = Opdrachten die je hier toevoegt verschijnen in het rechtsklikmenu van resultaten. Gebruik { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } en { "{" }ext{ "}" } in de argumenten.
settings-custom-commands-empty = Nog geen aangepaste opdrachten.
settings-custom-commands-unnamed = Naamloze opdracht
settings-custom-commands-name = Naam
settings-custom-commands-program = Programma
settings-custom-commands-args = Argumenten
settings-custom-commands-extensions = Alleen voor extensies
settings-custom-commands-add = Opdracht toevoegen
did-you-mean-label = Bedoelde u
menu-search-match-phonetic = CJK-fonetiek matchen

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Indexstatus…
health-title = Indexstatus
health-loading = Indexstatus wordt gelezen…
health-all-good = Alle bewaakte locaties zijn bijgewerkt.
health-no-watched-roots = Er worden nog geen mappen geïndexeerd.
health-col-volume = Locatie
health-col-status = Status
health-col-lag = Vertraging
health-col-last-event = Laatste wijziging
health-col-applied = Toegepast
health-col-dropped = Verloren
health-col-queue = Wachtrij
health-status-live = Live
health-status-scan-only = Alleen scan
health-lag-value = { $last } ms (piek { $max } ms)
health-no-events-yet = Nog geen wijzigingen
health-never = Nooit
health-ago = { $secs } s geleden
health-legend = De vertraging is de tijd tussen een wijziging op schijf en het verschijnen ervan in de resultaten. ‘Toegepast’ telt geïndexeerde gebeurtenissen, samengevoegde gebeurtenissen tussen haakjes.
health-extraction-untracked = De achterstand bij inhoudsextractie wordt nog niet bijgehouden.
health-extraction-backlog = Achterstand bij inhoudsextractie: { $count }
health-fix-rebuild = Index opnieuw opbouwen
health-advice-journal-stream-reset = Het besturingssysteem heeft de wijzigingsstroom op { $root } weggegooid. Wijzigingen van tussentijds ontbreken in de index — opnieuw opbouwen herstelt ze.
health-advice-events-dropped = { $count } wijzigingen op { $root } kwamen sneller binnen dan ze geïndexeerd konden worden en zijn verloren. Opnieuw opbouwen herstelt ze.
health-advice-not-monitoring = Wijzigingen op { $root } worden niet gevolgd; resultaten worden alleen bijgewerkt na een nieuwe scan.
health-advice-high-lag = Wijzigingen op { $root } doen er tot { $count } ms over om in de resultaten te verschijnen.
health-advice-queue-saturated = De wijzigingswachtrij voor { $root } is bijna vol ({ $count } wachtend); wijzigingen kunnen verloren gaan.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = offline — { $name }
results-similarity-score = gelijkenis { $score }
results-offline-badge-title = De schijf met dit bestand is niet aangesloten. Het item komt uit Freally Sourcerers catalogus van dat apparaat.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Ongedaan maken
menu-edit-redo = Opnieuw
menu-edit-bulk-rename = Hernoemen…
rename-title = { $count } geselecteerde hernoemen
rename-find = Zoeken
rename-replace = Vervangen door
rename-use-regex = Reguliere expressie
rename-ignore-case = Hoofdletters negeren
rename-part = Toepassen op
rename-part-stem = Naam zonder extensie
rename-part-full = Hele bestandsnaam
rename-case = Hoofdlettergebruik
rename-case-none = Ongewijzigd
rename-case-lower = kleine letters
rename-case-upper = HOOFDLETTERS
rename-case-title = Beginletters Hoofdletter
rename-counter-start = Teller vanaf
rename-hint = Gebruik { "{" }n{ "}" } voor een teller en { "{" }n:03{ "}" } om aan te vullen. Met reguliere expressies voegt $1 een groep in.
rename-col-before = Voor
rename-col-after = Na
rename-col-status = Status
rename-status-ok = Wordt hernoemd
rename-status-unchanged = Ongewijzigd
rename-status-invalid = Ongeldige naam
rename-status-collision = Twee bestanden zouden dezelfde naam krijgen
rename-status-exists = Een bestand heeft deze naam al
rename-invalid-empty = Naam zou leeg zijn
rename-invalid-path-separator = Naam mag geen mapscheidingsteken bevatten
rename-invalid-dot-name = Naam mag niet . of .. zijn
rename-invalid-forbidden-character = Naam bevat een teken dat niet is toegestaan
rename-invalid-reserved-name = Naam is gereserveerd door het besturingssysteem
rename-invalid-bad-pattern = Het zoekpatroon is ongeldig
rename-summary = { $count } bestanden worden hernoemd.
rename-blocked = Los de gemarkeerde rijen op voordat u hernoemt. Tot dan wordt er niets gewijzigd.
rename-apply = Hernoemen
rename-toast-done = { $count } bestanden hernoemd
rename-nothing-selected = Selecteer eerst enkele resultaten.
ops-toast-undone = Ongedaan gemaakt — { $count } bestanden teruggezet
ops-toast-redone = Opnieuw — { $count } bestanden opnieuw hernoemd
about-portable-on = Draagbare modus staat aan
about-portable-hint = Je index, instellingen en bladwijzers blijven in deze map. Er wordt niets naar deze computer geschreven.
settings-results-natural-sort = Natuurlijke sortering (file2 vóór file10)
menu-search-ignore-punctuation = Leestekens negeren
menu-search-ignore-whitespace = Spaties negeren
regex-builder-title = Bouwer voor reguliere expressies
regex-builder-placeholder = Typ een patroon, bijv. ^rapport-\d+
regex-builder-match-count = { $matched } van { $total } getoonde namen komen overeen
regex-builder-no-results = Zoek eerst iets — de bouwer test je patroon op de namen op het scherm.
regex-builder-cheatsheet = Spiekbriefje
regex-builder-flavor-note = Rust-syntaxis. Geen terugverwijzingen en geen lookaround — de zoekmachine ondersteunt die niet.
regex-builder-use = Dit patroon gebruiken
regex-cheat-any = Eén willekeurig teken
regex-cheat-classes = Cijfer, woordteken, witruimte
regex-cheat-set = Eén uit de set, of geen uit de set
regex-cheat-repeat = Nul of meer, één of meer, optioneel
regex-cheat-count = Precies, minstens, of een bereik
regex-cheat-anchor = Begin en einde van de naam
regex-cheat-alt = Het een of het ander
regex-cheat-inline-flag = Hoofdletters negeren vanaf hier
regex-cheat-noncapturing = Groeperen zonder vast te leggen
regex-cheat-escape = Een speciaal teken escapen
quicklook-title = Groot voorbeeld
quicklook-position = { $at } van { $total }
quicklook-hint = Pijltjestoetsen lopen door de resultaten · Spatie of Esc sluit
quicklook-open-native = Openen in Snelle weergave van macOS
menu-view-sidebar = Zijbalk
sidebar-title = Zijbalk
sidebar-bookmarks = Bladwijzers
sidebar-filters = Filters
sidebar-volumes = Volumes
sidebar-recent = Recente zoekopdrachten
sidebar-no-bookmarks = Nog geen bladwijzers
sidebar-no-volumes = Geen volumes geïndexeerd
sidebar-no-recent = Nog niets
sidebar-clear-recent = Wissen
menu-tools-permission-health = Rechtenstatus…
permissions-title = Rechtenstatus
permissions-all-clear = Alles wat je Freally Sourcerer liet indexeren was leesbaar.
permissions-summary = { $denied } mappen konden niet worden gelezen omdat toegang werd geweigerd, en { $other } mislukten om andere redenen. Bestanden daarin staan niet in de index en verschijnen niet in de resultaten.
permissions-truncated = Nog { $dropped } zijn geteld maar niet vermeld.
permissions-how-to-fix = Hoe los je dit op
permissions-by-volume = Waar
permissions-group-counts = { $denied } geweigerd · { $other } overig
permissions-macos-granted = Freally Sourcerer heeft al volledige schijftoegang. De mappen hieronder worden door iets anders beschermd — controleer eigenaar en rechten.
permissions-macos-steps = macOS beschermt deze mappen totdat je volledige schijftoegang verleent. Open Privacy en beveiliging → Volledige schijftoegang, zet Freally Sourcerer aan, sluit Freally Sourcerer af en open het opnieuw en scan opnieuw.
permissions-macos-open-settings = Instellingen voor volledige schijftoegang openen
permissions-macos-undetermined = Freally Sourcerer kon niet vaststellen of volledige schijftoegang al is verleend, dus dit is misschien niet het probleem.
permissions-linux-steps = Je gebruiker kan deze paden niet lezen. Controleer eigenaar en modus van de map, of koppel het bestandssysteem met rechten die je account kan doorlopen. Voor systeembrede paden moet de daemon mogelijk met verhoogde rechten draaien.
permissions-windows-steps = Een Windows-toegangsregel weigert je account. Open Eigenschappen → Beveiliging van de map om te zien welke regel geldt, of draai de indexservice als een gebruiker die de map kan lezen.
permissions-generic-steps = Het besturingssysteem weigerde deze paden te lezen. Controleer de rechten.
status-paths-skipped = { $count } mappen overgeslagen
media-open-externally = Openen in de systeemspeler
media-play-pause = Afspelen of pauzeren
media-seek = Zoeken
media-loop = Herhalen
media-volume = Volume

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — de eigenschappenlens. Eigenschapsnamen komen uit de registersleutel en worden niet vertaald.
lens-property = Eigenschappen
settings-lp-blurb = Leest bestandsheaders — afbeeldingsafmetingen, EXIF, documentauteurs, binaire architectuur — zodra een zoekopdracht ernaar vraagt, en onthoudt het antwoord tot het bestand verandert.
settings-lp-enable = Eigenschappenlens inschakelen
settings-lp-budget = Extractietijd per bestand
section-lp-groups = Eigenschapsgroepen
section-lp-columns = Kolommen
settings-lp-auto-layouts = Kolommen automatisch wisselen bij één gekozen type
section-lp-sqlite = SQLite-databases
settings-lp-sqlite-blurb = Tabel- en kolomnamen worden altijd geïndexeerd. Rij-inhoud niet, tenzij u dit inschakelt — een database in de downloadmap is iemands toepassingsgegevens.
settings-lp-sqlite-rows = Eerste rijen van tekstkolommen indexeren
column-add = Kolom toevoegen
column-remove = Kolom { $name } verwijderen
stats-title = Resultaatstatistieken
stats-open-hint = Statistieken van deze resultaten tonen
stats-loading = Samenvatten…
stats-failed = Kon deze resultaten niet samenvatten: { $error }
stats-truncated = De eerste 200.000 treffers zijn geteld; elk getal hieronder is een ondergrens.
stats-files = Bestanden
stats-folders = Mappen
stats-total-bytes = Totale grootte
stats-dupe-groups = Groepen duplicaten
stats-dupe-freed = Vrij als er één van elk blijft
stats-extremes = Uitersten
stats-largest = Grootste
stats-oldest = Oudste
stats-newest = Nieuwste
stats-by-kind = Op soort
stats-by-extension = Op extensie
yes = Ja
no = Nee

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Breedte
property-height = Hoogte
property-dimensions = Afmetingen
property-aspect-ratio = Beeldverhouding
property-orientation = Oriëntatie
property-megapixels = Megapixels
property-bit-depth = Bitdiepte
property-color-space = Kleurruimte
property-has-alpha = Met transparantie
property-animated = Geanimeerd
property-frame-count = Aantal frames
property-progressive = Progressief
property-icc-profile = ICC-profiel
property-date-taken = Opnamedatum
property-camera-make = Cameramerk
property-camera-model = Cameramodel
property-iso = ISO
property-aperture = Diafragma
property-focal-length = Brandpuntsafstand
property-flash = Flitser
property-has-gps = Met gps
property-video-codec = Videocodec
property-container = Container
property-duration = Duur
property-resolution = Resolutie
property-framerate = Framesnelheid
property-video-bitrate = Videobitrate
property-audio-tracks = Audiosporen
property-subtitle-tracks = Ondertitelsporen
property-author = Auteur
property-title = Titel
property-subject = Onderwerp
property-keywords = Trefwoorden
property-page-count = Aantal pagina's
property-word-count = Aantal woorden
property-created-with = Gemaakt met
property-binary-type = Binair type
property-product-name = Productnaam
property-company = Bedrijf
property-file-version = Bestandsversie
property-product-version = Productversie
property-signature = Handtekening
property-publisher = Uitgever
property-package-name = Pakketnaam
property-package-version = Pakketversie
property-package-arch = Pakketarchitectuur
property-package-vendor = Pakketleverancier
property-package-format = Pakketformaat
property-bundle-id = Bundel-ID
property-link-target = Snelkoppelingsdoel
property-link-args = Snelkoppelingsargumenten
property-link-type = Snelkoppelingstype
property-broken-link = Verbroken snelkoppeling
property-entry-count = Aantal items
property-compression-ratio = Compressieverhouding
property-encrypted-archive = Versleuteld archief
property-multi-volume = Meerdelig
property-uncompressed-size = Ongecomprimeerde grootte
property-font-family = Lettertypefamilie
property-font-style = Letterstijl
property-font-weight = Lettergewicht
property-glyph-count = Aantal glyphs
property-font-scripts = Schriften
property-font-embedding = Insluiting
property-from = Van
property-mail-to = Aan
property-mail-date = Verzenddatum
property-attachment-count = Aantal bijlagen
property-message-count = Aantal berichten
property-table-count = Aantal tabellen
property-table-names = Tabelnamen
property-column-names = Kolomnamen
property-row-count = Aantal rijen
property-artist = Artiest
property-album-artist = Albumartiest
property-album = Album
property-genre = Genre
property-year = Jaar
property-track = Nummer
property-composer = Componist
property-loop = Loop
property-root-note = Grondtoon
property-tempo = Tempo
property-beats = Tellen

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Licentieovereenkomst voor eindgebruikers
eula-version = Versie { $version }
eula-intro = Lees de onderstaande overeenkomst. U moet deze accepteren voordat u Freally Sourcerer kunt gebruiken.
eula-scroll-hint = Scrol naar het einde om "Ik ga akkoord" in te schakelen.
eula-thanks = Bedankt voor het lezen.
eula-agree = Ik ga akkoord
eula-decline = Weigeren & afsluiten
eula-error = Kon acceptatie niet opslaan: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimaliseren
titlebar-maximize = Maximaliseren
titlebar-restore = Vorig formaat
titlebar-close = Sluiten

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Voorbeeld van { $name }
peek-play = Afspelen

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tags…
ctx-note = Notitie…
ctx-add-to-collection = Aan verzameling toevoegen
ctx-new-collection = Nieuwe verzameling…
ctx-remove-from-collection = Uit verzameling halen
tags-title-one = Tags voor { $name }
tags-title-many = Tags voor { $count } bestanden
tags-none = Nog geen tags.
tags-remove = { $tag } weghalen
tags-keep = { $tag } houden
tags-add-label = Tags toevoegen
tags-add-placeholder = werk, dringend
tags-hint = Scheid tags met komma's. Tags worden naast de index bewaard, nooit in het bestand.
note-title = Notitie bij { $name }
note-label = Notitie
note-hint = Een lege notitie haalt de notitie weg.
collection-new-title = Nieuwe verzameling
collection-rename-title = { $name } hernoemen
collection-name-label = Naam
collection-name-quote = Een naam mag geen dubbel aanhalingsteken bevatten.
collection-delete-confirm = De verzameling { $name } verwijderen? De bestanden blijven waar ze zijn.
sidebar-collections = Verzamelingen
sidebar-no-collections = Nog geen: klik met rechts op een resultaat en kies Aan verzameling toevoegen.
sidebar-collection-rename = { $name } hernoemen
sidebar-collection-delete = { $name } verwijderen
annotation-failed = Niet bewaard: { $error }
toast-tags-saved-one = Tags bewaard
toast-tags-saved-many = Tags bewaard op { $count } bestanden
toast-note-saved = Notitie bewaard
toast-note-removed = Notitie weggehaald
toast-added-to-collection = { $count } toegevoegd aan { $name }
toast-removed-from-collection = { $count } uit { $name } gehaald
toast-collection-renamed = Hernoemd naar { $name }
toast-collection-deleted = { $name } verwijderd

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Macro's ordenen…
macros-title = Macro's
macros-hint = Een macro staat voor een zoekopdracht: geef hem hier een naam en typ die naam met een dubbele punt in een zoekopdracht, zoals work:. Schrijf $1$ in de zoekopdracht om één waarde mee te geven, zoals by:lovelace.
macros-empty = Nog geen macro's.
macros-name = Naam
macros-add = Toevoegen
macros-save = Opslaan
macros-edit = Bewerken
macros-refused = Niet bewaard: { $reason }
macros-query = Zoeken

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Momentopname opslaan…
menu-search-snapshots = Momentopnamen…
snapshots-title = Momentopnamen
snapshots-save-label = De zoekopdracht op het scherm opslaan als
snapshots-save = Momentopname opslaan
snapshots-empty = Nog geen momentopnamen.
snapshots-meta = Bestanden: { $count } · gemaakt { $date }
snapshots-compare = Vergelijken met nu
snapshots-since = Sinds ‘{ $name }’
snapshots-added = Toegevoegd: { $count }
snapshots-gone = Verdwenen: { $count }
snapshots-changed = Gewijzigd: { $count }
snapshots-unchanged = Sindsdien is er niets veranderd.
snapshots-refused = Niet uitgevoerd: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Deze zoekopdracht volgen…
monitors-title = Volgers
monitors-add-label = De zoekopdracht op het scherm volgen als
monitors-add = Volgen
monitors-empty = Nog geen volgers.
monitors-new-count = Nieuw: { $count }
monitors-paused = Gepauzeerd zolang de privacymodus aan staat
monitors-open = Openen
monitors-opened = Nieuw sinds de vorige keer: { $count }
monitors-none-new = Niets nieuws sinds de vorige keer.
monitors-refused = Niet uitgevoerd: { $reason }
monitors-toast = { $name }: { $count } nieuw
sidebar-monitors = Volgers
sidebar-no-monitors = Geen volgers

## Build 9 (TASK-053): file hashes
checksum-ask = Om deze controlesom te vinden worden { $files } bestanden gelezen ({ $size }). Nu lezen?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Zoeken
tui-hint = ↑↓ verplaatsen · Tab volgende lens · Enter pad afdrukken · Esc stoppen
tui-type-to-search = Typ om te zoeken
tui-searching = Zoeken…
tui-no-matches = Geen resultaten
tui-error = De indexeerder antwoordde niet: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Catalogi
catalogues-hint = Elke schijf die Sourcerer heeft geïndexeerd, aangesloten of niet. De bestanden van een losgekoppelde schijf blijven vindbaar; hernoem een catalogus om schijven uit elkaar te houden, of vergeet er een die je niet meer aansluit.
catalogues-empty = Er is nog geen schijf geïndexeerd.
catalogues-online = Aangesloten
catalogues-offline = Niet aangesloten
catalogues-name = Naam
catalogues-rename = Hernoemen
catalogues-mount = Gekoppeld op
catalogues-last-seen = Laatst gezien
catalogues-holds = Bevat
catalogues-totals = Bestanden: { $files } · { $size }
catalogues-forget = Vergeten…
catalogues-forget-plugged-in = Een aangesloten schijf kan niet worden vergeten.
catalogues-forget-confirm = “{ $name }” vergeten? De bestanden verlaten de index van Sourcerer (bestanden: { $files }, { $size }); de bestanden op de schijf blijven onaangeroerd. Opnieuw aangesloten wordt hij opnieuw geïndexeerd.
catalogues-forgotten = “{ $name }” vergeten (bestanden: { $files }).
catalogues-failed = De catalogi konden niet worden gewijzigd: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Toegankelijkheid
a11y-hint = Kleuren met een betekenis worden voor de gekozen modus opnieuw gekleurd; elke betekenis heeft ook een woord of een teken.
a11y-color-vision = Kleurenzien
a11y-color-vision-none = Standaard
a11y-color-vision-red-green = Rood-groen
a11y-color-vision-blue-yellow = Blauw-geel
a11y-color-vision-mono = Monochroom
a11y-contrast = Contrast
a11y-contrast-system = Volgens het systeem
a11y-contrast-normal = Normaal
a11y-contrast-high = Hoog
a11y-motion = Beweging
a11y-motion-system = Volgens het systeem
a11y-motion-on = Beperkt
a11y-motion-off = Volledig
a11y-text-size = Tekstgrootte

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Laat je andere pc's in hetzelfde thuisnetwerk de index van deze pc doorzoeken. Ze zien de namen van bestanden en mappen, waar ze staan, hun grootte en datum, nooit wat er in een bestand staat. Alleen een pc op een privé-netwerkadres die het token heeft, komt erin. Niets luistert totdat je het aanzet, en niets wordt op het netwerk aangekondigd.
lan-enable = Andere pc's deze laten doorzoeken
lan-listening = Luistert op { $address }.
lan-not-listening = Luistert niet: { $error }
lan-off = Uit: niets luistert.
lan-started = Andere pc's kunnen deze nu doorzoeken.
lan-fingerprint = Het certificaat van deze pc (de andere pc toont hetzelfde bij de eerste verbinding):
lan-token-section = Token
lan-token-once = Het token, alleen deze keer getoond. Kopieer het naar de andere pc:
lan-token-copy = Token kopiëren
lan-token-copied = Token gekopieerd.
lan-token-kept = Er is een token ingesteld. Het wordt alleen getoond als het wordt gemaakt: maak een nieuw als je het weer nodig hebt (het oude werkt dan niet meer).
lan-token-none = Er wordt een token gemaakt als je dit voor het eerst aanzet.
lan-token-made = Nieuw token gemaakt; het oude werkt niet meer.
lan-failed = Mislukt: { $error }
lan-remotes-intro = De pc's waarmee deze verbonden is geweest, en het certificaat dat elk de eerste keer toonde. Vergeet er een om opnieuw te verbinden nadat die een nieuw certificaat heeft gemaakt.
lan-remotes-none = Nog geen. Extra › Verbinden met een andere Sourcerer… verbindt met een.
lan-remotes-forget = Vergeten
lan-remotes-forget-named = { $name } vergeten
lan-remotes-searched = nu doorzocht
connect-title = Verbinden met een andere Sourcerer
connect-address = Adres:
connect-token = Token:
connect-hint = Het adres van de andere pc in je thuisnetwerk, zoals 192.168.1.20 (voeg :poort toe als het niet 7437 is), en het token uit zijn Opties › Zoeken vanaf een andere pc. Laat het token leeg voor een pc waarmee je al eens verbonden was.
connect-go = Verbinden
connect-trust-question = Dit certificaat antwoordde. Vergelijk het met dat in Opties › Zoeken vanaf een andere pc op die pc, en verbind alleen als ze gelijk zijn:
connect-trust = Ze komen overeen: verbinden
connect-connected = Doorzoekt nu { $name }.
connect-error-address = Dat is geen adres.
connect-error-unreachable = Niet bereikbaar: { $error }
connect-error-changed = Het certificaat is veranderd sinds de vorige verbinding. Heeft die pc een nieuw gemaakt, vergeet hem dan in Opties › Andere pc's en verbind opnieuw.
connect-error-token = Het token is geweigerd.
connect-error-tries = Te veel verkeerde tokens: probeer het over een minuut opnieuw.
connect-error-not-connected = Niet verbonden met een andere pc.
connect-error-refused = Geweigerd: { $error }
results-remote-badge = op { $name }
results-remote-badge-title = Gevonden op een andere pc: het opent daar, niet hier
remote-open-there = { $name } staat op { $pc }: open het op die pc.
