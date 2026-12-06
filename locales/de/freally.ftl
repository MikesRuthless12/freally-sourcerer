# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Eine Suche. Jede Quelle. Jedes Betriebssystem.
window-title = Freally Sourcerer
search-placeholder = Suchen…
about-version = Version { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Bereit
status-indexed = Indiziert ({ $count } Dateien)
status-indexing = Indizierung… { $done }/{ $total }
status-paused = Pausiert
status-error = Fehler
status-result-count-one = { $count } Treffer
status-result-count-many = { $count } Treffer
status-selection = · { $count } ausgewählt
status-selection-size = Ausgewählt: { $size }
status-query-timing = Abfrage: { $ms } ms
status-endpoint-local = Lokale DB
status-endpoint-remote = Durchsucht { $name }

menu-file = Datei
menu-edit = Bearbeiten
menu-view = Ansicht
menu-search = Suchen
menu-bookmarks = Lesezeichen
menu-tools = Extras
menu-help = Hilfe

theme-system = System
theme-light = Hell
theme-dark = Dunkel

lens-filename = Dateiname
lens-content = Inhalt
lens-audio = Audio
lens-similarity = Ähnlichkeit
lens-similarity-section = Vielleicht meinten Sie

parse-error-empty = Geben Sie eine Suchanfrage ein, um zu beginnen.
parse-error-unknown = Unbekannte Syntax in der Nähe.

action-open = Öffnen
action-reveal = Im Ordner anzeigen
action-copy-path = Pfad kopieren
action-copy-name = Namen kopieren
action-delete = Löschen

quick-filter-audio = Audio
quick-filter-video = Video
quick-filter-image = Bild
quick-filter-document = Dokument
quick-filter-executable = Programm
quick-filter-archive = Archiv

wizard-title = Willkommen bei Freally Sourcerer
wizard-step-roots = Wählen Sie aus, was indiziert werden soll
wizard-step-hotkey = Globales Tastenkürzel festlegen
wizard-step-locale = Sprache auswählen
wizard-step-theme = Design auswählen
wizard-finish = Fertigstellen

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Optionen
settings-search-placeholder = Optionen durchsuchen…
settings-restore-defaults = Standardwerte wiederherstellen
settings-ok = OK
settings-cancel = Abbrechen
settings-apply = Übernehmen

# Tree nav groups (PRD §8.1.1).
settings-group-general = Allgemein
settings-group-indexes = Indizes
settings-group-lenses = Lupen
settings-group-network = Netzwerk

# Tree nav leaves.
settings-node-ui = Oberfläche
settings-node-home = Start
settings-node-search = Suche
settings-node-results = Ergebnisse
settings-node-view = Ansicht
settings-node-context-menu = Kontextmenü
settings-node-fonts-colors = Schriften & Farben
settings-node-keyboard = Tastatur
settings-node-history = Verlauf
settings-node-indexes-top = (oberste Ebene)
settings-node-volumes = Datenträger
settings-node-folders = Ordner
settings-node-file-lists = Dateilisten
settings-node-exclude = Ausschließen
settings-node-https-server = Von einem anderen PC durchsuchen
settings-node-etp-api = Andere PCs
settings-node-privacy = Datenschutz & Updates
settings-node-logs = Protokolle & Debug
settings-node-backup = Sichern, Exportieren, Zurücksetzen
settings-node-locale = Sprache
settings-node-about = Über

# §8.2 General → UI.
settings-ui-theme = Design
settings-ui-run-bg = Im Hintergrund ausführen
settings-ui-run-bg-hint = Beim Schließen des Fensters läuft Sourcerer im Infobereich weiter (dazu braucht es das Symbol dort); Datei › Beenden beendet es.
settings-ui-show-tray = Symbol in Infobereich/Menüleiste anzeigen
settings-ui-single-click-tray = Einfacher Klick im Infobereich/Menüleiste
settings-ui-new-window-from-tray = Neues Fenster über Infobereichssymbol öffnen
tray-show = Freally Sourcerer anzeigen
settings-ui-new-window-on-launch = Neues Fenster beim Start von Freally Sourcerer öffnen
settings-ui-search-as-you-type = Suchen während der Eingabe
settings-ui-select-on-mouse-click = Suche bei Mausklick auswählen
settings-ui-focus-on-activate = Suchfeld beim Aktivieren fokussieren
settings-ui-full-row-select = Gesamte Zeile auswählen
settings-ui-single-click-open = Mit einfachem Klick öffnen
settings-ui-underline-titles = Symboltitel unterstreichen
settings-ui-row-density = Ergebnisdichte
settings-ui-row-density-compact = Kompakt (32 px)
settings-ui-row-density-comfortable = Komfortabel (44 px)
settings-ui-show-timing-badges = Zeit-Badges pro Lupe anzeigen
settings-ui-anim-crossfade = Animierte Überblendung beim Designwechsel

# §8.3 General → Home.
settings-home-match-case = Groß-/Kleinschreibung beachten
settings-home-match-whole-word = Ganzes Wort suchen
settings-home-match-path = Pfad einbeziehen
settings-home-match-diacritics = Diakritische Zeichen beachten
settings-home-match-regex = Regulären Ausdruck verwenden
settings-home-search = Suche (eigene Standardabfrage)
settings-home-filter = Filter
settings-home-sort = Sortierung
settings-home-view = Ansicht
settings-home-index = Index
settings-home-default-lens-visibility = Standard-Lupensichtbarkeit
settings-home-default-lens-result-limits = Standard-Ergebnisgrenzen pro Lupe

# §8.4 General → Search.
settings-search-fast-ascii = Schnelle ASCII-Suche
settings-search-mp-sep = Pfad einbeziehen, wenn ein Suchbegriff ein Pfadtrennzeichen enthält
settings-search-mw-fn = Ganzen Dateinamen bei Platzhaltern suchen
settings-search-lit-ops = Literale Operatoren zulassen
settings-search-paren = Gruppierung mit runden Klammern zulassen
settings-search-env = Umgebungsvariablen erweitern
settings-search-fwd-slash = Schrägstriche durch Backslashes ersetzen
settings-search-precedence = Operatorrangfolge
settings-search-strict-everything = Strikter Everything-Syntaxmodus
settings-search-auto-regex = Regulären Ausdruck automatisch erkennen
settings-search-mod-comp = Modifikator-Vervollständigungen
settings-search-parse-tree = Parse-Baum beim Überfahren anzeigen

# §8.5 General → Results.
settings-results-hide-empty = Ergebnisse bei leerer Suche ausblenden
settings-results-clear-on-search = Auswahl bei neuer Suche aufheben
settings-results-close-on-execute = Fenster beim Ausführen schließen
settings-results-dbl-path = Pfad mit Doppelklick in der Pfadspalte öffnen
settings-results-auto-scroll = Ansicht automatisch scrollen
settings-results-dquote-copy = Mit Anführungszeichen als Pfad kopieren
settings-results-no-ext-rename = Erweiterung beim Umbenennen nicht auswählen
settings-results-sort-date-desc = Datum zuerst absteigend sortieren
settings-results-sort-size-desc = Größe zuerst absteigend sortieren
settings-results-list-focus = Fokus der Ergebnisliste
settings-results-icon-prio = Priorität beim Laden von Symbolen
settings-results-thumb-prio = Priorität beim Laden von Miniaturansichten
settings-results-ext-prio = Priorität beim Laden erweiterter Informationen
settings-results-group-by-lens = Ergebnisse nach Lupe gruppieren
settings-results-snippet-inline = Snippet-Vorschau inline anzeigen

# §8.6 General → View.
settings-view-double-buffer = Doppelpufferung
settings-view-alt-rows = Abwechselnde Zeilenfarbe
settings-view-row-mouseover = Zeilenhervorhebung beim Überfahren anzeigen
settings-view-highlight-terms = Hervorgehobene Suchbegriffe anzeigen
settings-view-status-show-selected = Ausgewähltes Element in der Statusleiste anzeigen
settings-view-rc-with-sel = Ergebnisanzahl zusammen mit der Auswahlanzahl anzeigen
settings-view-status-show-size = Größe in der Statusleiste anzeigen
settings-view-tooltips = Tooltips anzeigen
settings-view-update-on-scroll = Anzeige sofort nach dem Scrollen aktualisieren
settings-view-size-format = Größenformat
settings-view-selection-rect = Auswahlrechteck
settings-view-audio-badges = LUFS-/Codec-/Längen-Badges in Audiozeilen anzeigen
settings-view-similarity-score = Ähnlichkeitswert in Ähnlichkeitszeilen anzeigen
settings-view-preview-pane = Vorschaubereich
settings-view-hover-preview = Vorschau beim Darüberfahren zeigen
settings-view-hover-delay = Hover-Vorschau öffnet nach
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = Hover-Vorschau spielt Ton ab

# §8.7 General → Context Menu.
settings-context-menu-visibility = Sichtbarkeit
settings-context-menu-show = Anzeigen
settings-context-menu-shift = Nur bei gedrückter Umschalttaste anzeigen
settings-context-menu-hide = Ausblenden
settings-context-menu-command = Befehlsmakro
settings-context-menu-open-folders = Öffnen (Ordner)
settings-context-menu-open-files = Öffnen (Dateien)
settings-context-menu-open-path = Pfad öffnen
settings-context-menu-explore = Durchsuchen
settings-context-menu-explore-path = Pfad durchsuchen
settings-context-menu-copy-name = Namen in Zwischenablage kopieren
settings-context-menu-copy-path = Pfad in Zwischenablage kopieren
settings-context-menu-copy-full-name = Vollständigen Namen in Zwischenablage kopieren
settings-context-menu-reveal = In Freally Sourcerer anzeigen
settings-context-menu-send-to = An Freally Sourcerer senden (Pfad)

# §8.8 General → Fonts & Colors.
settings-fc-font = Schriftart
settings-fc-size = Größe
settings-fc-state-normal = Normal
settings-fc-state-highlighted = Hervorgehoben
settings-fc-state-current-sort = Aktuelle Sortierung
settings-fc-state-current-sort-h = Aktuelle Sortierung (hervorgehoben)
settings-fc-state-selected = Ausgewählt
settings-fc-state-selected-h = Ausgewählt (hervorgehoben)
settings-fc-state-inactive-selected = Inaktiv ausgewählt
settings-fc-state-inactive-selected-h = Inaktiv ausgewählt (hervorgehoben)
settings-fc-foreground = Vordergrund
settings-fc-background = Hintergrund
settings-fc-bold = Fett
settings-fc-italic = Kursiv
settings-fc-default = Standard
settings-fc-per-lens-accent = Akzent pro Lupe
settings-fc-theme-inherit = Eigene Farben beim Designwechsel automatisch umkehren

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Globales Tastenkürzel
settings-keyboard-hotkey-unavailable = { $chord } ist nicht verfügbar: Ein anderes Programm oder das System verwendet es bereits.
settings-keyboard-new-window = Tastenkürzel für neues Fenster
settings-keyboard-show-window = Tastenkürzel zum Anzeigen des Fensters
settings-keyboard-toggle-window = Tastenkürzel zum Umschalten des Fensters
settings-keyboard-show-commands = Befehle anzeigen, die enthalten
settings-keyboard-add-chord = + Tastenfolge hinzufügen
settings-keyboard-remove-chord = Entfernen

# §8.10 History.
settings-history-search-enable = Suchverlauf aktivieren
settings-history-search-keep = Suchverlauf { $days } Tage lang aufbewahren
settings-history-run-enable = Ausführungsverlauf aktivieren
settings-history-run-keep = Ausführungsverlauf { $days } Tage lang aufbewahren
settings-history-clear-now = Jetzt löschen
settings-history-privacy-mode = Datenschutzmodus
settings-history-per-lens = Verlauf pro Lupe

# §8.11 Indexes (top-level).
settings-ix-database-location = Speicherort der Datenbank
settings-ix-multiuser = Dateiname der Mehrbenutzer-Datenbank
settings-ix-compress = Datenbank komprimieren
settings-ix-recent-changes = Letzte Änderungen indizieren
settings-ix-file-size = Dateigröße indizieren
settings-ix-fast-size-sort = Schnelle Größensortierung
settings-ix-folder-size = Ordnergröße indizieren
settings-ix-fast-folder-size-sort = Schnelle Ordnergrößensortierung
settings-ix-date-created = Erstellungsdatum indizieren
settings-ix-fast-date-created = Schnelle Sortierung nach Erstellungsdatum
settings-ix-date-modified = Änderungsdatum indizieren
settings-ix-fast-date-modified = Schnelle Sortierung nach Änderungsdatum
settings-ix-date-accessed = Zugriffsdatum indizieren
settings-ix-fast-date-accessed = Schnelle Sortierung nach Zugriffsdatum
settings-ix-attributes = Attribute indizieren
settings-ix-fast-attributes = Schnelle Attributsortierung
settings-ix-fast-path-sort = Schnelle Pfadsortierung
settings-ix-fast-extension-sort = Schnelle Erweiterungssortierung
settings-ix-force-rebuild = Neuaufbau erzwingen
settings-ix-compact = Index komprimieren
settings-ix-verify = Index überprüfen
settings-ix-integrity-policy = Richtlinie zur Indexintegrität
settings-ix-memory-budget = Speicherbudget für Indizierung
settings-ix-throttle = Drosselung der Hintergrundindizierung

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Neue feste Datenträger automatisch einbeziehen
settings-vol-auto-removable = Neue Wechseldatenträger automatisch einbeziehen
settings-vol-detected = Erkannte Datenträger
settings-vol-include = In Index einbeziehen
settings-vol-include-only = Nur einbeziehen (Glob/Regex)
settings-vol-enable-usn = USN-Journal aktivieren
settings-vol-enable-fsevents = FSEvents-Stream aktivieren
settings-vol-enable-inotify = inotify aktivieren (oder fanotify bei erhöhten Rechten)
settings-vol-buffer = Journal-Puffergröße (KB)
settings-vol-allocation-delta = Zuordnungsdelta (KB)
settings-vol-load-recent = Letzte Änderungen beim Start aus dem Journal laden
settings-vol-monitor = Änderungen überwachen
settings-vol-recreate-journal = Journal neu erstellen
settings-vol-reset-stream = FSEvents-Stream zurücksetzen
settings-vol-upgrade-fanotify = Auf fanotify aktualisieren (polkit)
settings-vol-remove = Entfernen

# §8.13 Indexes → Folders.
settings-folders-watched = Überwachte Ordner
settings-folders-add = Hinzufügen…
settings-folders-rescan-now = Jetzt neu scannen
settings-folders-rescan-all = Alle jetzt neu scannen
settings-folders-monitor = Versuchen, Änderungen zu überwachen
settings-folders-buffer = Puffergröße
settings-folders-rescan-on-full = Bei vollem Puffer neu scannen

# §8.14 Indexes → File Lists.
settings-flists-add = Hinzufügen…
settings-flists-monitor = Änderungen überwachen
settings-flists-editor = Dateilisten-Editor…
settings-flists-format = Dateilistenformat
settings-flists-format-text = Text (ein Pfad pro Zeile)
settings-flists-format-json = JSON (mit Metadaten)
settings-flists-format-srcb = Freally-Bundle (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Versteckte Dateien und Ordner ausschließen
settings-exclude-system = Systemdateien und -ordner ausschließen
settings-exclude-list-en = Ausschlussliste aktivieren
settings-exclude-folders = Ordner ausschließen
settings-exclude-include-only-files = Nur Dateien einbeziehen (Glob)
settings-exclude-files = Dateien ausschließen (Glob)
settings-exclude-os-recommended = Vom Betriebssystem empfohlene Ausschlüsse anwenden
settings-exclude-by-class = Nach Erweiterungsklasse ausschließen

# §8.16 Lenses → Filename.
settings-lf-trigram = Aggressivität des Trigramm-Vorfilters
settings-lf-suffix-mem = Speicherbudget für Suffix-Array
settings-lf-wildcard-limit = Grenze für Platzhaltererweiterung
settings-lf-regex-timeout = Regex-Zeitlimit

# §8.17 Lenses → Content.
settings-lc-enable = Inhaltslupe aktivieren
settings-lc-time-budget = Zeitbudget pro Dokument
settings-lc-mem-ceiling = Speicherobergrenze pro Dokument
settings-lc-snippet-len = Snippet-Länge
settings-lc-stop-words = Sprache der Stoppwörter
settings-lc-re-extract = Bei Einstellungsänderung neu extrahieren
settings-lc-verify-blobs = Prüfsummen extrahierter Text-Blobs beim Lesen überprüfen

# §8.18 Lenses → Audio.
settings-la-enable = Audiolupe aktivieren
settings-la-lufs-ref = LUFS-Referenzstandard
settings-la-peak-compute = Spitzenwert berechnen über
settings-la-silence-thresh = Stilleschwelle
settings-la-re-extract-modify = Bei Änderungsereignis neu extrahieren

# §8.19 Lenses → Similarity.
settings-ls-enable = Ähnlichkeitslupe aktivieren
settings-ls-sig-size = MinHash-Signaturgröße (k)
settings-ls-bands = LSH-Bänder
settings-ls-recall = Recall-Schwelle
settings-ls-result-cap = Ergebnisobergrenze

# §8.20 Lenses → Custom.
settings-custom-registry = Registry
settings-custom-trust = Vertrauen
settings-custom-refresh-hashes = Hashes aktualisieren

# §8.21-§8.22 Network.
settings-net-bind = Auf Adresse lauschen
settings-net-port = An Port lauschen
settings-net-token-regen = Neues Token erstellen

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Automatische Updates
settings-privacy-prerelease = Vorabversions-Kanal
settings-privacy-network-policy = Richtlinie für Netzwerkverbindungen

# §8.24 Logs & Debug.
settings-logs-level = Protokollstufe
settings-logs-location = Speicherort der Protokolldatei
settings-logs-retention = Aufbewahrung der Protokolle
settings-logs-debug-overlay = Debug-Overlay anzeigen
settings-logs-open-folder = Protokollordner öffnen
settings-logs-export-bundle = Diagnose-Bundle exportieren

# §8.25 Backup, Export, Reset.
settings-backup-export = Einstellungen exportieren
settings-backup-import = Einstellungen importieren
settings-backup-export-bookmarks = Lesezeichen-Bundle exportieren
settings-backup-import-bookmarks = Lesezeichen-Bundle importieren
settings-backup-reset-all = Alle Einstellungen auf Standardwerte zurücksetzen

# §8.26 Locale.
settings-locale-current = Aktuelle Sprache
settings-locale-rtl-preview = RTL-Vorschau
settings-locale-date-format = Datumsformat
settings-locale-number-format = Zahlenformat

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Lizenz
settings-about-credits = Mitwirkende
settings-about-notices = Open-Source-Hinweise

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Assistent für den ersten Start
wizard-step-of-total = Schritt { $step } von { $total }
wizard-roots-hint = Fügen Sie die Ordner oder Datenträger hinzu, die Freally Sourcerer überwachen soll. Sie können dies später in den Index-Einstellungen ändern.
wizard-browse = Durchsuchen…
wizard-roots-placeholder = …oder einen Pfad einfügen
wizard-roots-add = Hinzufügen
wizard-roots-remove = Entfernen
wizard-roots-empty = Noch keine Quellen konfiguriert.
wizard-locale-hint = Freally Sourcerer ist in 18 Sprachen verfügbar. Sie können später wechseln.
wizard-theme-hint = System folgt der Darstellungseinstellung Ihres Betriebssystems.
wizard-back = Zurück
wizard-next = Weiter

# Status bar polish.
statusbar-hotkey-hint = Tastenkürzel: { $hotkey }
statusbar-cycle-theme = Design wechseln
statusbar-indexed-suffix = indiziert

# Results / lenses.
lens-expand = Lupe aufklappen
lens-collapse = Lupe einklappen
lens-no-matches = Keine Treffer in dieser Lupe.

# Preview pane.
preview-header = Vorschau
preview-loading = Wird geladen…
preview-select-file = Wählen Sie eine Datei zur Vorschau aus.
preview-unavailable = Keine Vorschau verfügbar

# Bookmarks.
bookmarks-label = ★ Lesezeichen
bookmarks-empty-hint = Noch keine Lesezeichen. Drücken Sie Ctrl+D, um die aktuelle Abfrage zu speichern.
bookmarks-organize-title = Lesezeichen verwalten
bookmarks-organize-empty = Noch keine Lesezeichen.
bookmarks-rename = Umbenennen
bookmarks-close = Schließen

# Settings tree extras.
settings-group-history = Verlauf
settings-group-privacy = Datenschutz & Updates
settings-group-logs = Protokolle & Debug
settings-group-backup = Sichern, Exportieren, Zurücksetzen
settings-tree-custom-lens = Benutzerdefiniert
settings-unsaved-changes = ungespeicherte Änderungen

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Schließen
about-notices = Hinweise zu Drittanbietern

# Connect endpoint dialog.

# UI panel.
ui-hint = Design, Integration in Infobereich/Menüleiste, Suchen während der Eingabe, Zeilendichte. Direkte Übereinstimmung mit voidtools Everything sowie Freally-Sourcerer-Ergänzungen, gekennzeichnet mit (+).
ui-section-theme = Design
ui-theme-system-default = System (Standard)
ui-section-tray = Infobereich/Menüleiste
ui-section-search-behavior = Suchverhalten
ui-section-result-rows = Ergebniszeilen
ui-single-click-system-default = Systemeinstellungen (Standard)
ui-single-click-always = Immer einfacher Klick
ui-single-click-always-double = Immer Doppelklick
ui-underline-always = Immer
ui-underline-on-hover = Beim Überfahren
ui-underline-never = Nie

# Home panel.
home-hint = Standardwerte werden beim App-Start geladen — jedes Dropdown kann auf „Letzten Wert verwenden“ bleiben oder einen festen Wert beibehalten. Lupensichtbarkeit/Ergebnisgrenzen sind Freally-Sourcerer-Ergänzungen (+).
home-section-match = Übereinstimmungs-Standardwerte
home-section-search-sort = Such- & Sortier-Standardwerte
home-search-placeholder = Standardmäßig leer
home-section-index = Indexquelle
home-file-list-path = Pfad der Dateiliste
home-https-endpoint = URL des HTTPS-API-Endpunkts
home-endpoint-token = Token (Fingerabdruck angezeigt)

# Backup panel.
backup-section-settings = Einstellungen (+)
backup-section-bookmarks = Lesezeichen + benutzerdefinierte Extraktoren (+)
backup-section-reset = Zurücksetzen
backup-toast-exported = Einstellungen nach { $path } exportiert
backup-toast-export-failed = Export fehlgeschlagen: { $error }
backup-toast-imported = Einstellungen importiert
backup-toast-import-failed = Import fehlgeschlagen: { $error }
backup-toast-bookmarks-exported = Lesezeichen exportiert
backup-toast-bookmarks-export-failed = Lesezeichen-Export fehlgeschlagen: { $error }
backup-toast-bookmarks-imported = Lesezeichen importiert
backup-toast-bookmarks-import-failed = Lesezeichen-Import fehlgeschlagen: { $error }
backup-confirm-reset = Alle Einstellungen auf Standardwerte zurücksetzen? Dies kann nicht rückgängig gemacht werden (der Dialog bleibt geöffnet).
backup-confirm-import-commands = Diese Einstellungsdatei fügt benutzerdefinierte Befehle hinzu, die Programme auf Ihrem Computer ausführen können: { $programs }. Importieren?
backup-toast-reset = Alle Einstellungen zurückgesetzt

# Keyboard panel.
keyboard-section-global = Globale Tastenkürzel
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Befehle
keyboard-placeholder-command = Befehls-ID (z. B. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Suchverlauf
history-section-run = Ausführungsverlauf
history-section-privacy = Datenschutz (+)
history-record-filename = Verlauf der Dateinamenlupe aufzeichnen
history-record-content = Verlauf der Inhaltslupe aufzeichnen
history-record-audio = Verlauf der Audiolupe aufzeichnen
history-record-similarity = Verlauf der Ähnlichkeitslupe aufzeichnen

# Locale panel.
locale-section-language = Sprache (+)
locale-section-time-date = Uhrzeit/Datum (+)
locale-date-os = Betriebssystem-Standard
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Benutzerdefiniert
locale-date-custom-format = Benutzerdefiniertes Format
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Zahlen (+)
locale-number-os = Betriebssystem-Standard
locale-number-custom = Benutzerdefiniert
locale-thousands-sep = Tausendertrennzeichen
locale-decimal-sep = Dezimaltrennzeichen

# Folders panel.
folders-hint = Zusätzliche überwachte Ordner über die Standard-Datenträger hinaus.
folders-list-title = Überwachte Ordner
folders-empty = Noch keine Ordner hinzugefügt.
folders-remove = Entfernen
folders-section-title-dynamic = Einstellungen für { $path }
folders-section-schedule = Zeitplan für Neuscan
folders-schedule-daily = Täglich um HH:MM
folders-schedule-hours = Alle N Stunden
folders-schedule-minutes = Alle N Minuten
folders-minutes = Minuten
folders-network-note = Ein Ordner auf einem anderen Rechner: Er hat kein Änderungsjournal, das dieser PC lesen kann, daher wird er nach Zeitplan neu durchsucht (alle 30 Minuten, wenn Sie es nicht ändern), nie überwacht.
folders-schedule-never = Nie
folders-hour = Stunde
folders-minute = Minute
folders-hours = Stunden
folders-id-label = Ordner-ID (schreibgeschützt)
folders-select-prompt = Wählen Sie einen Ordner aus, um ihn zu konfigurieren.
folders-section-extras = Freally-Sourcerer-Extras (+)
folders-extras-note = Der Neuscan bei der Rückkehr aus dem Ruhezustand ist in diesem Build standardmäßig aktiviert; der Schalter wird im Feinschliff von Phase 13 zu den Steuerelementen auf Ordnerebene hinzugefügt.

# Volumes panel.
volumes-hint = Plattformübergreifendes Gegenstück zu den NTFS-/ReFS-Bereichen von voidtools Everything. Erkennt automatisch NTFS/ReFS/exFAT/FAT32 (Win), APFS/HFS+ (macOS), ext4/Btrfs/ZFS/XFS/F2FS (Linux).
volumes-section-auto-include = Automatisch einbeziehen
volumes-list-title = Erkannte Datenträger
volumes-detecting = Wird erkannt…
volumes-empty = Keine Datenträger erkannt.
volumes-select-prompt = Wählen Sie einen Datenträger aus, um ihn zu konfigurieren.

# About panel polish.
about-section-version = Version (+)
about-section-license = Lizenz (+)
about-license-text = Freie Software unter der GNU AGPL, Version 3. Eine kommerzielle Lizenz ist auf Anfrage erhältlich.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Mitwirkende (+)
about-credits-inspired = Inspiriert von Everything von voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Projekt-Repository

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Enthält Befehle für die Arbeit mit Freally Sourcerer.
menu-file-new-window = Neues Suchfenster
menu-file-open-list = Dateiliste öffnen…
menu-file-close-list = Dateiliste schließen
menu-file-close = Schließen
menu-file-export-results = Ergebnisse exportieren…
menu-file-exit = Beenden

# Edit menu.
menu-edit-hint = Enthält Befehle zum Bearbeiten von Suchergebnissen.
menu-edit-cut = Ausschneiden
menu-edit-copy = Kopieren
menu-edit-paste = Einfügen
menu-edit-copy-to-folder = In Ordner kopieren…
menu-edit-move-to-folder = In Ordner verschieben…
menu-edit-select-all = Alles auswählen
menu-edit-invert-selection = Auswahl umkehren
menu-edit-delete = Löschen…
menu-edit-select-dupes = Duplikate auswählen
menu-edit-keep-oldest = Das Älteste behalten
menu-edit-keep-newest = Das Neueste behalten
menu-edit-keep-shortest = Den kürzesten Pfad behalten
delete-confirm-bin-one = Diese Datei in den Papierkorb verschieben?
delete-confirm-bin-many = Diese { $count } Dateien in den Papierkorb verschieben?
delete-confirm-trash-one = Diese Datei in den Papierkorb verschieben?
delete-confirm-trash-many = Diese { $count } Dateien in den Papierkorb verschieben?
menu-edit-advanced = Erweitert
menu-edit-copy-full-name = Vollständigen Namen kopieren
menu-edit-copy-path = Pfad kopieren
menu-edit-copy-filename = Dateinamen kopieren
menu-edit-copy-as-json = Als JSON kopieren
menu-edit-copy-with-metadata = Mit Metadaten kopieren

# View menu.
menu-view-hint = Enthält Befehle zur Anpassung der Ansicht.
menu-view-filters = Filter
menu-view-preview = Vorschau
menu-view-status-bar = Statusleiste
menu-view-thumbs-xl = Extragroße Miniaturansichten
menu-view-thumbs-l = Große Miniaturansichten
menu-view-thumbs-m = Mittlere Miniaturansichten
menu-view-details = Details
menu-view-window-size = Fenstergröße
menu-view-window-size-hint = Enthält Befehle zur Anpassung der Fenstergröße.
menu-view-window-small = Klein
menu-view-window-medium = Mittel
menu-view-window-large = Groß
menu-view-window-auto = Automatisch anpassen
menu-view-zoom = Zoom
menu-view-zoom-hint = Enthält Befehle zur Anpassung der Schrift- und Symbolgröße.
menu-view-zoom-in = Vergrößern
menu-view-zoom-out = Verkleinern
menu-view-zoom-reset = Zurücksetzen
menu-view-sort-by = Sortieren nach
menu-view-sort-by-hint = Enthält Befehle zum Sortieren der Ergebnisliste.
menu-view-sort-name = Name
menu-view-sort-path = Pfad
menu-view-sort-size = Größe
menu-view-sort-ext = Erweiterung
menu-view-sort-type = Typ
menu-view-sort-modified = Änderungsdatum
menu-view-sort-attributes = Attribute
menu-view-sort-run-count = Ausführungsanzahl
menu-view-sort-run-date = Ausführungsdatum
menu-view-sort-length = Länge
menu-view-sort-similarity = Ähnlichkeitswert
menu-view-sort-asc = Aufsteigend
menu-view-sort-desc = Absteigend
menu-view-go-to = Gehe zu
menu-view-refresh = Aktualisieren
menu-view-theme = Design
menu-view-theme-hint = Zwischen System-, hellem oder dunklem Design wechseln.
menu-view-lenses = Lupen
menu-view-lenses-hint = Sichtbarkeit jeder Lupe in der Ergebnisliste umschalten.
menu-view-on-top = Im Vordergrund
menu-view-on-top-hint = Enthält Befehle, um dieses Fenster über anderen Fenstern zu halten.
menu-view-on-top-never = Nie
menu-view-on-top-always = Immer
menu-view-on-top-while-searching = Während der Suche

# Search menu.
menu-search-hint = Enthält Suchschalter.
menu-search-match-case = Groß-/Kleinschreibung beachten
menu-search-match-whole-word = Ganzes Wort suchen
menu-search-match-path = Pfad einbeziehen
menu-search-match-diacritics = Diakritische Zeichen beachten
menu-search-enable-regex = Regulären Ausdruck aktivieren
menu-search-advanced = Erweiterte Suche…
menu-search-add-to-filters = Zu Filtern hinzufügen…
menu-search-organize-filters = Filter verwalten…
menu-search-filter-everything = Everything
menu-search-filter-archive = Komprimiert (Archiv)
menu-search-filter-folder = Ordner
menu-search-filter-custom = Benutzerdefinierter Filter…

# Bookmarks menu.
menu-bookmarks-hint = Enthält Befehle für die Arbeit mit Lesezeichen.
menu-bookmarks-add = Zu Lesezeichen hinzufügen
menu-bookmarks-organize = Lesezeichen verwalten…

# Tools menu.
menu-tools-hint = Enthält Befehle für Extras.
menu-tools-connect = Mit einem anderen Sourcerer verbinden…
menu-tools-disconnect = Vom anderen Sourcerer trennen
menu-tools-file-list-editor = Dateilisten-Editor…
menu-tools-index-maintenance = Indexwartung
menu-tools-index-maintenance-hint = Werkzeuge zur Indexwartung.
menu-tools-verify-index = Index überprüfen…
menu-tools-compact-index = Index komprimieren…
menu-tools-rebuild-index = Neuaufbau des Index erzwingen…
menu-tools-custom-extractor = Verwaltung benutzerdefinierter Extraktoren…
menu-tools-custom-extractor-hint = Wasm-sandboxed benutzerdefinierte Extraktoren verwalten.
menu-tools-options = Optionen…

# Help menu.
menu-help-hint = Enthält Hilfebefehle.
menu-help-help = Freally-Sourcerer-Hilfe
menu-help-search-syntax = Suchsyntax
menu-help-regex-syntax = Regex-Syntax
menu-help-audio-ref = Referenz für Audio-Modifikatoren
menu-help-similarity-ref = Referenz für Ähnlichkeits-Modifikatoren
menu-help-cli-options = Befehlszeilenoptionen
menu-help-website = Freally-Sourcerer-Website
menu-help-check-updates = Nach Updates suchen…
menu-help-sponsor = Sponsern/Spenden
menu-help-about = Über Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Name
column-path = Pfad
column-size = Größe
column-modified = Geändert
column-type = Typ
column-ext = Erw.
column-sort-by = Nach { $name } sortieren
column-resize = Spalte { $name } anpassen

# Section subtitle bars used inside multiple settings panels.
section-behavior = Verhalten
section-rendering = Darstellung
section-status-bar = Statusleiste
section-display-format = Anzeigeformat
section-loading-priority = Ladepriorität
section-compatibility = Kompatibilität
section-storage = Speicher
section-index-fields = Indexfelder
section-maintenance = Wartung
section-logging = Protokollierung
section-tools = Extras
section-privacy = Datenschutz
section-auto-update = Automatische Updates (+)
section-bind = Server
section-lens = Lupe
section-budgets = Budgets
section-other = Sonstiges
section-per-format-mode = Modus pro Format
section-loudness = Lautheit
section-tuning = Feinabstimmung (+)
section-minhash-lsh = MinHash- + LSH-Parameter (+)
section-top-level = Oberste Ebene
section-file-globs = Datei-Globs
section-file-list-settings = Einstellungen für ausgewählte Dateiliste
section-editor-format = Editor + Format (E + +)
section-api-server = Verbundene PCs
section-freally-extras = Freally-Sourcerer-Extras (+)
section-freally-additions = Freally-Sourcerer-Ergänzungen (+)
section-freally-extensions = Freally-Sourcerer-Erweiterungen (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Letzten Wert verwenden
opt-use-last-value-default = Letzten Wert verwenden (Standard)
opt-low = Niedrig
opt-normal-default = Normal (Standard)
opt-high = Hoch
opt-disabled = Deaktiviert
opt-off = Aus
opt-on-battery = Im Akkubetrieb
opt-always = Immer
opt-clamp-default = Begrenzen (Standard)
opt-wrap = Umbrechen
opt-none = Keine
opt-strict-refuse = Strikt (Abfragen bei Beschädigung ablehnen)
opt-lenient-warn = Nachsichtig (warnen, aber abfragen)
opt-system-default = Systemstandard
opt-drag-select = Ziehen zum Auswählen
opt-auto-binary = Automatisch (binär)
opt-auto-decimal = Automatisch (dezimal)

# Unit suffixes shown next to number inputs.
unit-days = Tage
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Sofort
opt-lazy-default = Verzögert (Standard)
opt-on = Ein
opt-on-default = Ein (Standard)
opt-all = Alle
opt-weekly = Wöchentlich
opt-monthly = Monatlich
opt-name-asc = Name aufst.
opt-name-desc = Name abst.
opt-size-asc = Größe aufst.
opt-size-desc = Größe abst.
opt-modified-asc = Änderungsdatum aufst.
opt-modified-desc = Änderungsdatum abst.
opt-compact = Kompakt
opt-comfortable = Komfortabel
opt-details = Details
opt-thumbnails = Miniaturansichten
opt-local-db-default = Lokale Datenbank (Standard)
opt-file-list = Dateiliste
opt-https-endpoint = HTTPS-API-Endpunkt
opt-right-default = Rechts (Standard)
opt-bottom = Unten
opt-or-and-default = OR > AND (Standard)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (Standard)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast-Film (-23)
opt-true-peak = True Peak (4× Oversampling, Standard)
opt-sample-peak = Sample Peak
opt-auto-per-doc = Automatisch (pro Dokument)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (Standard)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } Kopien · { $bytes }
dupe-group-same-contents = Gleicher Inhalt · { $size }
status-comparing-contents = Inhalte werden verglichen: { $done } von { $total } Dateien
status-file-list = Dateiliste: { $name }
status-file-list-truncated = Zeigt die ersten 5.000 Einträge
refine-label = In Ergebnissen
refine-input-label = Aktuelle Ergebnisse eingrenzen
refine-placeholder = Tippen zum Eingrenzen, Eingabe zum Hinzufügen
refine-count = { $shown } von { $total }
refine-remove-chip = Eingrenzung { $term } entfernen
refine-clear = Leeren
refine-close = Eingrenzungsleiste schließen
menu-search-within-results = In Ergebnissen suchen
ctx-menu-label = Aktionen für das Ergebnis
ctx-open = Öffnen
ctx-reveal = Im Dateimanager anzeigen
ctx-view-hits = Treffer im Kontext anzeigen
ctx-open-with = Öffnen mit
ctx-open-with-none = Keine registrierten Anwendungen
ctx-loading = Wird geladen…
ctx-copy-contents = Inhalt kopieren
ctx-copy-as-file = Als Datei kopieren
ctx-copy-path-list = Pfadliste kopieren
ctx-quote-lines = Eine pro Zeile
ctx-quote-quoted = In Anführungszeichen
ctx-quote-space = Durch Leerzeichen getrennt
ctx-quote-escaped = Shell-escaped
ctx-terminal-here = Terminal hier öffnen
ctx-delete = Löschen…
verb-failed = { $verb } fehlgeschlagen: { $error }
hitviewer-title = Treffer in { $name }
hitviewer-no-matches = Keine Treffer
hitviewer-match-position = Treffer { $current } von { $total }
hitviewer-prev = Zurück
hitviewer-next = Weiter
hitviewer-loading = Wird extrahiert…
hitviewer-extractor = Extrahiert von { $id }
hitviewer-truncated = Dokument für die Anzeige gekürzt
hitviewer-keys = F3 weiter · Umschalt+F3 zurück · Esc schließen
close = Schließen
toast-dismiss = Ausblenden
toast-file-list-opened = { $name } geöffnet — { $count } Einträge
toast-file-list-open-failed = Dateiliste konnte nicht geöffnet werden: { $error }
toast-export-done = { $written } Ergebnisse als { $format } exportiert
toast-export-lossy = { $written } von { $total } Ergebnissen als { $format } exportiert
toast-export-failed = Export fehlgeschlagen: { $error }
toast-search-failed = Suche fehlgeschlagen: { $error }
toast-new-window-failed = Neues Suchfenster konnte nicht geöffnet werden: { $error }
toast-settings-save-failed = Einstellungen konnten nicht gespeichert werden: { $error }
toast-settings-reset-failed = Standardwerte konnten nicht wiederhergestellt werden: { $error }
toast-index-root-failed = { $path } konnte nicht zum Index hinzugefügt werden: { $error }
report-button = Melden
report-unavailable = Die Meldeseite konnte nicht geöffnet werden.
report-crashed = Freally Sourcerer wurde beim letzten Mal unerwartet beendet.
report-dismiss = Ausblenden
settings-privacy-reports = Fehlerberichte werden nur angeboten, wenn in Freally Sourcerer ein Fehler auftritt oder es abstürzt. „Melden“ öffnet die Meldeseite auf freallyproducts.com in Ihrem Browser und zeigt genau, was der Bericht enthält: wo in der App der Fehler auftrat, die App-Version und Ihr Betriebssystem, wobei von jedem Dateipfad nur der Dateiname bleibt. Es wird nichts gesendet, solange Sie den Bericht nicht selbst auf dieser Seite absenden.
logs-crash-drills = Absturzbericht-Übungen
logs-simulate-crash = Absturzbericht simulieren
logs-force-crash = Testabsturz erzwingen und beenden
updates-check-now = Jetzt nach Updates suchen
updates-checking = Wird gesucht…
updates-last-checked = Zuletzt geprüft
updates-never-checked = Nie
updates-current = Sie verwenden die neueste Version ({ $current }).
updates-available = Version { $version } ist verfügbar. Sie verwenden { $current }.
updates-confirm-title = Update installieren
updates-confirm-body = Freally Sourcerer { $version } ist verfügbar.\n\nSie verwenden { $current }. Möchten Sie Freally Sourcerer schließen und die neue Version jetzt installieren?
updates-confirm-yes = Ja, installieren
updates-confirm-no = Jetzt nicht
updates-installing = { $version } wird heruntergeladen und installiert… Freally Sourcerer wird geschlossen.
updates-failed = Update fehlgeschlagen: { $error }
updates-notes-heading = Neuerungen
toast-copied-paths = { $count } Pfade kopiert
toast-copied-contents = Inhalt von { $name } kopiert
toast-copied-files = { $count } Dateien kopiert
settings-node-custom-commands = Eigene Befehle
settings-custom-commands-hint = Hier hinzugefügte Befehle erscheinen im Kontextmenü der Ergebnisse. Verwende { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } und { "{" }ext{ "}" } in den Argumenten.
settings-custom-commands-empty = Noch keine eigenen Befehle.
settings-custom-commands-unnamed = Unbenannter Befehl
settings-custom-commands-name = Name
settings-custom-commands-program = Programm
settings-custom-commands-args = Argumente
settings-custom-commands-extensions = Nur für Erweiterungen
settings-custom-commands-add = Befehl hinzufügen
did-you-mean-label = Meinten Sie
menu-search-match-phonetic = CJK-Phonetik abgleichen

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Indexzustand…
health-title = Indexzustand
health-loading = Indexzustand wird gelesen…
health-all-good = Alle überwachten Orte sind aktuell.
health-no-watched-roots = Es werden noch keine Ordner indiziert.
health-col-volume = Ort
health-col-status = Status
health-col-lag = Verzögerung
health-col-last-event = Letzte Änderung
health-col-applied = Übernommen
health-col-dropped = Verworfen
health-col-queue = Warteschlange
health-status-live = Live
health-status-scan-only = Nur Scan
health-lag-value = { $last } ms (Spitze { $max } ms)
health-no-events-yet = Noch keine Änderungen
health-never = Nie
health-ago = vor { $secs } s
health-legend = Die Verzögerung ist die Zeit von einer Änderung auf der Festplatte bis zu ihrem Erscheinen in den Ergebnissen. „Übernommen“ zählt indizierte Ereignisse, zusammengefasste Ereignisse in Klammern.
health-extraction-untracked = Der Rückstand bei der Inhaltsextraktion wird noch nicht erfasst.
health-extraction-backlog = Rückstand bei der Inhaltsextraktion: { $count }
health-fix-rebuild = Index neu aufbauen
health-advice-journal-stream-reset = Das Betriebssystem hat den Änderungsstrom auf { $root } verworfen. Zwischenzeitliche Änderungen fehlen im Index — ein Neuaufbau stellt sie wieder her.
health-advice-events-dropped = { $count } Änderungen auf { $root } trafen schneller ein, als sie indiziert werden konnten, und wurden verworfen. Ein Neuaufbau stellt sie wieder her.
health-advice-not-monitoring = Änderungen auf { $root } werden nicht verfolgt; die Ergebnisse aktualisieren sich nur bei einem erneuten Scan.
health-advice-high-lag = Änderungen auf { $root } brauchen bis zu { $count } ms, um in den Ergebnissen zu erscheinen.
health-advice-queue-saturated = Die Änderungswarteschlange für { $root } ist fast voll ({ $count } warten); Änderungen könnten verworfen werden.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = offline — { $name }
results-similarity-score = Ähnlichkeit { $score }
results-offline-badge-title = Das Laufwerk mit dieser Datei ist nicht angeschlossen. Der Eintrag stammt aus Freally Sourcerers Katalog dieses Geräts.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Rückgängig
menu-edit-redo = Wiederholen
menu-edit-bulk-rename = Umbenennen…
rename-title = { $count } ausgewählte umbenennen
rename-find = Suchen
rename-replace = Ersetzen durch
rename-use-regex = Regulärer Ausdruck
rename-ignore-case = Groß-/Kleinschreibung ignorieren
rename-part = Anwenden auf
rename-part-stem = Name ohne Erweiterung
rename-part-full = Ganzer Dateiname
rename-case = Schreibweise
rename-case-none = Unverändert
rename-case-lower = kleinbuchstaben
rename-case-upper = GROSSBUCHSTABEN
rename-case-title = Erster Buchstabe Groß
rename-counter-start = Zähler ab
rename-hint = { "{" }n{ "}" } fügt einen Zähler ein, { "{" }n:03{ "}" } füllt ihn auf. Mit regulären Ausdrücken fügt $1 eine Gruppe ein.
rename-col-before = Vorher
rename-col-after = Nachher
rename-col-status = Status
rename-status-ok = Wird umbenannt
rename-status-unchanged = Unverändert
rename-status-invalid = Ungültiger Name
rename-status-collision = Zwei Dateien hätten denselben Namen
rename-status-exists = Eine Datei hat diesen Namen bereits
rename-invalid-empty = Name wäre leer
rename-invalid-path-separator = Name darf kein Ordnertrennzeichen enthalten
rename-invalid-dot-name = Name darf nicht . oder .. sein
rename-invalid-forbidden-character = Name enthält ein für Dateien unzulässiges Zeichen
rename-invalid-reserved-name = Name ist vom Betriebssystem reserviert
rename-invalid-bad-pattern = Das Suchmuster ist ungültig
rename-summary = { $count } Dateien werden umbenannt.
rename-blocked = Beheben Sie die markierten Zeilen. Bis dahin wird nichts geändert.
rename-apply = Umbenennen
rename-toast-done = { $count } Dateien umbenannt
rename-nothing-selected = Wählen Sie zuerst Ergebnisse aus.
ops-toast-undone = Rückgängig — { $count } Dateien zurückgesetzt
ops-toast-redone = Wiederholt — { $count } Dateien erneut umbenannt
about-portable-on = Portabler Modus ist aktiv
about-portable-hint = Index, Einstellungen und Lesezeichen bleiben in diesem Ordner. Auf diesem Computer wird nichts gespeichert.
settings-results-natural-sort = Natürliche Sortierung (file2 vor file10)
menu-search-ignore-punctuation = Satzzeichen ignorieren
menu-search-ignore-whitespace = Leerzeichen ignorieren
regex-builder-title = Baukasten für reguläre Ausdrücke
regex-builder-placeholder = Muster eingeben, z. B. ^bericht-\d+
regex-builder-match-count = { $matched } von { $total } angezeigten Namen passen
regex-builder-no-results = Suche zuerst etwas — der Baukasten testet dein Muster an den angezeigten Namen.
regex-builder-cheatsheet = Spickzettel
regex-builder-flavor-note = Rust-Syntax. Keine Rückverweise und kein Lookaround — die Suchmaschine unterstützt sie nicht.
regex-builder-use = Dieses Muster verwenden
regex-cheat-any = Ein beliebiges Zeichen
regex-cheat-classes = Ziffer, Wortzeichen, Leerraum
regex-cheat-set = Eines aus der Menge oder keines davon
regex-cheat-repeat = Keines oder mehr, eines oder mehr, optional
regex-cheat-count = Genau, mindestens oder ein Bereich
regex-cheat-anchor = Anfang und Ende des Namens
regex-cheat-alt = Entweder das eine oder das andere
regex-cheat-inline-flag = Ab hier Groß-/Kleinschreibung ignorieren
regex-cheat-noncapturing = Gruppieren ohne zu erfassen
regex-cheat-escape = Sonderzeichen maskieren
quicklook-title = Schnellansicht
quicklook-position = { $at } von { $total }
quicklook-hint = Pfeiltasten wechseln die Ergebnisse · Leertaste oder Esc schließt
quicklook-open-native = In der macOS-Schnellansicht öffnen
menu-view-sidebar = Seitenleiste
sidebar-title = Seitenleiste
sidebar-bookmarks = Lesezeichen
sidebar-filters = Filter
sidebar-volumes = Laufwerke
sidebar-recent = Letzte Suchen
sidebar-no-bookmarks = Noch keine Lesezeichen
sidebar-no-volumes = Keine Laufwerke indiziert
sidebar-no-recent = Noch nichts
sidebar-clear-recent = Leeren
menu-tools-permission-health = Berechtigungsstatus…
permissions-title = Berechtigungsstatus
permissions-all-clear = Alles, was Freally Sourcerer indizieren sollte, war lesbar.
permissions-summary = { $denied } Ordner konnten wegen verweigertem Zugriff nicht gelesen werden, { $other } schlugen aus anderen Gründen fehl. Die enthaltenen Dateien stehen nicht im Index und erscheinen nicht in den Ergebnissen.
permissions-truncated = { $dropped } weitere wurden gezählt, aber nicht aufgeführt.
permissions-how-to-fix = So beheben Sie das
permissions-by-volume = Wo
permissions-group-counts = { $denied } verweigert · { $other } andere
permissions-macos-granted = Freally Sourcerer hat bereits vollen Festplattenzugriff. Die Ordner unten sind durch etwas anderes geschützt — prüfen Sie Eigentümer und Berechtigungen.
permissions-macos-steps = macOS schützt diese Ordner, bis Sie vollen Festplattenzugriff gewähren. Öffnen Sie Datenschutz & Sicherheit → Festplattenvollzugriff, aktivieren Sie Freally Sourcerer, beenden und öffnen Sie Freally Sourcerer neu und starten Sie einen neuen Scan.
permissions-macos-open-settings = Einstellungen für Festplattenvollzugriff öffnen
permissions-macos-undetermined = Freally Sourcerer konnte nicht feststellen, ob der volle Festplattenzugriff bereits gewährt ist — das ist also möglicherweise nicht die Ursache.
permissions-linux-steps = Ihr Benutzer kann diese Pfade nicht lesen. Prüfen Sie Eigentümer und Modus des Ordners, oder hängen Sie das Dateisystem mit für Ihr Konto passierbaren Rechten ein. Für systemweite Pfade muss der Dienst eventuell mit erhöhten Rechten laufen.
permissions-windows-steps = Eine Windows-Zugriffsregel verweigert Ihrem Konto den Zugriff. Öffnen Sie Eigenschaften → Sicherheit des Ordners, um die Regel zu sehen, oder lassen Sie den Indexdienst als lesberechtigter Benutzer laufen.
permissions-generic-steps = Das Betriebssystem hat das Lesen dieser Pfade verweigert. Prüfen Sie die Berechtigungen.
status-paths-skipped = { $count } Ordner übersprungen
media-open-externally = Im Systemplayer öffnen
media-play-pause = Abspielen oder pausieren
media-seek = Suchen
media-loop = Wiederholen
media-volume = Lautstärke

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — die Eigenschaften-Lens. Die Eigenschaftsnamen selbst werden aus dem Registry-Schlüssel abgeleitet und nicht übersetzt.
lens-property = Eigenschaften
settings-lp-blurb = Liest Container-Header — Bildabmessungen, EXIF, Dokumentautoren, Binärarchitektur — sobald eine Suche zum ersten Mal danach fragt, und merkt sich die Antwort, bis sich die Datei ändert.
settings-lp-enable = Eigenschaften-Lens aktivieren
settings-lp-budget = Zeitbudget pro Datei
section-lp-groups = Eigenschaftsgruppen
section-lp-columns = Spalten
settings-lp-auto-layouts = Spalten automatisch wechseln, wenn ein einzelner Typfilter gewählt wird
section-lp-sqlite = SQLite-Datenbanken
settings-lp-sqlite-blurb = Tabellen- und Spaltennamen werden immer indiziert. Zeileninhalte nur, wenn Sie dies einschalten — eine Datenbank im Download-Ordner sind die Anwendungsdaten von jemandem.
settings-lp-sqlite-rows = Erste Zeilen von Textspalten indizieren
column-add = Spalte hinzufügen
column-remove = Spalte { $name } entfernen
stats-title = Ergebnisstatistik
stats-open-hint = Statistik zu diesen Ergebnissen anzeigen
stats-loading = Wird zusammengefasst…
stats-failed = Diese Ergebnisse konnten nicht zusammengefasst werden: { $error }
stats-truncated = Die ersten 200.000 Treffer wurden gezählt; jede Zahl unten ist eine Untergrenze.
stats-files = Dateien
stats-folders = Ordner
stats-total-bytes = Gesamtgröße
stats-dupe-groups = Duplikatgruppen
stats-dupe-freed = Frei, wenn je eine bleibt
stats-extremes = Extremwerte
stats-largest = Größte
stats-oldest = Älteste
stats-newest = Neueste
stats-by-kind = Nach Art
stats-by-extension = Nach Endung
yes = Ja
no = Nein

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Breite
property-height = Höhe
property-dimensions = Abmessungen
property-aspect-ratio = Seitenverhältnis
property-orientation = Ausrichtung
property-megapixels = Megapixel
property-bit-depth = Farbtiefe
property-color-space = Farbraum
property-has-alpha = Mit Transparenz
property-animated = Animiert
property-frame-count = Anzahl der Einzelbilder
property-progressive = Progressiv
property-icc-profile = ICC-Profil
property-date-taken = Aufnahmedatum
property-camera-make = Kamerahersteller
property-camera-model = Kameramodell
property-iso = ISO
property-aperture = Blende
property-focal-length = Brennweite
property-flash = Blitz
property-has-gps = Mit GPS
property-video-codec = Videocodec
property-container = Container
property-duration = Dauer
property-resolution = Auflösung
property-framerate = Bildrate
property-video-bitrate = Video-Bitrate
property-audio-tracks = Audiospuren
property-subtitle-tracks = Untertitelspuren
property-author = Autor
property-title = Titel
property-subject = Betreff
property-keywords = Stichwörter
property-page-count = Seitenzahl
property-word-count = Wortzahl
property-created-with = Erstellt mit
property-binary-type = Binärtyp
property-product-name = Produktname
property-company = Firma
property-file-version = Dateiversion
property-product-version = Produktversion
property-signature = Signatur
property-publisher = Herausgeber
property-package-name = Paketname
property-package-version = Paketversion
property-package-arch = Paketarchitektur
property-package-vendor = Paketanbieter
property-package-format = Paketformat
property-bundle-id = Bundle-ID
property-link-target = Verknüpfungsziel
property-link-args = Verknüpfungsargumente
property-link-type = Verknüpfungstyp
property-broken-link = Defekte Verknüpfung
property-entry-count = Anzahl der Einträge
property-compression-ratio = Kompressionsrate
property-encrypted-archive = Verschlüsseltes Archiv
property-multi-volume = Mehrteilig
property-uncompressed-size = Unkomprimierte Größe
property-font-family = Schriftfamilie
property-font-style = Schriftschnitt
property-font-weight = Schriftstärke
property-glyph-count = Anzahl der Glyphen
property-font-scripts = Schriftsysteme
property-font-embedding = Einbettung
property-from = Von
property-mail-to = An
property-mail-date = Sendedatum
property-attachment-count = Anzahl der Anhänge
property-message-count = Anzahl der Nachrichten
property-table-count = Anzahl der Tabellen
property-table-names = Tabellennamen
property-column-names = Spaltennamen
property-row-count = Zeilenzahl
property-artist = Interpret
property-album-artist = Albuminterpret
property-album = Album
property-genre = Genre
property-year = Jahr
property-track = Titelnummer
property-composer = Komponist
property-loop = Loop
property-root-note = Grundton
property-tempo = Tempo
property-beats = Schläge

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Endbenutzer-Lizenzvereinbarung
eula-version = Version { $version }
eula-intro = Bitte lesen Sie die folgende Vereinbarung. Sie müssen ihr zustimmen, bevor Sie Freally Sourcerer verwenden können.
eula-scroll-hint = Zum Ende scrollen, um „Ich stimme zu" zu aktivieren.
eula-thanks = Danke fürs Lesen.
eula-agree = Ich stimme zu
eula-decline = Ablehnen & Beenden
eula-error = Zustimmung konnte nicht gespeichert werden: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimieren
titlebar-maximize = Maximieren
titlebar-restore = Verkleinern
titlebar-close = Schließen

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Vorschau von { $name }
peek-play = Abspielen

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tags…
ctx-note = Notiz…
ctx-add-to-collection = Zu Sammlung hinzufügen
ctx-new-collection = Neue Sammlung…
ctx-remove-from-collection = Aus Sammlung entfernen
tags-title-one = Tags für { $name }
tags-title-many = Tags für { $count } Dateien
tags-none = Noch keine Tags.
tags-remove = { $tag } entfernen
tags-keep = { $tag } behalten
tags-add-label = Tags hinzufügen
tags-add-placeholder = Arbeit, dringend
tags-hint = Tags mit Kommas trennen. Tags werden neben dem Index gespeichert, nie in der Datei.
note-title = Notiz zu { $name }
note-label = Notiz
note-hint = Eine leere Notiz entfernt die Notiz.
collection-new-title = Neue Sammlung
collection-rename-title = { $name } umbenennen
collection-name-label = Name
collection-name-quote = Ein Name darf kein doppeltes Anführungszeichen enthalten.
collection-delete-confirm = Die Sammlung { $name } löschen? Ihre Dateien bleiben, wo sie sind.
sidebar-collections = Sammlungen
sidebar-no-collections = Noch keine: Rechtsklick auf ein Ergebnis, dann Zu Sammlung hinzufügen.
sidebar-collection-rename = { $name } umbenennen
sidebar-collection-delete = { $name } löschen
annotation-failed = Nicht gespeichert: { $error }
toast-tags-saved-one = Tags gespeichert
toast-tags-saved-many = Tags für { $count } Dateien gespeichert
toast-note-saved = Notiz gespeichert
toast-note-removed = Notiz entfernt
toast-added-to-collection = { $count } zu { $name } hinzugefügt
toast-removed-from-collection = { $count } aus { $name } entfernt
toast-collection-renamed = Umbenannt in { $name }
toast-collection-deleted = { $name } gelöscht

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Makros verwalten…
macros-title = Makros
macros-hint = Ein Makro steht für eine Suche: Benennen Sie es hier und geben Sie dann seinen Namen mit einem Doppelpunkt in eine Suche ein, etwa work:. Schreiben Sie $1$ in seine Suche, damit es einen Wert annimmt, etwa by:lovelace.
macros-empty = Noch keine Makros.
macros-name = Name
macros-add = Hinzufügen
macros-save = Speichern
macros-edit = Bearbeiten
macros-refused = Nicht übernommen: { $reason }
macros-query = Suchen

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Momentaufnahme speichern…
menu-search-snapshots = Momentaufnahmen…
snapshots-title = Momentaufnahmen
snapshots-save-label = Die Suche auf dem Bildschirm speichern als
snapshots-save = Momentaufnahme speichern
snapshots-empty = Noch keine Momentaufnahmen.
snapshots-meta = Dateien: { $count } · aufgenommen { $date }
snapshots-compare = Mit jetzt vergleichen
snapshots-since = Seit „{ $name }“
snapshots-added = Hinzugekommen: { $count }
snapshots-gone = Verschwunden: { $count }
snapshots-changed = Geändert: { $count }
snapshots-unchanged = Seitdem hat sich nichts geändert.
snapshots-refused = Nicht ausgeführt: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Diese Suche überwachen…
monitors-title = Überwachungen
monitors-add-label = Die Suche auf dem Bildschirm überwachen als
monitors-add = Überwachen
monitors-empty = Noch keine Überwachungen.
monitors-new-count = Neu: { $count }
monitors-paused = Pausiert, solange der Datenschutzmodus an ist
monitors-open = Öffnen
monitors-opened = Neu seit dem letzten Blick: { $count }
monitors-none-new = Nichts Neues seit dem letzten Blick.
monitors-refused = Nicht ausgeführt: { $reason }
monitors-toast = { $name }: { $count } neu
sidebar-monitors = Überwachungen
sidebar-no-monitors = Keine Überwachungen

## Build 9 (TASK-053): file hashes
checksum-ask = Um diese Prüfsumme zu finden, werden { $files } Dateien gelesen ({ $size }). Jetzt lesen?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Suchen
tui-hint = ↑↓ bewegen · Tab nächste Lupe · Enter Pfad ausgeben · Esc beenden
tui-type-to-search = Tippe, um zu suchen
tui-searching = Suche läuft…
tui-no-matches = Keine Treffer
tui-error = Der Indexer hat nicht geantwortet: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Kataloge
catalogues-hint = Jedes Laufwerk, das Sourcerer indexiert hat, angeschlossen oder nicht. Die Dateien eines getrennten Laufwerks bleiben auffindbar; benenne einen Katalog um, um Laufwerke zu unterscheiden, oder vergiss eines, das du nicht mehr anschließt.
catalogues-empty = Noch kein Laufwerk wurde indexiert.
catalogues-online = Angeschlossen
catalogues-offline = Nicht angeschlossen
catalogues-name = Name
catalogues-rename = Umbenennen
catalogues-mount = Eingehängt unter
catalogues-last-seen = Zuletzt gesehen
catalogues-holds = Enthält
catalogues-totals = Dateien: { $files } · { $size }
catalogues-forget = Vergessen…
catalogues-forget-plugged-in = Ein angeschlossenes Laufwerk kann nicht vergessen werden.
catalogues-forget-confirm = „{ $name }“ vergessen? Seine Dateien verlassen den Index von Sourcerer (Dateien: { $files }, { $size }); die Dateien auf dem Laufwerk bleiben unberührt. Wieder angeschlossen, wird es neu indexiert.
catalogues-forgotten = „{ $name }“ vergessen (Dateien: { $files }).
catalogues-failed = Die Kataloge konnten nicht geändert werden: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Barrierefreiheit
a11y-hint = Farben mit Bedeutung werden für den gewählten Modus neu eingefärbt; jede Bedeutung hat zusätzlich ein Wort oder ein Zeichen.
a11y-color-vision = Farbsehen
a11y-color-vision-none = Standard
a11y-color-vision-red-green = Rot-Grün
a11y-color-vision-blue-yellow = Blau-Gelb
a11y-color-vision-mono = Monochrom
a11y-contrast = Kontrast
a11y-contrast-system = Wie das System
a11y-contrast-normal = Normal
a11y-contrast-high = Hoch
a11y-motion = Bewegung
a11y-motion-system = Wie das System
a11y-motion-on = Reduziert
a11y-motion-off = Voll
a11y-text-size = Textgröße

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Lassen Sie Ihre anderen PCs im selben Heimnetz den Index dieses PCs durchsuchen. Sie sehen die Namen von Dateien und Ordnern, wo sie liegen, ihre Größe und ihr Datum, nie den Inhalt einer Datei. Nur ein PC mit privater Netzwerkadresse, der das Token hat, kommt herein. Nichts lauscht, bevor Sie es einschalten, und nichts wird im Netzwerk angekündigt.
lan-enable = Andere PCs diesen PC durchsuchen lassen
lan-listening = Lauscht auf { $address }.
lan-not-listening = Lauscht nicht: { $error }
lan-off = Aus: nichts lauscht.
lan-started = Andere PCs können diesen PC jetzt durchsuchen.
lan-fingerprint = Das Zertifikat dieses PCs (der andere PC zeigt dasselbe beim ersten Verbinden):
lan-token-section = Token
lan-token-once = Das Token, nur dieses eine Mal gezeigt. Übertragen Sie es auf den anderen PC:
lan-token-copy = Token kopieren
lan-token-copied = Token kopiert.
lan-token-kept = Ein Token ist gesetzt. Es wird nur beim Erstellen gezeigt: Erstellen Sie ein neues, wenn Sie es wieder brauchen (das alte gilt dann nicht mehr).
lan-token-none = Beim ersten Einschalten wird ein Token erstellt.
lan-token-made = Neues Token erstellt; das alte gilt nicht mehr.
lan-failed = Fehlgeschlagen: { $error }
lan-remotes-intro = Die PCs, mit denen dieser verbunden war, und das Zertifikat, das jeder beim ersten Mal zeigte. Vergessen Sie einen, um sich neu zu verbinden, nachdem er ein neues Zertifikat erstellt hat.
lan-remotes-none = Noch keine. Extras › Mit einem anderen Sourcerer verbinden… verbindet mit einem.
lan-remotes-forget = Vergessen
lan-remotes-forget-named = { $name } vergessen
lan-remotes-searched = wird durchsucht
connect-title = Mit einem anderen Sourcerer verbinden
connect-address = Adresse:
connect-token = Token:
connect-hint = Die Adresse des anderen PCs in Ihrem Heimnetz, etwa 192.168.1.20 (mit :Port, wenn es nicht 7437 ist), und das Token aus seinen Optionen › Von einem anderen PC durchsuchen. Lassen Sie das Token leer bei einem PC, mit dem Sie schon verbunden waren.
connect-go = Verbinden
connect-trust-question = Dieses Zertifikat hat geantwortet. Vergleichen Sie es mit dem in Optionen › Von einem anderen PC durchsuchen auf jenem PC, und verbinden Sie nur, wenn beide gleich sind:
connect-trust = Sie stimmen überein: verbinden
connect-connected = Durchsucht jetzt { $name }.
connect-error-address = Das ist keine Adresse.
connect-error-unreachable = Nicht erreichbar: { $error }
connect-error-changed = Sein Zertifikat hat sich seit der letzten Verbindung geändert. Hat jener PC ein neues erstellt, vergessen Sie ihn in Optionen › Andere PCs und verbinden Sie sich erneut.
connect-error-token = Das Token wurde abgelehnt.
connect-error-tries = Zu viele falsche Tokens: Versuchen Sie es in einer Minute erneut.
connect-error-not-connected = Mit keinem anderen PC verbunden.
connect-error-refused = Abgelehnt: { $error }
results-remote-badge = auf { $name }
results-remote-badge-title = Auf einem anderen PC gefunden: Es öffnet sich dort, nicht hier
remote-open-there = { $name } liegt auf { $pc }: Öffnen Sie es auf jenem PC.
