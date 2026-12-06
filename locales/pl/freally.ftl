# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Jedno wyszukiwanie. Każde źródło. Każdy system.
window-title = Freally Sourcerer
search-placeholder = Szukaj…
about-version = Wersja { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Gotowe
status-indexed = Zindeksowano ({ $count } plików)
status-indexing = Indeksowanie… { $done }/{ $total }
status-paused = Wstrzymano
status-error = Błąd
status-result-count-one = { $count } wynik
status-result-count-many = { $count } wyników
status-selection = · zaznaczono { $count }
status-selection-size = Zaznaczono: { $size }
status-query-timing = Zapytanie: { $ms } ms
status-endpoint-local = Lokalna baza
status-endpoint-remote = Przeszukiwanie: { $name }

menu-file = Plik
menu-edit = Edycja
menu-view = Widok
menu-search = Szukaj
menu-bookmarks = Zakładki
menu-tools = Narzędzia
menu-help = Pomoc

theme-system = Systemowy
theme-light = Jasny
theme-dark = Ciemny

lens-filename = Nazwa pliku
lens-content = Treść
lens-audio = Dźwięk
lens-similarity = Podobieństwo
lens-similarity-section = Może chodzi o

parse-error-empty = Wpisz zapytanie, aby rozpocząć.
parse-error-unknown = Nierozpoznana składnia w tym miejscu.

action-open = Otwórz
action-reveal = Pokaż w folderze
action-copy-path = Kopiuj ścieżkę
action-copy-name = Kopiuj nazwę
action-delete = Usuń

quick-filter-audio = Dźwięk
quick-filter-video = Wideo
quick-filter-image = Obraz
quick-filter-document = Dokument
quick-filter-executable = Plik wykonywalny
quick-filter-archive = Archiwum

wizard-title = Witamy w Freally Sourcerer
wizard-step-roots = Wybierz, co indeksować
wizard-step-hotkey = Wybierz skrót globalny
wizard-step-locale = Wybierz język
wizard-step-theme = Wybierz motyw
wizard-finish = Zakończ

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Opcje
settings-search-placeholder = Szukaj opcji…
settings-restore-defaults = Przywróć domyślne
settings-ok = OK
settings-cancel = Anuluj
settings-apply = Zastosuj

# Tree nav groups (PRD §8.1.1).
settings-group-general = Ogólne
settings-group-indexes = Indeksy
settings-group-lenses = Soczewki
settings-group-network = Sieć

# Tree nav leaves.
settings-node-ui = Interfejs
settings-node-home = Start
settings-node-search = Szukaj
settings-node-results = Wyniki
settings-node-view = Widok
settings-node-context-menu = Menu kontekstowe
settings-node-fonts-colors = Czcionki i kolory
settings-node-keyboard = Klawiatura
settings-node-history = Historia
settings-node-indexes-top = (najwyższy poziom)
settings-node-volumes = Woluminy
settings-node-folders = Foldery
settings-node-file-lists = Listy plików
settings-node-exclude = Wykluczenia
settings-node-https-server = Przeszukiwanie z innego komputera
settings-node-etp-api = Inne komputery
settings-node-privacy = Prywatność i aktualizacje
settings-node-logs = Dzienniki i debugowanie
settings-node-backup = Kopia zapasowa, eksport, reset
settings-node-locale = Język
settings-node-about = O programie

# §8.2 General → UI.
settings-ui-theme = Motyw
settings-ui-run-bg = Działaj w tle
settings-ui-run-bg-hint = Zamknięcie okna zostawia Sourcerera działającego w zasobniku (potrzebna jest ikona w zasobniku, by wrócić); Plik › Zakończ go zamyka.
settings-ui-show-tray = Pokaż ikonę w zasobniku / pasku menu
settings-ui-single-click-tray = Pojedyncze kliknięcie zasobnika / paska menu
settings-ui-new-window-from-tray = Otwórz nowe okno z ikony zasobnika
tray-show = Pokaż Freally Sourcerer
settings-ui-new-window-on-launch = Otwieraj nowe okno przy uruchamianiu Freally Sourcerer
settings-ui-search-as-you-type = Szukaj podczas pisania
settings-ui-select-on-mouse-click = Zaznacz wyszukiwanie po kliknięciu myszą
settings-ui-focus-on-activate = Aktywuj pole wyszukiwania po włączeniu
settings-ui-full-row-select = Zaznaczanie całego wiersza
settings-ui-single-click-open = Otwieranie pojedynczym kliknięciem
settings-ui-underline-titles = Podkreślaj tytuły ikon
settings-ui-row-density = Gęstość wyników
settings-ui-row-density-compact = Kompaktowa (32 px)
settings-ui-row-density-comfortable = Komfortowa (44 px)
settings-ui-show-timing-badges = Pokaż plakietki czasu dla każdej soczewki
settings-ui-anim-crossfade = Animowane przejście motywu

# §8.3 General → Home.
settings-home-match-case = Uwzględniaj wielkość liter
settings-home-match-whole-word = Dopasuj całe słowo
settings-home-match-path = Dopasuj ścieżkę
settings-home-match-diacritics = Uwzględniaj znaki diakrytyczne
settings-home-match-regex = Dopasuj wyrażenie regularne
settings-home-search = Szukaj (własne domyślne zapytanie)
settings-home-filter = Filtr
settings-home-sort = Sortowanie
settings-home-view = Widok
settings-home-index = Indeks
settings-home-default-lens-visibility = Domyślna widoczność soczewek
settings-home-default-lens-result-limits = Domyślne limity wyników soczewek

# §8.4 General → Search.
settings-search-fast-ascii = Szybkie wyszukiwanie ASCII
settings-search-mp-sep = Dopasuj ścieżkę, gdy termin zawiera separator ścieżki
settings-search-mw-fn = Dopasuj całą nazwę pliku przy użyciu symboli wieloznacznych
settings-search-lit-ops = Zezwalaj na operatory literalne
settings-search-paren = Zezwalaj na grupowanie nawiasami okrągłymi
settings-search-env = Rozwijaj zmienne środowiskowe
settings-search-fwd-slash = Zamieniaj ukośniki na ukośniki wsteczne
settings-search-precedence = Pierwszeństwo operatorów
settings-search-strict-everything = Tryb ścisłej składni Everything
settings-search-auto-regex = Automatycznie wykrywaj wyrażenia regularne
settings-search-mod-comp = Uzupełnianie modyfikatorów
settings-search-parse-tree = Pokaż drzewo składni po najechaniu

# §8.5 General → Results.
settings-results-hide-empty = Ukryj wyniki, gdy wyszukiwanie jest puste
settings-results-clear-on-search = Czyść zaznaczenie przy wyszukiwaniu
settings-results-close-on-execute = Zamknij okno po wykonaniu
settings-results-dbl-path = Otwórz ścieżkę dwukrotnym kliknięciem w kolumnie ścieżki
settings-results-auto-scroll = Automatycznie przewijaj widok
settings-results-dquote-copy = Kopiuj w cudzysłowie jako ścieżkę
settings-results-no-ext-rename = Nie zaznaczaj rozszerzenia podczas zmiany nazwy
settings-results-sort-date-desc = Najpierw sortuj daty malejąco
settings-results-sort-size-desc = Najpierw sortuj rozmiary malejąco
settings-results-list-focus = Fokus listy wyników
settings-results-icon-prio = Priorytet wczytywania ikon
settings-results-thumb-prio = Priorytet wczytywania miniatur
settings-results-ext-prio = Priorytet wczytywania informacji rozszerzonych
settings-results-group-by-lens = Grupuj wyniki według soczewki
settings-results-snippet-inline = Pokaż podgląd fragmentu w wierszu

# §8.6 General → View.
settings-view-double-buffer = Podwójne buforowanie
settings-view-alt-rows = Naprzemienny kolor wierszy
settings-view-row-mouseover = Pokaż podświetlenie wiersza po najechaniu
settings-view-highlight-terms = Pokaż podświetlone wyszukiwane terminy
settings-view-status-show-selected = Pokaż zaznaczony element na pasku stanu
settings-view-rc-with-sel = Pokaż liczbę wyników wraz z liczbą zaznaczonych
settings-view-status-show-size = Pokaż rozmiar na pasku stanu
settings-view-tooltips = Pokaż podpowiedzi
settings-view-update-on-scroll = Aktualizuj widok natychmiast po przewinięciu
settings-view-size-format = Format rozmiaru
settings-view-selection-rect = Prostokąt zaznaczenia
settings-view-audio-badges = Pokaż plakietki LUFS / kodeka / długości w wierszach dźwięku
settings-view-similarity-score = Pokaż wynik podobieństwa w wierszach podobieństwa
settings-view-preview-pane = Panel podglądu
settings-view-hover-preview = Pokazuj podgląd po najechaniu
settings-view-hover-delay = Podgląd po najechaniu otwiera się po
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = Podgląd po najechaniu odtwarza dźwięk

# §8.7 General → Context Menu.
settings-context-menu-visibility = Widoczność
settings-context-menu-show = Pokaż
settings-context-menu-shift = Pokaż tylko z wciśniętym Shift
settings-context-menu-hide = Ukryj
settings-context-menu-command = Makro polecenia
settings-context-menu-open-folders = Otwórz (foldery)
settings-context-menu-open-files = Otwórz (pliki)
settings-context-menu-open-path = Otwórz ścieżkę
settings-context-menu-explore = Eksploruj
settings-context-menu-explore-path = Eksploruj ścieżkę
settings-context-menu-copy-name = Kopiuj nazwę do schowka
settings-context-menu-copy-path = Kopiuj ścieżkę do schowka
settings-context-menu-copy-full-name = Kopiuj pełną nazwę do schowka
settings-context-menu-reveal = Pokaż w Freally Sourcerer
settings-context-menu-send-to = Wyślij do Freally Sourcerer (ścieżka)

# §8.8 General → Fonts & Colors.
settings-fc-font = Czcionka
settings-fc-size = Rozmiar
settings-fc-state-normal = Normalny
settings-fc-state-highlighted = Podświetlony
settings-fc-state-current-sort = Bieżące sortowanie
settings-fc-state-current-sort-h = Bieżące sortowanie (podświetlone)
settings-fc-state-selected = Zaznaczony
settings-fc-state-selected-h = Zaznaczony (podświetlony)
settings-fc-state-inactive-selected = Nieaktywny zaznaczony
settings-fc-state-inactive-selected-h = Nieaktywny zaznaczony (podświetlony)
settings-fc-foreground = Pierwszy plan
settings-fc-background = Tło
settings-fc-bold = Pogrubienie
settings-fc-italic = Kursywa
settings-fc-default = Domyślny
settings-fc-per-lens-accent = Akcent dla soczewki
settings-fc-theme-inherit = Automatycznie odwracaj własne kolory przy zmianie motywu

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Skrót globalny
settings-keyboard-hotkey-unavailable = Nie można użyć { $chord }: inny program lub system już go używa.
settings-keyboard-new-window = Skrót nowego okna
settings-keyboard-show-window = Skrót pokazania okna
settings-keyboard-toggle-window = Skrót przełączania okna
settings-keyboard-show-commands = Pokaż polecenia zawierające
settings-keyboard-add-chord = + Dodaj akord
settings-keyboard-remove-chord = Usuń

# §8.10 History.
settings-history-search-enable = Włącz historię wyszukiwania
settings-history-search-keep = Przechowuj historię wyszukiwania przez { $days } dni
settings-history-run-enable = Włącz historię uruchomień
settings-history-run-keep = Przechowuj historię uruchomień przez { $days } dni
settings-history-clear-now = Wyczyść teraz
settings-history-privacy-mode = Tryb prywatny
settings-history-per-lens = Historia dla każdej soczewki

# §8.11 Indexes (top-level).
settings-ix-database-location = Lokalizacja bazy danych
settings-ix-multiuser = Nazwa pliku bazy wielu użytkowników
settings-ix-compress = Kompresuj bazę danych
settings-ix-recent-changes = Indeksuj ostatnie zmiany
settings-ix-file-size = Indeksuj rozmiar pliku
settings-ix-fast-size-sort = Szybkie sortowanie według rozmiaru
settings-ix-folder-size = Indeksuj rozmiar folderu
settings-ix-fast-folder-size-sort = Szybkie sortowanie według rozmiaru folderu
settings-ix-date-created = Indeksuj datę utworzenia
settings-ix-fast-date-created = Szybkie sortowanie według daty utworzenia
settings-ix-date-modified = Indeksuj datę modyfikacji
settings-ix-fast-date-modified = Szybkie sortowanie według daty modyfikacji
settings-ix-date-accessed = Indeksuj datę dostępu
settings-ix-fast-date-accessed = Szybkie sortowanie według daty dostępu
settings-ix-attributes = Indeksuj atrybuty
settings-ix-fast-attributes = Szybkie sortowanie według atrybutów
settings-ix-fast-path-sort = Szybkie sortowanie według ścieżki
settings-ix-fast-extension-sort = Szybkie sortowanie według rozszerzenia
settings-ix-force-rebuild = Wymuś przebudowę
settings-ix-compact = Kompaktuj indeks
settings-ix-verify = Zweryfikuj indeks
settings-ix-integrity-policy = Zasady integralności indeksu
settings-ix-memory-budget = Budżet pamięci indeksera
settings-ix-throttle = Ograniczanie indeksowania w tle

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Automatycznie dołączaj nowe woluminy stałe
settings-vol-auto-removable = Automatycznie dołączaj nowe woluminy wymienne
settings-vol-detected = Wykryte woluminy
settings-vol-include = Dołącz do indeksu
settings-vol-include-only = Dołącz tylko (glob/regex)
settings-vol-enable-usn = Włącz dziennik USN
settings-vol-enable-fsevents = Włącz strumień FSEvents
settings-vol-enable-inotify = Włącz inotify (lub fanotify z podwyższonymi uprawnieniami)
settings-vol-buffer = Rozmiar bufora dziennika (KB)
settings-vol-allocation-delta = Delta alokacji (KB)
settings-vol-load-recent = Wczytaj ostatnie zmiany z dziennika przy starcie
settings-vol-monitor = Monitoruj zmiany
settings-vol-recreate-journal = Odtwórz dziennik
settings-vol-reset-stream = Zresetuj strumień FSEvents
settings-vol-upgrade-fanotify = Przejdź na fanotify (polkit)
settings-vol-remove = Usuń

# §8.13 Indexes → Folders.
settings-folders-watched = Obserwowane foldery
settings-folders-add = Dodaj…
settings-folders-rescan-now = Skanuj ponownie teraz
settings-folders-rescan-all = Skanuj ponownie wszystkie teraz
settings-folders-monitor = Próbuj monitorować zmiany
settings-folders-buffer = Rozmiar bufora
settings-folders-rescan-on-full = Skanuj ponownie przy pełnym buforze

# §8.14 Indexes → File Lists.
settings-flists-add = Dodaj…
settings-flists-monitor = Monitoruj zmiany
settings-flists-editor = Edytor list plików…
settings-flists-format = Format listy plików
settings-flists-format-text = Tekst (jedna ścieżka w wierszu)
settings-flists-format-json = JSON (z metadanymi)
settings-flists-format-srcb = Pakiet Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Wyklucz ukryte pliki i foldery
settings-exclude-system = Wyklucz pliki i foldery systemowe
settings-exclude-list-en = Włącz listę wykluczeń
settings-exclude-folders = Wyklucz foldery
settings-exclude-include-only-files = Dołącz tylko pliki (glob)
settings-exclude-files = Wyklucz pliki (glob)
settings-exclude-os-recommended = Zastosuj wykluczenia zalecane przez system
settings-exclude-by-class = Wyklucz według klasy rozszerzenia

# §8.16 Lenses → Filename.
settings-lf-trigram = Agresywność wstępnego filtru trygramów
settings-lf-suffix-mem = Budżet pamięci tablicy sufiksów
settings-lf-wildcard-limit = Limit rozwijania symboli wieloznacznych
settings-lf-regex-timeout = Limit czasu wyrażeń regularnych

# §8.17 Lenses → Content.
settings-lc-enable = Włącz soczewkę treści
settings-lc-time-budget = Budżet czasu na dokument
settings-lc-mem-ceiling = Limit pamięci na dokument
settings-lc-snippet-len = Długość fragmentu
settings-lc-stop-words = Język słów pomijanych
settings-lc-re-extract = Wyodrębnij ponownie przy zmianie ustawień
settings-lc-verify-blobs = Weryfikuj sumy kontrolne wyodrębnionego tekstu przy odczycie

# §8.18 Lenses → Audio.
settings-la-enable = Włącz soczewkę dźwięku
settings-la-lufs-ref = Standard odniesienia LUFS
settings-la-peak-compute = Oblicz szczyt przez
settings-la-silence-thresh = Próg ciszy
settings-la-re-extract-modify = Wyodrębnij ponownie przy zdarzeniu modyfikacji

# §8.19 Lenses → Similarity.
settings-ls-enable = Włącz soczewkę podobieństwa
settings-ls-sig-size = Rozmiar sygnatury MinHash (k)
settings-ls-bands = Pasma LSH
settings-ls-recall = Próg czułości
settings-ls-result-cap = Limit wyników

# §8.20 Lenses → Custom.
settings-custom-registry = Rejestr
settings-custom-trust = Zaufanie
settings-custom-refresh-hashes = Odśwież skróty

# §8.21-§8.22 Network.
settings-net-bind = Nasłuchuj pod adresem
settings-net-port = Nasłuchuj na porcie
settings-net-token-regen = Utwórz nowy token

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Automatyczna aktualizacja
settings-privacy-prerelease = Kanał przedpremierowy
settings-privacy-network-policy = Zasady połączeń sieciowych

# §8.24 Logs & Debug.
settings-logs-level = Poziom dziennika
settings-logs-location = Lokalizacja pliku dziennika
settings-logs-retention = Przechowywanie dzienników
settings-logs-debug-overlay = Pokaż nakładkę debugowania
settings-logs-open-folder = Otwórz folder dzienników
settings-logs-export-bundle = Eksportuj pakiet diagnostyczny

# §8.25 Backup, Export, Reset.
settings-backup-export = Eksportuj ustawienia
settings-backup-import = Importuj ustawienia
settings-backup-export-bookmarks = Eksportuj pakiet zakładek
settings-backup-import-bookmarks = Importuj pakiet zakładek
settings-backup-reset-all = Przywróć wszystkie ustawienia domyślne

# §8.26 Locale.
settings-locale-current = Bieżący język
settings-locale-rtl-preview = Podgląd RTL
settings-locale-date-format = Format daty
settings-locale-number-format = Format liczb

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Licencja
settings-about-credits = Podziękowania
settings-about-notices = Informacje o oprogramowaniu open-source

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Kreator pierwszego uruchomienia
wizard-step-of-total = Krok { $step } z { $total }
wizard-roots-hint = Dodaj foldery lub woluminy, które ma obserwować Freally Sourcerer. Możesz to później zmienić w ustawieniach Indeksów.
wizard-browse = Przeglądaj…
wizard-roots-placeholder = …lub wklej ścieżkę
wizard-roots-add = Dodaj
wizard-roots-remove = Usuń
wizard-roots-empty = Nie skonfigurowano jeszcze żadnych źródeł.
wizard-locale-hint = Freally Sourcerer jest dostępny w 18 językach. Możesz przełączyć później.
wizard-theme-hint = Systemowy podąża za ustawieniem wyglądu systemu operacyjnego.
wizard-back = Wstecz
wizard-next = Dalej

# Status bar polish.
statusbar-hotkey-hint = Skrót: { $hotkey }
statusbar-cycle-theme = Przełącz motyw
statusbar-indexed-suffix = zindeksowano

# Results / lenses.
lens-expand = Rozwiń soczewkę
lens-collapse = Zwiń soczewkę
lens-no-matches = Brak dopasowań w tej soczewce.

# Preview pane.
preview-header = Podgląd
preview-loading = Wczytywanie…
preview-select-file = Wybierz plik do podglądu.
preview-unavailable = Podgląd niedostępny

# Bookmarks.
bookmarks-label = ★ Zakładki
bookmarks-empty-hint = Brak zakładek. Naciśnij Ctrl+D, aby zapisać bieżące zapytanie.
bookmarks-organize-title = Organizuj zakładki
bookmarks-organize-empty = Brak zakładek.
bookmarks-rename = Zmień nazwę
bookmarks-close = Zamknij

# Settings tree extras.
settings-group-history = Historia
settings-group-privacy = Prywatność i aktualizacje
settings-group-logs = Dzienniki i debugowanie
settings-group-backup = Kopia zapasowa, eksport, reset
settings-tree-custom-lens = Niestandardowa
settings-unsaved-changes = niezapisane zmiany

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Zamknij
about-notices = Informacje o stronach trzecich

# Connect endpoint dialog.

# UI panel.
ui-hint = Motyw, integracja z zasobnikiem / paskiem menu, wyszukiwanie podczas pisania, gęstość wierszy. Bezpośrednia zgodność z voidtools-Everything oraz dodatki Freally Sourcerer oznaczone (+).
ui-section-theme = Motyw
ui-theme-system-default = Systemowy (domyślnie)
ui-section-tray = Zasobnik / pasek menu
ui-section-search-behavior = Zachowanie wyszukiwania
ui-section-result-rows = Wiersze wyników
ui-single-click-system-default = Ustawienia systemowe (domyślnie)
ui-single-click-always = Zawsze pojedyncze kliknięcie
ui-single-click-always-double = Zawsze podwójne kliknięcie
ui-underline-always = Zawsze
ui-underline-on-hover = Po najechaniu
ui-underline-never = Nigdy

# Home panel.
home-hint = Domyślne wartości wczytywane przy uruchomieniu aplikacji — każda lista rozwijana może pozostać przy „Użyj ostatniej wartości” lub przypiąć stałą wartość. Widoczność soczewek / limity wyników to dodatki Freally Sourcerer (+).
home-section-match = Domyślne dopasowanie
home-section-search-sort = Domyślne wyszukiwanie i sortowanie
home-search-placeholder = Domyślnie puste
home-section-index = Źródło indeksu
home-file-list-path = Ścieżka listy plików
home-https-endpoint = Adres URL punktu końcowego API HTTPS
home-endpoint-token = Token (pokazany odcisk palca)

# Backup panel.
backup-section-settings = Ustawienia (+)
backup-section-bookmarks = Zakładki + niestandardowe ekstraktory (+)
backup-section-reset = Reset
backup-toast-exported = Wyeksportowano ustawienia do { $path }
backup-toast-export-failed = Eksport nie powiódł się: { $error }
backup-toast-imported = Zaimportowano ustawienia
backup-toast-import-failed = Import nie powiódł się: { $error }
backup-toast-bookmarks-exported = Wyeksportowano zakładki
backup-toast-bookmarks-export-failed = Eksport zakładek nie powiódł się: { $error }
backup-toast-bookmarks-imported = Zaimportowano zakładki
backup-toast-bookmarks-import-failed = Import zakładek nie powiódł się: { $error }
backup-confirm-reset = Przywrócić wszystkie ustawienia domyślne? Tej operacji nie można cofnąć (okno pozostanie otwarte).
backup-confirm-import-commands = Ten plik ustawień dodaje polecenia niestandardowe, które mogą uruchamiać programy na tym komputerze: { $programs }. Zaimportować je?
backup-toast-reset = Zresetowano wszystkie ustawienia

# Keyboard panel.
keyboard-section-global = Skróty globalne
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Polecenia
keyboard-placeholder-command = identyfikator polecenia (np. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Historia wyszukiwania
history-section-run = Historia uruchomień
history-section-privacy = Prywatność (+)
history-record-filename = Zapisuj historię soczewki nazw plików
history-record-content = Zapisuj historię soczewki treści
history-record-audio = Zapisuj historię soczewki dźwięku
history-record-similarity = Zapisuj historię soczewki podobieństwa

# Locale panel.
locale-section-language = Język (+)
locale-section-time-date = Godzina / data (+)
locale-date-os = Domyślny systemu
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Niestandardowy
locale-date-custom-format = Niestandardowy format
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Liczby (+)
locale-number-os = Domyślny systemu
locale-number-custom = Niestandardowy
locale-thousands-sep = Separator tysięcy
locale-decimal-sep = Separator dziesiętny

# Folders panel.
folders-hint = Dodatkowe obserwowane foldery poza domyślnymi woluminami.
folders-list-title = Obserwowane foldery
folders-empty = Nie dodano jeszcze żadnych folderów.
folders-remove = Usuń
folders-section-title-dynamic = Ustawienia dla { $path }
folders-section-schedule = Harmonogram ponownego skanowania
folders-schedule-daily = Codziennie o HH:MM
folders-schedule-hours = Co N godzin
folders-schedule-minutes = Co N minut
folders-minutes = Minuty
folders-network-note = Folder na innym komputerze: nie ma dziennika zmian, który ten komputer mógłby czytać, więc jest skanowany ponownie według harmonogramu (co 30 minut, chyba że to zmienisz), nigdy nie jest obserwowany.
folders-schedule-never = Nigdy
folders-hour = Godzina
folders-minute = Minuta
folders-hours = Godziny
folders-id-label = Identyfikator folderu (tylko do odczytu)
folders-select-prompt = Wybierz folder, aby go skonfigurować.
folders-section-extras = Dodatki Freally Sourcerer (+)
folders-extras-note = Ponowne skanowanie po wznowieniu z uśpienia jest domyślnie włączone w tej kompilacji; przełącznik dołączy do kontrolek na poziomie folderu w pakiecie dopracowania w fazie 13.

# Volumes panel.
volumes-hint = Wieloplatformowy odpowiednik paneli NTFS / ReFS z voidtools-Everything. Automatycznie wykrywa NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Automatyczne dołączanie
volumes-list-title = Wykryte woluminy
volumes-detecting = Wykrywanie…
volumes-empty = Nie wykryto żadnych woluminów.
volumes-select-prompt = Wybierz wolumin, aby go skonfigurować.

# About panel polish.
about-section-version = Wersja (+)
about-section-license = Licencja (+)
about-license-text = Wolne oprogramowanie na licencji GNU AGPL, wersja 3. Licencja komercyjna jest dostępna na życzenie.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Podziękowania (+)
about-credits-inspired = Zainspirowane przez Everything firmy voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Repozytorium projektu

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Zawiera polecenia do pracy z Freally Sourcerer.
menu-file-new-window = Nowe okno wyszukiwania
menu-file-open-list = Otwórz listę plików…
menu-file-close-list = Zamknij listę plików
menu-file-close = Zamknij
menu-file-export-results = Eksportuj wyniki…
menu-file-exit = Zakończ

# Edit menu.
menu-edit-hint = Zawiera polecenia do edycji wyników wyszukiwania.
menu-edit-cut = Wytnij
menu-edit-copy = Kopiuj
menu-edit-paste = Wklej
menu-edit-copy-to-folder = Kopiuj do folderu…
menu-edit-move-to-folder = Przenieś do folderu…
menu-edit-select-all = Zaznacz wszystko
menu-edit-invert-selection = Odwróć zaznaczenie
menu-edit-delete = Usuń…
menu-edit-select-dupes = Zaznacz duplikaty
menu-edit-keep-oldest = Zachowaj najstarszy
menu-edit-keep-newest = Zachowaj najnowszy
menu-edit-keep-shortest = Zachowaj najkrótszą ścieżkę
delete-confirm-bin-one = Przenieść ten plik do Kosza?
delete-confirm-bin-many = Przenieść te pliki ({ $count }) do Kosza?
delete-confirm-trash-one = Przenieść ten plik do Kosza?
delete-confirm-trash-many = Przenieść te pliki ({ $count }) do Kosza?
menu-edit-advanced = Zaawansowane
menu-edit-copy-full-name = Kopiuj pełną nazwę
menu-edit-copy-path = Kopiuj ścieżkę
menu-edit-copy-filename = Kopiuj nazwę pliku
menu-edit-copy-as-json = Kopiuj jako JSON
menu-edit-copy-with-metadata = Kopiuj z metadanymi

# View menu.
menu-view-hint = Zawiera polecenia do manipulowania widokiem.
menu-view-filters = Filtry
menu-view-preview = Podgląd
menu-view-status-bar = Pasek stanu
menu-view-thumbs-xl = Bardzo duże miniatury
menu-view-thumbs-l = Duże miniatury
menu-view-thumbs-m = Średnie miniatury
menu-view-details = Szczegóły
menu-view-window-size = Rozmiar okna
menu-view-window-size-hint = Zawiera polecenia do dostosowywania rozmiaru okna.
menu-view-window-small = Małe
menu-view-window-medium = Średnie
menu-view-window-large = Duże
menu-view-window-auto = Dopasuj automatycznie
menu-view-zoom = Powiększenie
menu-view-zoom-hint = Zawiera polecenia do dostosowywania rozmiaru czcionki i ikon.
menu-view-zoom-in = Powiększ
menu-view-zoom-out = Pomniejsz
menu-view-zoom-reset = Resetuj
menu-view-sort-by = Sortuj według
menu-view-sort-by-hint = Zawiera polecenia do sortowania listy wyników.
menu-view-sort-name = Nazwa
menu-view-sort-path = Ścieżka
menu-view-sort-size = Rozmiar
menu-view-sort-ext = Rozszerzenie
menu-view-sort-type = Typ
menu-view-sort-modified = Data modyfikacji
menu-view-sort-attributes = Atrybuty
menu-view-sort-run-count = Liczba uruchomień
menu-view-sort-run-date = Data uruchomienia
menu-view-sort-length = Długość
menu-view-sort-similarity = Wynik podobieństwa
menu-view-sort-asc = Rosnąco
menu-view-sort-desc = Malejąco
menu-view-go-to = Przejdź do
menu-view-refresh = Odśwież
menu-view-theme = Motyw
menu-view-theme-hint = Przełączaj między motywem systemowym, jasnym lub ciemnym.
menu-view-lenses = Soczewki
menu-view-lenses-hint = Przełączaj widoczność każdej soczewki na liście wyników.
menu-view-on-top = Na wierzchu
menu-view-on-top-hint = Zawiera polecenia do utrzymywania tego okna na wierzchu innych okien.
menu-view-on-top-never = Nigdy
menu-view-on-top-always = Zawsze
menu-view-on-top-while-searching = Podczas wyszukiwania

# Search menu.
menu-search-hint = Zawiera przełączniki wyszukiwania.
menu-search-match-case = Uwzględniaj wielkość liter
menu-search-match-whole-word = Dopasuj całe słowo
menu-search-match-path = Dopasuj ścieżkę
menu-search-match-diacritics = Uwzględniaj znaki diakrytyczne
menu-search-enable-regex = Włącz wyrażenia regularne
menu-search-advanced = Wyszukiwanie zaawansowane…
menu-search-add-to-filters = Dodaj do filtrów…
menu-search-organize-filters = Organizuj filtry…
menu-search-filter-everything = Everything
menu-search-filter-archive = Skompresowane (archiwum)
menu-search-filter-folder = Folder
menu-search-filter-custom = Filtr niestandardowy…

# Bookmarks menu.
menu-bookmarks-hint = Zawiera polecenia do pracy z zakładkami.
menu-bookmarks-add = Dodaj do zakładek
menu-bookmarks-organize = Organizuj zakładki…

# Tools menu.
menu-tools-hint = Zawiera polecenia narzędzi.
menu-tools-connect = Połącz z innym Sourcererem…
menu-tools-disconnect = Rozłącz z innym Sourcererem
menu-tools-file-list-editor = Edytor list plików…
menu-tools-index-maintenance = Konserwacja indeksu
menu-tools-index-maintenance-hint = Narzędzia konserwacji indeksu.
menu-tools-verify-index = Zweryfikuj indeks…
menu-tools-compact-index = Kompaktuj indeks…
menu-tools-rebuild-index = Wymuś przebudowę indeksu…
menu-tools-custom-extractor = Menedżer niestandardowych ekstraktorów…
menu-tools-custom-extractor-hint = Zarządzaj niestandardowymi ekstraktorami w piaskownicy Wasm.
menu-tools-options = Opcje…

# Help menu.
menu-help-hint = Zawiera polecenia pomocy.
menu-help-help = Pomoc Freally Sourcerer
menu-help-search-syntax = Składnia wyszukiwania
menu-help-regex-syntax = Składnia wyrażeń regularnych
menu-help-audio-ref = Dokumentacja modyfikatorów dźwięku
menu-help-similarity-ref = Dokumentacja modyfikatorów podobieństwa
menu-help-cli-options = Opcje wiersza poleceń
menu-help-website = Witryna Freally Sourcerer
menu-help-check-updates = Sprawdź aktualizacje…
menu-help-sponsor = Sponsoruj / wesprzyj
menu-help-about = O programie Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Nazwa
column-path = Ścieżka
column-size = Rozmiar
column-modified = Zmodyfikowano
column-type = Typ
column-ext = Rozsz.
column-sort-by = Sortuj według { $name }
column-resize = Zmień szerokość kolumny { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Zachowanie
section-rendering = Renderowanie
section-status-bar = Pasek stanu
section-display-format = Format wyświetlania
section-loading-priority = Priorytet wczytywania
section-compatibility = Zgodność
section-storage = Przechowywanie
section-index-fields = Pola indeksu
section-maintenance = Konserwacja
section-logging = Rejestrowanie
section-tools = Narzędzia
section-privacy = Prywatność
section-auto-update = Automatyczna aktualizacja (+)
section-bind = Serwer
section-lens = Soczewka
section-budgets = Budżety
section-other = Inne
section-per-format-mode = Tryb na format
section-loudness = Głośność
section-tuning = Strojenie (+)
section-minhash-lsh = Parametry MinHash + LSH (+)
section-top-level = Najwyższy poziom
section-file-globs = Wzorce glob plików
section-file-list-settings = Ustawienia wybranej listy plików
section-editor-format = Edytor + format (E + +)
section-api-server = Połączone komputery
section-freally-extras = Dodatki Freally Sourcerer (+)
section-freally-additions = Rozszerzenia Freally Sourcerer (+)
section-freally-extensions = Rozszerzenia Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Użyj ostatniej wartości
opt-use-last-value-default = Użyj ostatniej wartości (domyślnie)
opt-low = Niski
opt-normal-default = Normalny (domyślnie)
opt-high = Wysoki
opt-disabled = Wyłączone
opt-off = Wył.
opt-on-battery = Przy zasilaniu z baterii
opt-always = Zawsze
opt-clamp-default = Przytnij (domyślnie)
opt-wrap = Zawijaj
opt-none = Brak
opt-strict-refuse = Ścisły (odrzucaj zapytania przy uszkodzeniu)
opt-lenient-warn = Łagodny (ostrzegaj, ale wykonuj zapytanie)
opt-system-default = Domyślny systemu
opt-drag-select = Zaznaczanie przeciągnięciem
opt-auto-binary = Auto (binarnie)
opt-auto-decimal = Auto (dziesiętnie)

# Unit suffixes shown next to number inputs.
unit-days = dni
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Zachłannie
opt-lazy-default = Leniwie (domyślnie)
opt-on = Wł.
opt-on-default = Wł. (domyślnie)
opt-all = Wszystkie
opt-weekly = Co tydzień
opt-monthly = Co miesiąc
opt-name-asc = Nazwa rosnąco
opt-name-desc = Nazwa malejąco
opt-size-asc = Rozmiar rosnąco
opt-size-desc = Rozmiar malejąco
opt-modified-asc = Data modyfikacji rosnąco
opt-modified-desc = Data modyfikacji malejąco
opt-compact = Kompaktowy
opt-comfortable = Komfortowy
opt-details = Szczegóły
opt-thumbnails = Miniatury
opt-local-db-default = Lokalna baza danych (domyślnie)
opt-file-list = Lista plików
opt-https-endpoint = Punkt końcowy API HTTPS
opt-right-default = Prawa (domyślnie)
opt-bottom = Dół
opt-or-and-default = OR > AND (domyślnie)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (domyślnie)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Film telewizyjny (-23)
opt-true-peak = Szczyt rzeczywisty (4× nadpróbkowanie, domyślnie)
opt-sample-peak = Szczyt próbki
opt-auto-per-doc = Auto (na dokument)
opt-log-error = Błąd
opt-log-warn = Ostrzeżenie
opt-log-info-default = Informacja (domyślnie)
opt-log-debug = Debugowanie
opt-log-trace = Śledzenie


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } kopii · { $bytes }
dupe-group-same-contents = Ta sama zawartość · { $size }
status-comparing-contents = Porównywanie zawartości: { $done } z { $total } plików
status-file-list = Lista plików: { $name }
status-file-list-truncated = Pokazano pierwsze 5000 pozycji
refine-label = W wynikach
refine-input-label = Zawęź bieżące wyniki
refine-placeholder = Wpisz, aby zawęzić, Enter aby dodać
refine-count = { $shown } z { $total }
refine-remove-chip = Usuń zawężenie { $term }
refine-clear = Wyczyść
refine-close = Zamknij pasek zawężania
menu-search-within-results = Szukaj w wynikach
ctx-menu-label = Akcje dla wyniku
ctx-open = Otwórz
ctx-reveal = Pokaż w menedżerze plików
ctx-view-hits = Pokaż trafienia w kontekście
ctx-open-with = Otwórz za pomocą
ctx-open-with-none = Brak zarejestrowanych aplikacji
ctx-loading = Wczytywanie…
ctx-copy-contents = Kopiuj zawartość
ctx-copy-as-file = Kopiuj jako plik
ctx-copy-path-list = Kopiuj listę ścieżek
ctx-quote-lines = Po jednej w wierszu
ctx-quote-quoted = W cudzysłowach
ctx-quote-space = Oddzielone spacjami
ctx-quote-escaped = Z escapowaniem powłoki
ctx-terminal-here = Otwórz terminal tutaj
ctx-delete = Usuń…
verb-failed = Niepowodzenie { $verb }: { $error }
hitviewer-title = Trafienia w { $name }
hitviewer-no-matches = Brak trafień
hitviewer-match-position = Trafienie { $current } z { $total }
hitviewer-prev = Poprzednie
hitviewer-next = Następne
hitviewer-loading = Wyodrębnianie…
hitviewer-extractor = Wyodrębnione przez { $id }
hitviewer-truncated = Dokument skrócony na potrzeby podglądu
hitviewer-keys = F3 dalej · Shift+F3 wstecz · Esc zamknij
close = Zamknij
toast-dismiss = Odrzuć
toast-file-list-opened = Otwarto { $name } — pozycji: { $count }
toast-file-list-open-failed = Nie udało się otworzyć listy plików: { $error }
toast-export-done = Wyeksportowano { $written } wyników jako { $format }
toast-export-lossy = Wyeksportowano { $written } z { $total } wyników jako { $format }
toast-export-failed = Eksport nie powiódł się: { $error }
toast-search-failed = Wyszukiwanie nie powiodło się: { $error }
toast-new-window-failed = Nie można otworzyć nowego okna wyszukiwania: { $error }
toast-settings-save-failed = Nie można zapisać ustawień: { $error }
toast-settings-reset-failed = Nie można przywrócić ustawień domyślnych: { $error }
toast-index-root-failed = Nie można dodać { $path } do indeksu: { $error }
report-button = Zgłoś
report-unavailable = Nie udało się otworzyć strony zgłoszenia.
report-crashed = Ostatnim razem Freally Sourcerer nieoczekiwanie przestał działać.
report-dismiss = Odrzuć
settings-privacy-reports = Zgłoszenia błędów są proponowane tylko wtedy, gdy w Freally Sourcerer wystąpi błąd lub awaria. „Zgłoś” otwiera stronę zgłoszenia w serwisie freallyproducts.com w Twojej przeglądarce i pokazuje dokładnie, co zawiera zgłoszenie: miejsce w aplikacji, w którym wystąpił błąd, wersję aplikacji i system operacyjny, a z każdej ścieżki pliku zostaje tylko nazwa pliku. Nic nie zostanie wysłane, dopóki sam nie wyślesz zgłoszenia z tej strony.
logs-crash-drills = Próby raportu awarii
logs-simulate-crash = Symuluj raport awarii
logs-force-crash = Wymuś awarię testową i zakończ
updates-check-now = Sprawdź aktualizacje teraz
updates-checking = Sprawdzanie…
updates-last-checked = Ostatnio sprawdzono
updates-never-checked = Nigdy
updates-current = Używasz najnowszego wydania ({ $current }).
updates-available = Dostępna jest wersja { $version }. Używasz { $current }.
updates-confirm-title = Zainstaluj aktualizację
updates-confirm-body = Freally Sourcerer { $version } jest dostępny.\n\nUżywasz { $current }. Czy zamknąć Freally Sourcerer i zainstalować nową wersję teraz?
updates-confirm-yes = Tak, zainstaluj
updates-confirm-no = Nie teraz
updates-installing = Pobieranie i instalowanie { $version }… Freally Sourcerer zostanie zamknięty.
updates-failed = Aktualizacja nie powiodła się: { $error }
updates-notes-heading = Co nowego
toast-copied-paths = Skopiowano { $count } ścieżek
toast-copied-contents = Skopiowano zawartość { $name }
toast-copied-files = Skopiowano { $count } plików
settings-node-custom-commands = Polecenia niestandardowe
settings-custom-commands-hint = Polecenia dodane tutaj pojawiają się w menu kontekstowym wyników. Użyj { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } i { "{" }ext{ "}" } w argumentach.
settings-custom-commands-empty = Brak poleceń niestandardowych.
settings-custom-commands-unnamed = Polecenie bez nazwy
settings-custom-commands-name = Nazwa
settings-custom-commands-program = Program
settings-custom-commands-args = Argumenty
settings-custom-commands-extensions = Tylko dla rozszerzeń
settings-custom-commands-add = Dodaj polecenie
did-you-mean-label = Czy chodziło o
menu-search-match-phonetic = Dopasuj fonetykę CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Kondycja indeksu…
health-title = Kondycja indeksu
health-loading = Odczytywanie kondycji indeksu…
health-all-good = Wszystkie obserwowane lokalizacje są aktualne.
health-no-watched-roots = Żaden folder nie jest jeszcze indeksowany.
health-col-volume = Lokalizacja
health-col-status = Stan
health-col-lag = Opóźnienie
health-col-last-event = Ostatnia zmiana
health-col-applied = Zastosowane
health-col-dropped = Utracone
health-col-queue = Kolejka
health-status-live = Na żywo
health-status-scan-only = Tylko skanowanie
health-lag-value = { $last } ms (szczyt { $max } ms)
health-no-events-yet = Brak zmian
health-never = Nigdy
health-ago = { $secs } s temu
health-legend = Opóźnienie to czas od zmiany na dysku do jej pojawienia się w wynikach. „Zastosowane” liczy zaindeksowane zdarzenia, scalone zdarzenia w nawiasach.
health-extraction-untracked = Zaległości w wydobywaniu treści nie są jeszcze śledzone.
health-extraction-backlog = Zaległości w wydobywaniu treści: { $count }
health-fix-rebuild = Odbuduj indeks
health-advice-journal-stream-reset = System operacyjny odrzucił strumień zmian na { $root }. Zmiany z tego okresu nie ma w indeksie — odbudowa je przywróci.
health-advice-events-dropped = { $count } zmian na { $root } napłynęło szybciej, niż można je było zaindeksować, i zostało utraconych. Odbudowa je przywróci.
health-advice-not-monitoring = Zmiany na { $root } nie są śledzone, więc wyniki aktualizują się dopiero po ponownym skanowaniu.
health-advice-high-lag = Zmiany na { $root } pojawiają się w wynikach nawet po { $count } ms.
health-advice-queue-saturated = Kolejka zmian dla { $root } jest prawie pełna ({ $count } oczekuje); zmiany mogą zacząć być tracone.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = offline — { $name }
results-similarity-score = podobieństwo { $score }
results-offline-badge-title = Dysk z tym plikiem nie jest podłączony. Wpis pochodzi z katalogu tego urządzenia zapisanego przez Freally Sourcerer.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Cofnij
menu-edit-redo = Ponów
menu-edit-bulk-rename = Zmień nazwę…
rename-title = Zmień nazwę { $count } zaznaczonych
rename-find = Znajdź
rename-replace = Zamień na
rename-use-regex = Wyrażenie regularne
rename-ignore-case = Ignoruj wielkość liter
rename-part = Zastosuj do
rename-part-stem = Nazwa bez rozszerzenia
rename-part-full = Cała nazwa pliku
rename-case = Wielkość liter
rename-case-none = Bez zmian
rename-case-lower = małe litery
rename-case-upper = WIELKIE LITERY
rename-case-title = Pierwsze Litery Wielkie
rename-counter-start = Licznik od
rename-hint = Użyj { "{" }n{ "}" } dla licznika, { "{" }n:03{ "}" } aby go uzupełnić. Przy wyrażeniach regularnych $1 wstawia grupę.
rename-col-before = Przed
rename-col-after = Po
rename-col-status = Stan
rename-status-ok = Zostanie zmieniona
rename-status-unchanged = Bez zmian
rename-status-invalid = Nieprawidłowa nazwa
rename-status-collision = Dwa pliki miałyby tę samą nazwę
rename-status-exists = Plik o tej nazwie już istnieje
rename-invalid-empty = Nazwa byłaby pusta
rename-invalid-path-separator = Nazwa nie może zawierać separatora folderów
rename-invalid-dot-name = Nazwa nie może być . ani ..
rename-invalid-forbidden-character = Nazwa zawiera niedozwolony znak
rename-invalid-reserved-name = Nazwa jest zarezerwowana przez system
rename-invalid-bad-pattern = Wzorzec wyszukiwania jest nieprawidłowy
rename-summary = Zostanie zmieniona nazwa { $count } plików.
rename-blocked = Popraw zaznaczone wiersze przed zmianą nazw. Do tego czasu nic nie zostanie zmienione.
rename-apply = Zmień nazwę
rename-toast-done = Zmieniono nazwy { $count } plików
rename-nothing-selected = Najpierw zaznacz wyniki.
ops-toast-undone = Cofnięto — przywrócono { $count } plików
ops-toast-redone = Ponowiono — ponownie zmieniono nazwy { $count } plików
about-portable-on = Tryb przenośny jest włączony
about-portable-hint = Indeks, ustawienia i zakładki pozostają w tym folderze. Nic nie jest zapisywane na tym komputerze.
settings-results-natural-sort = Sortowanie naturalne (file2 przed file10)
menu-search-ignore-punctuation = Ignoruj interpunkcję
menu-search-ignore-whitespace = Ignoruj spacje
regex-builder-title = Kreator wyrażeń regularnych
regex-builder-placeholder = Wpisz wzorzec, np. ^raport-\d+
regex-builder-match-count = Pasuje { $matched } z { $total } pokazanych nazw
regex-builder-no-results = Najpierw wyszukaj — kreator testuje wzorzec na nazwach widocznych na ekranie.
regex-builder-cheatsheet = Ściągawka
regex-builder-flavor-note = Składnia Rusta. Bez wstecznych odwołań i bez lookaround — silnik wyszukiwania ich nie obsługuje.
regex-builder-use = Użyj tego wzorca
regex-cheat-any = Dowolny pojedynczy znak
regex-cheat-classes = Cyfra, znak słowa, biały znak
regex-cheat-set = Jeden ze zbioru albo żaden ze zbioru
regex-cheat-repeat = Zero lub więcej, jeden lub więcej, opcjonalny
regex-cheat-count = Dokładnie, co najmniej albo zakres
regex-cheat-anchor = Początek i koniec nazwy
regex-cheat-alt = Jedno albo drugie
regex-cheat-inline-flag = Od tego miejsca ignoruj wielkość liter
regex-cheat-noncapturing = Grupuj bez przechwytywania
regex-cheat-escape = Znak specjalny jako zwykły
quicklook-title = Szybki podgląd
quicklook-position = { $at } z { $total }
quicklook-hint = Strzałki przechodzą między wynikami · Spacja lub Esc zamyka
quicklook-open-native = Otwórz w Szybkim podglądzie macOS
menu-view-sidebar = Panel boczny
sidebar-title = Panel boczny
sidebar-bookmarks = Zakładki
sidebar-filters = Filtry
sidebar-volumes = Woluminy
sidebar-recent = Ostatnie wyszukiwania
sidebar-no-bookmarks = Brak zakładek
sidebar-no-volumes = Brak zindeksowanych woluminów
sidebar-no-recent = Jeszcze nic
sidebar-clear-recent = Wyczyść
menu-tools-permission-health = Stan uprawnień…
permissions-title = Stan uprawnień
permissions-all-clear = Wszystko, co miało zostać zindeksowane, dało się odczytać.
permissions-summary = Nie udało się odczytać { $denied } folderów z powodu odmowy dostępu, a { $other } nie powiodło się z innych przyczyn. Znajdujące się w nich pliki nie są w indeksie i nie pojawią się w wynikach.
permissions-truncated = Policzono jeszcze { $dropped }, ale ich nie wypisano.
permissions-how-to-fix = Jak to naprawić
permissions-by-volume = Gdzie
permissions-group-counts = { $denied } odmów · { $other } innych
permissions-macos-granted = Freally Sourcerer ma już pełny dostęp do dysku. Poniższe foldery chroni coś innego — sprawdź ich właściciela i uprawnienia.
permissions-macos-steps = macOS chroni te foldery, dopóki nie przyznasz pełnego dostępu do dysku. Otwórz Prywatność i bezpieczeństwo → Pełny dostęp do dysku, włącz Freally Sourcerer, zamknij i uruchom Freally Sourcerer ponownie, a potem przeskanuj jeszcze raz.
permissions-macos-open-settings = Otwórz ustawienia pełnego dostępu do dysku
permissions-macos-undetermined = Freally Sourcerer nie ustalił, czy pełny dostęp do dysku już przyznano, więc przyczyna może być inna.
permissions-linux-steps = Twój użytkownik nie może odczytać tych ścieżek. Sprawdź właściciela i tryb folderu albo zamontuj system plików z uprawnieniami, przez które Twoje konto może przejść. Indeksowanie ścieżek systemowych może wymagać uruchomienia demona z podwyższonymi uprawnieniami.
permissions-windows-steps = Reguła dostępu systemu Windows odmawia Twojemu kontu. Otwórz Właściwości → Zabezpieczenia folderu, aby zobaczyć regułę, albo uruchom usługę indeksowania jako użytkownik, który może go odczytać.
permissions-generic-steps = System operacyjny odmówił odczytu tych ścieżek. Sprawdź ich uprawnienia.
status-paths-skipped = pominięto folderów: { $count }
media-open-externally = Otwórz w odtwarzaczu systemowym
media-play-pause = Odtwórz lub wstrzymaj
media-seek = Przewiń
media-loop = Zapętl
media-volume = Głośność

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — soczewka właściwości. Nazwy właściwości pochodzą z klucza rejestru i nie są tłumaczone.
lens-property = Właściwości
settings-lp-blurb = Czyta nagłówki plików — wymiary obrazu, EXIF, autorów dokumentów, architekturę plików binarnych — przy pierwszym zapytaniu, które o nie pyta, i zapamiętuje odpowiedź do czasu zmiany pliku.
settings-lp-enable = Włącz soczewkę właściwości
settings-lp-budget = Limit czasu ekstrakcji na plik
section-lp-groups = Grupy właściwości
section-lp-columns = Kolumny
settings-lp-auto-layouts = Automatycznie zmieniaj kolumny po wybraniu jednego typu
section-lp-sqlite = Bazy SQLite
settings-lp-sqlite-blurb = Nazwy tabel i kolumn są indeksowane zawsze. Zawartość wierszy — tylko po włączeniu tej opcji: baza w folderze pobierania to czyjeś dane aplikacji.
settings-lp-sqlite-rows = Indeksuj pierwsze wiersze kolumn tekstowych
column-add = Dodaj kolumnę
column-remove = Usuń kolumnę { $name }
stats-title = Statystyki wyników
stats-open-hint = Pokaż statystyki tych wyników
stats-loading = Podsumowywanie…
stats-failed = Nie udało się podsumować tych wyników: { $error }
stats-truncated = Policzono pierwsze 200 000 dopasowań; każda liczba poniżej to wartość minimalna.
stats-files = Pliki
stats-folders = Foldery
stats-total-bytes = Łączny rozmiar
stats-dupe-groups = Grupy duplikatów
stats-dupe-freed = Zwolnione po zachowaniu jednego z każdej
stats-extremes = Skrajne wartości
stats-largest = Największy
stats-oldest = Najstarszy
stats-newest = Najnowszy
stats-by-kind = Według rodzaju
stats-by-extension = Według rozszerzenia
yes = Tak
no = Nie

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Szerokość
property-height = Wysokość
property-dimensions = Wymiary
property-aspect-ratio = Proporcje
property-orientation = Orientacja
property-megapixels = Megapiksele
property-bit-depth = Głębia bitowa
property-color-space = Przestrzeń barw
property-has-alpha = Z przezroczystością
property-animated = Animowany
property-frame-count = Liczba klatek
property-progressive = Progresywny
property-icc-profile = Profil ICC
property-date-taken = Data wykonania
property-camera-make = Producent aparatu
property-camera-model = Model aparatu
property-iso = ISO
property-aperture = Przysłona
property-focal-length = Ogniskowa
property-flash = Lampa błyskowa
property-has-gps = Z GPS
property-video-codec = Kodek wideo
property-container = Kontener
property-duration = Czas trwania
property-resolution = Rozdzielczość
property-framerate = Liczba klatek na sekundę
property-video-bitrate = Szybkość transmisji wideo
property-audio-tracks = Ścieżki dźwiękowe
property-subtitle-tracks = Ścieżki napisów
property-author = Autor
property-title = Tytuł
property-subject = Temat
property-keywords = Słowa kluczowe
property-page-count = Liczba stron
property-word-count = Liczba słów
property-created-with = Utworzono w
property-binary-type = Typ pliku binarnego
property-product-name = Nazwa produktu
property-company = Firma
property-file-version = Wersja pliku
property-product-version = Wersja produktu
property-signature = Podpis
property-publisher = Wydawca
property-package-name = Nazwa pakietu
property-package-version = Wersja pakietu
property-package-arch = Architektura pakietu
property-package-vendor = Dostawca pakietu
property-package-format = Format pakietu
property-bundle-id = Identyfikator pakietu
property-link-target = Cel skrótu
property-link-args = Argumenty skrótu
property-link-type = Typ skrótu
property-broken-link = Uszkodzony skrót
property-entry-count = Liczba wpisów
property-compression-ratio = Współczynnik kompresji
property-encrypted-archive = Archiwum zaszyfrowane
property-multi-volume = Wieloczęściowe
property-uncompressed-size = Rozmiar po rozpakowaniu
property-font-family = Rodzina czcionki
property-font-style = Styl czcionki
property-font-weight = Grubość czcionki
property-glyph-count = Liczba glifów
property-font-scripts = Pisma
property-font-embedding = Osadzanie
property-from = Od
property-mail-to = Do
property-mail-date = Data wysłania
property-attachment-count = Liczba załączników
property-message-count = Liczba wiadomości
property-table-count = Liczba tabel
property-table-names = Nazwy tabel
property-column-names = Nazwy kolumn
property-row-count = Liczba wierszy
property-artist = Wykonawca
property-album-artist = Wykonawca albumu
property-album = Album
property-genre = Gatunek
property-year = Rok
property-track = Nr utworu
property-composer = Kompozytor
property-loop = Pętla
property-root-note = Dźwięk podstawowy
property-tempo = Tempo
property-beats = Uderzenia

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Umowa licencyjna użytkownika końcowego
eula-version = Wersja { $version }
eula-intro = Zapoznaj się z poniższą umową. Musisz ją zaakceptować przed użyciem Freally Sourcerer.
eula-scroll-hint = Przewiń do końca, aby włączyć „Zgadzam się".
eula-thanks = Dziękujemy za przeczytanie.
eula-agree = Zgadzam się
eula-decline = Odrzuć i zakończ
eula-error = Nie udało się zapisać akceptacji: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimalizuj
titlebar-maximize = Maksymalizuj
titlebar-restore = Przywróć w dół
titlebar-close = Zamknij

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Podgląd: { $name }
peek-play = Odtwórz

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tagi…
ctx-note = Notatka…
ctx-add-to-collection = Dodaj do kolekcji
ctx-new-collection = Nowa kolekcja…
ctx-remove-from-collection = Usuń z kolekcji
tags-title-one = Tagi pliku { $name }
tags-title-many = Tagi { $count } plików
tags-none = Brak tagów.
tags-remove = Usuń { $tag }
tags-keep = Zachowaj { $tag }
tags-add-label = Dodaj tagi
tags-add-placeholder = praca, pilne
tags-hint = Oddziel tagi przecinkami. Tagi są przechowywane obok indeksu, nigdy w pliku.
note-title = Notatka do { $name }
note-label = Notatka
note-hint = Pusta notatka usuwa notatkę.
collection-new-title = Nowa kolekcja
collection-rename-title = Zmień nazwę { $name }
collection-name-label = Nazwa
collection-name-quote = Nazwa nie może zawierać cudzysłowu.
collection-delete-confirm = Usunąć kolekcję { $name }? Jej pliki zostaną na miejscu.
sidebar-collections = Kolekcje
sidebar-no-collections = Jeszcze żadnej: kliknij wynik prawym przyciskiem i wybierz Dodaj do kolekcji.
sidebar-collection-rename = Zmień nazwę { $name }
sidebar-collection-delete = Usuń { $name }
annotation-failed = Nie zapisano: { $error }
toast-tags-saved-one = Zapisano tagi
toast-tags-saved-many = Zapisano tagi { $count } plików
toast-note-saved = Zapisano notatkę
toast-note-removed = Usunięto notatkę
toast-added-to-collection = Dodano { $count } do { $name }
toast-removed-from-collection = Usunięto { $count } z { $name }
toast-collection-renamed = Nowa nazwa: { $name }
toast-collection-deleted = Usunięto { $name }

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Organizuj makra…
macros-title = Makra
macros-hint = Makro zastępuje wyszukiwanie: nadaj mu tu nazwę, a potem wpisz ją z dwukropkiem w wyszukiwaniu, np. work:. Wpisz $1$ w jego wyszukiwaniu, by przyjmowało jedną wartość, np. by:lovelace.
macros-empty = Brak makr.
macros-name = Nazwa
macros-add = Dodaj
macros-save = Zapisz
macros-edit = Edytuj
macros-refused = Nie zapisano: { $reason }
macros-query = Szukaj

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Zapisz migawkę…
menu-search-snapshots = Migawki…
snapshots-title = Migawki
snapshots-save-label = Zapisz wyszukiwanie z ekranu jako
snapshots-save = Zapisz migawkę
snapshots-empty = Brak migawek.
snapshots-meta = Pliki: { $count } · wykonana { $date }
snapshots-compare = Porównaj z obecnym stanem
snapshots-since = Od „{ $name }”
snapshots-added = Dodane: { $count }
snapshots-gone = Usunięte: { $count }
snapshots-changed = Zmienione: { $count }
snapshots-unchanged = Od tego czasu nic się nie zmieniło.
snapshots-refused = Nie wykonano: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Monitoruj to wyszukiwanie…
monitors-title = Monitory
monitors-add-label = Monitoruj wyszukiwanie z ekranu jako
monitors-add = Monitoruj
monitors-empty = Brak monitorów.
monitors-new-count = Nowe: { $count }
monitors-paused = Wstrzymany, gdy tryb prywatny jest włączony
monitors-open = Otwórz
monitors-opened = Nowe od ostatniego razu: { $count }
monitors-none-new = Nic nowego od ostatniego razu.
monitors-refused = Nie wykonano: { $reason }
monitors-toast = { $name }: nowe { $count }
sidebar-monitors = Monitory
sidebar-no-monitors = Brak monitorów

## Build 9 (TASK-053): file hashes
checksum-ask = Znalezienie tej sumy kontrolnej wymaga odczytu plików: { $files } ({ $size }). Odczytać je teraz?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Szukaj
tui-hint = ↑↓ przesuń · Tab następna soczewka · Enter wypisz ścieżkę · Esc wyjdź
tui-type-to-search = Pisz, aby wyszukać
tui-searching = Wyszukiwanie…
tui-no-matches = Brak wyników
tui-error = Indekser nie odpowiedział: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Katalogi
catalogues-hint = Każdy dysk zindeksowany przez Sourcerera, podłączony czy nie. Pliki odłączonego dysku nadal da się znaleźć; zmień nazwę katalogu, by odróżnić dyski, albo zapomnij ten, którego już nie podłączysz.
catalogues-empty = Nie zindeksowano jeszcze żadnego dysku.
catalogues-online = Podłączony
catalogues-offline = Niepodłączony
catalogues-name = Nazwa
catalogues-rename = Zmień nazwę
catalogues-mount = Zamontowany w
catalogues-last-seen = Ostatnio widziany
catalogues-holds = Zawiera
catalogues-totals = Pliki: { $files } · { $size }
catalogues-forget = Zapomnij…
catalogues-forget-plugged-in = Podłączonego dysku nie można zapomnieć.
catalogues-forget-confirm = Zapomnieć „{ $name }”? Jego pliki opuszczą indeks Sourcerera (pliki: { $files }, { $size }); plików na dysku nic nie dotknie. Podłączony ponownie zostanie zindeksowany od nowa.
catalogues-forgotten = Zapomniano „{ $name }” (pliki: { $files }).
catalogues-failed = Nie udało się zmienić katalogów: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Dostępność
a11y-hint = Kolory niosące znaczenie są przemalowywane dla wybranego trybu; każde znaczenie ma też słowo lub znak.
a11y-color-vision = Widzenie barw
a11y-color-vision-none = Standardowe
a11y-color-vision-red-green = Czerwono-zielone
a11y-color-vision-blue-yellow = Niebiesko-żółte
a11y-color-vision-mono = Monochromatyczne
a11y-contrast = Kontrast
a11y-contrast-system = Jak w systemie
a11y-contrast-normal = Normalny
a11y-contrast-high = Wysoki
a11y-motion = Ruch
a11y-motion-system = Jak w systemie
a11y-motion-on = Ograniczony
a11y-motion-off = Pełny
a11y-text-size = Rozmiar tekstu

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Pozwól innym swoim komputerom w tej samej sieci domowej przeszukiwać indeks tego komputera. Widzą nazwy plików i folderów, ich położenie, rozmiar i datę, nigdy zawartości pliku. Wejdzie tylko komputer z prywatnym adresem sieciowym, który ma token. Nic nie nasłuchuje, dopóki tego nie włączysz, i nic nie jest ogłaszane w sieci.
lan-enable = Pozwól innym komputerom przeszukiwać ten
lan-listening = Nasłuchuje pod { $address }.
lan-not-listening = Nie nasłuchuje: { $error }
lan-off = Wyłączone: nic nie nasłuchuje.
lan-started = Inne komputery mogą teraz przeszukiwać ten.
lan-fingerprint = Certyfikat tego komputera (inny komputer pokaże ten sam przy pierwszym połączeniu):
lan-token-section = Token
lan-token-once = Token, pokazany tylko ten jeden raz. Skopiuj go na drugi komputer:
lan-token-copy = Kopiuj token
lan-token-copied = Skopiowano token.
lan-token-kept = Token jest ustawiony. Pokazuje się tylko przy tworzeniu: utwórz nowy, jeśli znów go potrzebujesz (stary przestanie wtedy działać).
lan-token-none = Token powstanie przy pierwszym włączeniu.
lan-token-made = Utworzono nowy token; stary już nie działa.
lan-failed = Niepowodzenie: { $error }
lan-remotes-intro = Komputery, z którymi ten się łączył, i certyfikat, który każdy pokazał za pierwszym razem. Zapomnij któryś, aby połączyć się od nowa, gdy utworzy nowy certyfikat.
lan-remotes-none = Jeszcze żadnego. Narzędzia › Połącz z innym Sourcererem… łączy z jednym.
lan-remotes-forget = Zapomnij
lan-remotes-forget-named = Zapomnij { $name }
lan-remotes-searched = teraz przeszukiwany
connect-title = Połącz z innym Sourcererem
connect-address = Adres:
connect-token = Token:
connect-hint = Adres drugiego komputera w sieci domowej, np. 192.168.1.20 (dodaj :port, jeśli to nie 7437), i token pokazany w jego Opcje › Przeszukiwanie z innego komputera. Zostaw token pusty dla komputera, z którym już się łączyłeś.
connect-go = Połącz
connect-trust-question = Odpowiedział ten certyfikat. Porównaj go z tym w Opcje › Przeszukiwanie z innego komputera na tamtym komputerze i połącz tylko wtedy, gdy są zgodne:
connect-trust = Są zgodne: połącz
connect-connected = Teraz przeszukiwany jest { $name }.
connect-error-address = To nie jest adres.
connect-error-unreachable = Nie udało się połączyć: { $error }
connect-error-changed = Jego certyfikat zmienił się od ostatniego połączenia. Jeśli tamten komputer utworzył nowy, zapomnij go w Opcje › Inne komputery, a potem połącz ponownie.
connect-error-token = Token został odrzucony.
connect-error-tries = Za dużo błędnych tokenów: spróbuj ponownie za minutę.
connect-error-not-connected = Brak połączenia z innym komputerem.
connect-error-refused = Odmowa: { $error }
results-remote-badge = na { $name }
results-remote-badge-title = Znaleziono na innym komputerze: otwiera się tam, nie tutaj
remote-open-there = { $name } jest na { $pc }: otwórz go na tamtym komputerze.
