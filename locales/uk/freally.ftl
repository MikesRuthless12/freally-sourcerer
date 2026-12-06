# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Один пошук. Усі джерела. Усі ОС.
window-title = Freally Sourcerer
search-placeholder = Пошук…
about-version = Версія { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Готово
status-indexed = Проіндексовано ({ $count } файлів)
status-indexing = Індексування… { $done }/{ $total }
status-paused = Призупинено
status-error = Помилка
status-result-count-one = { $count } результат
status-result-count-many = { $count } результатів
status-selection = · вибрано { $count }
status-selection-size = Вибрано: { $size }
status-query-timing = Запит: { $ms } мс
status-endpoint-local = Локальна БД
status-endpoint-remote = Пошук на { $name }

menu-file = Файл
menu-edit = Редагування
menu-view = Вигляд
menu-search = Пошук
menu-bookmarks = Закладки
menu-tools = Інструменти
menu-help = Довідка

theme-system = Системна
theme-light = Світла
theme-dark = Темна

lens-filename = Ім’я файлу
lens-content = Вміст
lens-audio = Аудіо
lens-similarity = Подібність
lens-similarity-section = Можливо, ви шукаєте

parse-error-empty = Введіть запит, щоб почати.
parse-error-unknown = Нерозпізнаний синтаксис поблизу.

action-open = Відкрити
action-reveal = Показати в теці
action-copy-path = Копіювати шлях
action-copy-name = Копіювати ім’я
action-delete = Видалити

quick-filter-audio = Аудіо
quick-filter-video = Відео
quick-filter-image = Зображення
quick-filter-document = Документ
quick-filter-executable = Виконуваний
quick-filter-archive = Архів

wizard-title = Ласкаво просимо до Freally Sourcerer
wizard-step-roots = Виберіть, що індексувати
wizard-step-hotkey = Виберіть глобальну гарячу клавішу
wizard-step-locale = Виберіть мову
wizard-step-theme = Виберіть тему
wizard-finish = Завершити

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Параметри
settings-search-placeholder = Пошук параметрів…
settings-restore-defaults = Відновити типові
settings-ok = OK
settings-cancel = Скасувати
settings-apply = Застосувати

# Tree nav groups (PRD §8.1.1).
settings-group-general = Загальні
settings-group-indexes = Індекси
settings-group-lenses = Лінзи
settings-group-network = Мережа

# Tree nav leaves.
settings-node-ui = Інтерфейс
settings-node-home = Початок
settings-node-search = Пошук
settings-node-results = Результати
settings-node-view = Вигляд
settings-node-context-menu = Контекстне меню
settings-node-fonts-colors = Шрифти й кольори
settings-node-keyboard = Клавіатура
settings-node-history = Історія
settings-node-indexes-top = (верхній рівень)
settings-node-volumes = Томи
settings-node-folders = Теки
settings-node-file-lists = Списки файлів
settings-node-exclude = Виключення
settings-node-https-server = Пошук з іншого ПК
settings-node-etp-api = Інші ПК
settings-node-privacy = Конфіденційність і оновлення
settings-node-logs = Журнали й налагодження
settings-node-backup = Резервне копіювання, експорт, скидання
settings-node-locale = Локаль
settings-node-about = Про програму

# §8.2 General → UI.
settings-ui-theme = Тема
settings-ui-run-bg = Працювати у фоні
settings-ui-run-bg-hint = Закриття вікна залишає Sourcerer працювати в області сповіщень (щоб повернутися, потрібен його значок); Файл › Вийти завершує його.
settings-ui-show-tray = Показувати значок у лотку / рядку меню
settings-ui-single-click-tray = Одинарний клік у лотку / рядку меню
settings-ui-new-window-from-tray = Відкривати нове вікно зі значка в лотку
tray-show = Показати Freally Sourcerer
settings-ui-new-window-on-launch = Відкривати нове вікно під час запуску Freally Sourcerer
settings-ui-search-as-you-type = Пошук під час набору
settings-ui-select-on-mouse-click = Вибирати пошук кліком миші
settings-ui-focus-on-activate = Фокус на пошуку при активації
settings-ui-full-row-select = Вибір цілого рядка
settings-ui-single-click-open = Відкриття одинарним кліком
settings-ui-underline-titles = Підкреслювати підписи значків
settings-ui-row-density = Щільність результатів
settings-ui-row-density-compact = Компактна (32 пікс)
settings-ui-row-density-comfortable = Комфортна (44 пікс)
settings-ui-show-timing-badges = Показувати значки часу для кожної лінзи
settings-ui-anim-crossfade = Анімований перехід між темами

# §8.3 General → Home.
settings-home-match-case = Враховувати регістр
settings-home-match-whole-word = Слово цілком
settings-home-match-path = Збіг за шляхом
settings-home-match-diacritics = Враховувати діакритику
settings-home-match-regex = Збіг за регулярним виразом
settings-home-search = Пошук (власний типовий запит)
settings-home-filter = Фільтр
settings-home-sort = Сортування
settings-home-view = Вигляд
settings-home-index = Індекс
settings-home-default-lens-visibility = Типова видимість лінз
settings-home-default-lens-result-limits = Типові обмеження результатів лінз

# §8.4 General → Search.
settings-search-fast-ascii = Швидкий пошук ASCII
settings-search-mp-sep = Збіг за шляхом, коли запит містить роздільник шляху
settings-search-mw-fn = Збіг за повним ім’ям файлу під час використання шаблонів
settings-search-lit-ops = Дозволити літеральні оператори
settings-search-paren = Дозволити групування круглими дужками
settings-search-env = Розгортати змінні середовища
settings-search-fwd-slash = Замінювати прямі скісні риски зворотними
settings-search-precedence = Пріоритет операторів
settings-search-strict-everything = Строгий режим синтаксису Everything
settings-search-auto-regex = Автовиявлення регулярних виразів
settings-search-mod-comp = Доповнення модифікаторів
settings-search-parse-tree = Показувати дерево розбору при наведенні

# §8.5 General → Results.
settings-results-hide-empty = Приховувати результати за порожнього пошуку
settings-results-clear-on-search = Скидати вибір під час пошуку
settings-results-close-on-execute = Закривати вікно після виконання
settings-results-dbl-path = Відкривати шлях подвійним кліком у стовпці шляху
settings-results-auto-scroll = Автоматично прокручувати вигляд
settings-results-dquote-copy = Копіювати в подвійних лапках як шлях
settings-results-no-ext-rename = Не виділяти розширення під час перейменування
settings-results-sort-date-desc = Спершу сортувати за датою за спаданням
settings-results-sort-size-desc = Спершу сортувати за розміром за спаданням
settings-results-list-focus = Фокус списку результатів
settings-results-icon-prio = Пріоритет завантаження значків
settings-results-thumb-prio = Пріоритет завантаження мініатюр
settings-results-ext-prio = Пріоритет завантаження розширеної інформації
settings-results-group-by-lens = Групувати результати за лінзами
settings-results-snippet-inline = Показувати фрагмент попереднього перегляду в рядку

# §8.6 General → View.
settings-view-double-buffer = Подвійна буферизація
settings-view-alt-rows = Чергувати колір рядків
settings-view-row-mouseover = Підсвічувати рядок під курсором
settings-view-highlight-terms = Підсвічувати знайдені терміни
settings-view-status-show-selected = Показувати вибраний елемент у рядку стану
settings-view-rc-with-sel = Показувати кількість результатів разом із кількістю вибраних
settings-view-status-show-size = Показувати розмір у рядку стану
settings-view-tooltips = Показувати підказки
settings-view-update-on-scroll = Оновлювати показ одразу після прокручування
settings-view-size-format = Формат розміру
settings-view-selection-rect = Прямокутник виділення
settings-view-audio-badges = Показувати значки LUFS / кодека / тривалості в аудіорядках
settings-view-similarity-score = Показувати оцінку подібності в рядках подібності
settings-view-preview-pane = Панель попереднього перегляду
settings-view-hover-preview = Показувати попередній перегляд під курсором
settings-view-hover-delay = Попередній перегляд під курсором відкривається через
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } с
settings-view-hover-sound = Попередній перегляд під курсором відтворює звук

# §8.7 General → Context Menu.
settings-context-menu-visibility = Видимість
settings-context-menu-show = Показувати
settings-context-menu-shift = Показувати лише при утриманні Shift
settings-context-menu-hide = Приховувати
settings-context-menu-command = Макрос команди
settings-context-menu-open-folders = Відкрити (теки)
settings-context-menu-open-files = Відкрити (файли)
settings-context-menu-open-path = Відкрити шлях
settings-context-menu-explore = Огляд
settings-context-menu-explore-path = Оглянути шлях
settings-context-menu-copy-name = Копіювати ім’я в буфер обміну
settings-context-menu-copy-path = Копіювати шлях у буфер обміну
settings-context-menu-copy-full-name = Копіювати повне ім’я в буфер обміну
settings-context-menu-reveal = Показати в Freally Sourcerer
settings-context-menu-send-to = Надіслати до Freally Sourcerer (шлях)

# §8.8 General → Fonts & Colors.
settings-fc-font = Шрифт
settings-fc-size = Розмір
settings-fc-state-normal = Звичайний
settings-fc-state-highlighted = Підсвічений
settings-fc-state-current-sort = Поточне сортування
settings-fc-state-current-sort-h = Поточне сортування (підсвічене)
settings-fc-state-selected = Вибраний
settings-fc-state-selected-h = Вибраний (підсвічений)
settings-fc-state-inactive-selected = Неактивний вибраний
settings-fc-state-inactive-selected-h = Неактивний вибраний (підсвічений)
settings-fc-foreground = Передній план
settings-fc-background = Тло
settings-fc-bold = Жирний
settings-fc-italic = Курсив
settings-fc-default = Типовий
settings-fc-per-lens-accent = Акцент для кожної лінзи
settings-fc-theme-inherit = Автоматично інвертувати власні кольори при зміні теми

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Глобальна гаряча клавіша
settings-keyboard-hotkey-unavailable = { $chord } недоступне: його вже використовує інша програма або система.
settings-keyboard-new-window = Гаряча клавіша нового вікна
settings-keyboard-show-window = Гаряча клавіша показу вікна
settings-keyboard-toggle-window = Гаряча клавіша перемикання вікна
settings-keyboard-show-commands = Показувати команди, що містять
settings-keyboard-add-chord = + Додати акорд
settings-keyboard-remove-chord = Видалити

# §8.10 History.
settings-history-search-enable = Увімкнути історію пошуку
settings-history-search-keep = Зберігати історію пошуку { $days } днів
settings-history-run-enable = Увімкнути історію запусків
settings-history-run-keep = Зберігати історію запусків { $days } днів
settings-history-clear-now = Очистити зараз
settings-history-privacy-mode = Режим конфіденційності
settings-history-per-lens = Історія для кожної лінзи

# §8.11 Indexes (top-level).
settings-ix-database-location = Розташування бази даних
settings-ix-multiuser = Ім’я файлу багатокористувацької бази даних
settings-ix-compress = Стискати базу даних
settings-ix-recent-changes = Індексувати останні зміни
settings-ix-file-size = Індексувати розмір файлу
settings-ix-fast-size-sort = Швидке сортування за розміром
settings-ix-folder-size = Індексувати розмір теки
settings-ix-fast-folder-size-sort = Швидке сортування за розміром теки
settings-ix-date-created = Індексувати дату створення
settings-ix-fast-date-created = Швидке сортування за датою створення
settings-ix-date-modified = Індексувати дату змінення
settings-ix-fast-date-modified = Швидке сортування за датою змінення
settings-ix-date-accessed = Індексувати дату доступу
settings-ix-fast-date-accessed = Швидке сортування за датою доступу
settings-ix-attributes = Індексувати атрибути
settings-ix-fast-attributes = Швидке сортування за атрибутами
settings-ix-fast-path-sort = Швидке сортування за шляхом
settings-ix-fast-extension-sort = Швидке сортування за розширенням
settings-ix-force-rebuild = Примусова перебудова
settings-ix-compact = Ущільнити індекс
settings-ix-verify = Перевірити індекс
settings-ix-integrity-policy = Політика цілісності індексу
settings-ix-memory-budget = Бюджет пам’яті для індексатора
settings-ix-throttle = Обмеження фонового індексування

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Автоматично додавати нові фіксовані томи
settings-vol-auto-removable = Автоматично додавати нові знімні томи
settings-vol-detected = Виявлені томи
settings-vol-include = Додати до індексу
settings-vol-include-only = Лише ці (glob/regex)
settings-vol-enable-usn = Увімкнути журнал USN
settings-vol-enable-fsevents = Увімкнути потік FSEvents
settings-vol-enable-inotify = Увімкнути inotify (або fanotify за підвищених прав)
settings-vol-buffer = Розмір буфера журналу (KB)
settings-vol-allocation-delta = Дельта розподілу (KB)
settings-vol-load-recent = Завантажувати останні зміни з журналу під час запуску
settings-vol-monitor = Відстежувати зміни
settings-vol-recreate-journal = Перестворити журнал
settings-vol-reset-stream = Скинути потік FSEvents
settings-vol-upgrade-fanotify = Оновити до fanotify (polkit)
settings-vol-remove = Видалити

# §8.13 Indexes → Folders.
settings-folders-watched = Відстежувані теки
settings-folders-add = Додати…
settings-folders-rescan-now = Пересканувати зараз
settings-folders-rescan-all = Пересканувати все зараз
settings-folders-monitor = Намагатися відстежувати зміни
settings-folders-buffer = Розмір буфера
settings-folders-rescan-on-full = Пересканувати за повного буфера

# §8.14 Indexes → File Lists.
settings-flists-add = Додати…
settings-flists-monitor = Відстежувати зміни
settings-flists-editor = Редактор списку файлів…
settings-flists-format = Формат списку файлів
settings-flists-format-text = Текст (один шлях на рядок)
settings-flists-format-json = JSON (з метаданими)
settings-flists-format-srcb = Пакунок Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Виключати приховані файли й теки
settings-exclude-system = Виключати системні файли й теки
settings-exclude-list-en = Увімкнути список виключень
settings-exclude-folders = Виключати теки
settings-exclude-include-only-files = Лише ці файли (glob)
settings-exclude-files = Виключати файли (glob)
settings-exclude-os-recommended = Застосувати рекомендовані ОС виключення
settings-exclude-by-class = Виключати за класом розширення

# §8.16 Lenses → Filename.
settings-lf-trigram = Агресивність триграмного попереднього фільтра
settings-lf-suffix-mem = Бюджет пам’яті суфіксного масиву
settings-lf-wildcard-limit = Ліміт розгортання шаблонів
settings-lf-regex-timeout = Тайм-аут регулярного виразу

# §8.17 Lenses → Content.
settings-lc-enable = Увімкнути лінзу вмісту
settings-lc-time-budget = Бюджет часу на документ
settings-lc-mem-ceiling = Ліміт пам’яті на документ
settings-lc-snippet-len = Довжина фрагмента
settings-lc-stop-words = Мова стоп-слів
settings-lc-re-extract = Повторне видобування при зміні параметрів
settings-lc-verify-blobs = Перевіряти контрольні суми блобів видобутого тексту під час читання

# §8.18 Lenses → Audio.
settings-la-enable = Увімкнути аудіолінзу
settings-la-lufs-ref = Еталонний стандарт LUFS
settings-la-peak-compute = Обчислювати пік через
settings-la-silence-thresh = Поріг тиші
settings-la-re-extract-modify = Повторне видобування при події змінення

# §8.19 Lenses → Similarity.
settings-ls-enable = Увімкнути лінзу подібності
settings-ls-sig-size = Розмір сигнатури MinHash (k)
settings-ls-bands = Смуги LSH
settings-ls-recall = Поріг повноти
settings-ls-result-cap = Обмеження результатів

# §8.20 Lenses → Custom.
settings-custom-registry = Реєстр
settings-custom-trust = Довіра
settings-custom-refresh-hashes = Оновити хеші

# §8.21-§8.22 Network.
settings-net-bind = Слухати адресу
settings-net-port = Слухати порт
settings-net-token-regen = Створити новий токен

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Автооновлення
settings-privacy-prerelease = Канал попередніх версій
settings-privacy-network-policy = Політика мережевих запитів

# §8.24 Logs & Debug.
settings-logs-level = Рівень журналювання
settings-logs-location = Розташування файлу журналу
settings-logs-retention = Зберігання журналів
settings-logs-debug-overlay = Показувати накладку налагодження
settings-logs-open-folder = Відкрити теку журналів
settings-logs-export-bundle = Експортувати пакунок діагностики

# §8.25 Backup, Export, Reset.
settings-backup-export = Експортувати параметри
settings-backup-import = Імпортувати параметри
settings-backup-export-bookmarks = Експортувати пакунок закладок
settings-backup-import-bookmarks = Імпортувати пакунок закладок
settings-backup-reset-all = Скинути всі параметри до типових

# §8.26 Locale.
settings-locale-current = Поточна локаль
settings-locale-rtl-preview = Перегляд RTL
settings-locale-date-format = Формат дати
settings-locale-number-format = Формат чисел

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Ліцензія
settings-about-credits = Подяки
settings-about-notices = Повідомлення про відкритий код

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Майстер першого запуску
wizard-step-of-total = Крок { $step } з { $total }
wizard-roots-hint = Додайте теки або томи, які Freally Sourcerer має відстежувати. Це можна змінити пізніше в параметрах індексів.
wizard-browse = Огляд…
wizard-roots-placeholder = …або вставте шлях
wizard-roots-add = Додати
wizard-roots-remove = Видалити
wizard-roots-empty = Кореневих тек ще не налаштовано.
wizard-locale-hint = Freally Sourcerer постачається 18 мовами. Перемкнути можна пізніше.
wizard-theme-hint = «Системна» враховує налаштування вигляду вашої ОС.
wizard-back = Назад
wizard-next = Далі

# Status bar polish.
statusbar-hotkey-hint = Гаряча клавіша: { $hotkey }
statusbar-cycle-theme = Перемкнути тему
statusbar-indexed-suffix = проіндексовано

# Results / lenses.
lens-expand = Розгорнути лінзу
lens-collapse = Згорнути лінзу
lens-no-matches = У цій лінзі немає збігів.

# Preview pane.
preview-header = Попередній перегляд
preview-loading = Завантаження…
preview-select-file = Виберіть файл для перегляду.
preview-unavailable = Перегляд недоступний

# Bookmarks.
bookmarks-label = ★ Закладки
bookmarks-empty-hint = Закладок ще немає. Натисніть Ctrl+D, щоб зберегти поточний запит.
bookmarks-organize-title = Упорядкувати закладки
bookmarks-organize-empty = Закладок ще немає.
bookmarks-rename = Перейменувати
bookmarks-close = Закрити

# Settings tree extras.
settings-group-history = Історія
settings-group-privacy = Конфіденційність і оновлення
settings-group-logs = Журнали й налагодження
settings-group-backup = Резервне копіювання, експорт, скидання
settings-tree-custom-lens = Власна
settings-unsaved-changes = незбережені зміни

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Авторське право © 2026 Mike Weaver.
about-close = Закрити
about-notices = Відомості про сторонні компоненти

# Connect endpoint dialog.

# UI panel.
ui-hint = Тема, інтеграція з лотком / рядком меню, пошук під час набору, щільність рядків. Повна відповідність voidtools-Everything плюс доповнення Freally Sourcerer, позначені (+).
ui-section-theme = Тема
ui-theme-system-default = Системна (типово)
ui-section-tray = Лоток / рядок меню
ui-section-search-behavior = Поведінка пошуку
ui-section-result-rows = Рядки результатів
ui-single-click-system-default = Системні налаштування (типово)
ui-single-click-always = Завжди одинарний клік
ui-single-click-always-double = Завжди подвійний клік
ui-underline-always = Завжди
ui-underline-on-hover = При наведенні
ui-underline-never = Ніколи

# Home panel.
home-hint = Типові значення завантажуються під час запуску застосунку — кожен список може зберігати «Останнє значення» або фіксувати задане. Видимість лінз / обмеження результатів — доповнення Freally Sourcerer (+).
home-section-match = Типові збіги
home-section-search-sort = Типові пошук і сортування
home-search-placeholder = Типово порожньо
home-section-index = Джерело індексу
home-file-list-path = Шлях до списку файлів
home-https-endpoint = URL кінцевої точки API HTTPS
home-endpoint-token = Токен (показано відбиток)

# Backup panel.
backup-section-settings = Параметри (+)
backup-section-bookmarks = Закладки + власні екстрактори (+)
backup-section-reset = Скидання
backup-toast-exported = Параметри експортовано до { $path }
backup-toast-export-failed = Не вдалося експортувати: { $error }
backup-toast-imported = Параметри імпортовано
backup-toast-import-failed = Не вдалося імпортувати: { $error }
backup-toast-bookmarks-exported = Закладки експортовано
backup-toast-bookmarks-export-failed = Не вдалося експортувати закладки: { $error }
backup-toast-bookmarks-imported = Закладки імпортовано
backup-toast-bookmarks-import-failed = Не вдалося імпортувати закладки: { $error }
backup-confirm-reset = Скинути всі параметри до типових? Це не можна скасувати (діалог залишиться відкритим).
backup-confirm-import-commands = Цей файл налаштувань додає користувацькі команди, які можуть запускати програми на вашому комп'ютері: { $programs }. Імпортувати їх?
backup-toast-reset = Усі параметри скинуто

# Keyboard panel.
keyboard-section-global = Глобальні гарячі клавіші
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Команди
keyboard-placeholder-command = ідентифікатор команди (напр. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Історія пошуку
history-section-run = Історія запусків
history-section-privacy = Конфіденційність (+)
history-record-filename = Записувати історію лінзи імен файлів
history-record-content = Записувати історію лінзи вмісту
history-record-audio = Записувати історію аудіолінзи
history-record-similarity = Записувати історію лінзи подібності

# Locale panel.
locale-section-language = Мова (+)
locale-section-time-date = Час / дата (+)
locale-date-os = Типово для ОС
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Власний
locale-date-custom-format = Власний формат
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Числа (+)
locale-number-os = Типово для ОС
locale-number-custom = Власний
locale-thousands-sep = Роздільник тисяч
locale-decimal-sep = Десятковий роздільник

# Folders panel.
folders-hint = Додаткові відстежувані теки понад типові томи.
folders-list-title = Відстежувані теки
folders-empty = Тек ще не додано.
folders-remove = Видалити
folders-section-title-dynamic = Параметри для { $path }
folders-section-schedule = Розклад пересканування
folders-schedule-daily = Щодня о HH:MM
folders-schedule-hours = Кожні N годин
folders-schedule-minutes = Кожні N хвилин
folders-minutes = Хвилини
folders-network-note = Тека на іншому комп'ютері: у неї немає журналу змін, який може читати цей ПК, тому її пересканують за розкладом (кожні 30 хвилин, якщо ви не зміните), а не відстежують.
folders-schedule-never = Ніколи
folders-hour = Година
folders-minute = Хвилина
folders-hours = Години
folders-id-label = Ідентифікатор теки (лише для читання)
folders-select-prompt = Виберіть теку, щоб налаштувати її.
folders-section-extras = Додатки Freally Sourcerer (+)
folders-extras-note = Пересканування після виходу зі сну ввімкнено типово в цій збірці; перемикач приєднається до елементів керування рівня теки під час шліфування у фазі 13.

# Volumes panel.
volumes-hint = Кросплатформний аналог панелей NTFS / ReFS у voidtools-Everything. Автоматично виявляє NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Автододавання
volumes-list-title = Виявлені томи
volumes-detecting = Виявлення…
volumes-empty = Томів не виявлено.
volumes-select-prompt = Виберіть том, щоб налаштувати його.

# About panel polish.
about-section-version = Версія (+)
about-section-license = Ліцензія (+)
about-license-text = Вільне програмне забезпечення за ліцензією GNU AGPL, версія 3. Комерційна ліцензія доступна на запит.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Подяки (+)
about-credits-inspired = Натхненно Everything від voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Репозиторій проєкту

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Містить команди для роботи з Freally Sourcerer.
menu-file-new-window = Нове вікно пошуку
menu-file-open-list = Відкрити список файлів…
menu-file-close-list = Закрити список файлів
menu-file-close = Закрити
menu-file-export-results = Експортувати результати…
menu-file-exit = Вийти

# Edit menu.
menu-edit-hint = Містить команди для редагування результатів пошуку.
menu-edit-cut = Вирізати
menu-edit-copy = Копіювати
menu-edit-paste = Вставити
menu-edit-copy-to-folder = Копіювати до теки…
menu-edit-move-to-folder = Перемістити до теки…
menu-edit-select-all = Виділити все
menu-edit-invert-selection = Інвертувати виділення
menu-edit-delete = Видалити…
menu-edit-select-dupes = Вибрати дублікати
menu-edit-keep-oldest = Залишити найстаріший
menu-edit-keep-newest = Залишити найновіший
menu-edit-keep-shortest = Залишити найкоротший шлях
delete-confirm-bin-one = Перемістити цей файл до кошика?
delete-confirm-bin-many = Перемістити ці файли ({ $count }) до кошика?
delete-confirm-trash-one = Перемістити цей файл до кошика?
delete-confirm-trash-many = Перемістити ці файли ({ $count }) до кошика?
menu-edit-advanced = Додатково
menu-edit-copy-full-name = Копіювати повне ім’я
menu-edit-copy-path = Копіювати шлях
menu-edit-copy-filename = Копіювати ім’я файлу
menu-edit-copy-as-json = Копіювати як JSON
menu-edit-copy-with-metadata = Копіювати з метаданими

# View menu.
menu-view-hint = Містить команди для керування виглядом.
menu-view-filters = Фільтри
menu-view-preview = Попередній перегляд
menu-view-status-bar = Рядок стану
menu-view-thumbs-xl = Дуже великі мініатюри
menu-view-thumbs-l = Великі мініатюри
menu-view-thumbs-m = Середні мініатюри
menu-view-details = Подробиці
menu-view-window-size = Розмір вікна
menu-view-window-size-hint = Містить команди для регулювання розміру вікна.
menu-view-window-small = Малий
menu-view-window-medium = Середній
menu-view-window-large = Великий
menu-view-window-auto = Автопідбір
menu-view-zoom = Масштаб
menu-view-zoom-hint = Містить команди для регулювання розміру шрифту та значків.
menu-view-zoom-in = Збільшити
menu-view-zoom-out = Зменшити
menu-view-zoom-reset = Скинути
menu-view-sort-by = Сортувати за
menu-view-sort-by-hint = Містить команди для сортування списку результатів.
menu-view-sort-name = Ім’я
menu-view-sort-path = Шлях
menu-view-sort-size = Розмір
menu-view-sort-ext = Розширення
menu-view-sort-type = Тип
menu-view-sort-modified = Дата змінення
menu-view-sort-attributes = Атрибути
menu-view-sort-run-count = Кількість запусків
menu-view-sort-run-date = Дата запуску
menu-view-sort-length = Тривалість
menu-view-sort-similarity = Оцінка подібності
menu-view-sort-asc = За зростанням
menu-view-sort-desc = За спаданням
menu-view-go-to = Перейти до
menu-view-refresh = Оновити
menu-view-theme = Тема
menu-view-theme-hint = Перемикання між системною, світлою або темною темами.
menu-view-lenses = Лінзи
menu-view-lenses-hint = Перемикання видимості кожної лінзи в списку результатів.
menu-view-on-top = Поверх інших
menu-view-on-top-hint = Містить команди для утримання цього вікна поверх інших вікон.
menu-view-on-top-never = Ніколи
menu-view-on-top-always = Завжди
menu-view-on-top-while-searching = Під час пошуку

# Search menu.
menu-search-hint = Містить перемикачі пошуку.
menu-search-match-case = Враховувати регістр
menu-search-match-whole-word = Слово цілком
menu-search-match-path = Збіг за шляхом
menu-search-match-diacritics = Враховувати діакритику
menu-search-enable-regex = Увімкнути регулярні вирази
menu-search-advanced = Розширений пошук…
menu-search-add-to-filters = Додати до фільтрів…
menu-search-organize-filters = Упорядкувати фільтри…
menu-search-filter-everything = Усе
menu-search-filter-archive = Стиснені (архів)
menu-search-filter-folder = Тека
menu-search-filter-custom = Власний фільтр…

# Bookmarks menu.
menu-bookmarks-hint = Містить команди для роботи із закладками.
menu-bookmarks-add = Додати до закладок
menu-bookmarks-organize = Упорядкувати закладки…

# Tools menu.
menu-tools-hint = Містить команди інструментів.
menu-tools-connect = Під'єднатися до іншого Sourcerer…
menu-tools-disconnect = Від'єднатися від іншого Sourcerer
menu-tools-file-list-editor = Редактор списку файлів…
menu-tools-index-maintenance = Обслуговування індексу
menu-tools-index-maintenance-hint = Інструменти обслуговування індексу.
menu-tools-verify-index = Перевірити індекс…
menu-tools-compact-index = Ущільнити індекс…
menu-tools-rebuild-index = Примусова перебудова індексу…
menu-tools-custom-extractor = Менеджер власних екстракторів…
menu-tools-custom-extractor-hint = Керування власними екстракторами в пісочниці Wasm.
menu-tools-options = Параметри…

# Help menu.
menu-help-hint = Містить команди довідки.
menu-help-help = Довідка Freally Sourcerer
menu-help-search-syntax = Синтаксис пошуку
menu-help-regex-syntax = Синтаксис регулярних виразів
menu-help-audio-ref = Довідник модифікаторів аудіо
menu-help-similarity-ref = Довідник модифікаторів подібності
menu-help-cli-options = Параметри командного рядка
menu-help-website = Вебсайт Freally Sourcerer
menu-help-check-updates = Перевірити оновлення…
menu-help-sponsor = Підтримати / пожертвувати
menu-help-about = Про Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Ім’я
column-path = Шлях
column-size = Розмір
column-modified = Змінено
column-type = Тип
column-ext = Розш.
column-sort-by = Сортувати за { $name }
column-resize = Змінити розмір стовпця { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Поведінка
section-rendering = Рендеринг
section-status-bar = Рядок стану
section-display-format = Формат показу
section-loading-priority = Пріоритет завантаження
section-compatibility = Сумісність
section-storage = Сховище
section-index-fields = Поля індексу
section-maintenance = Обслуговування
section-logging = Журналювання
section-tools = Інструменти
section-privacy = Конфіденційність
section-auto-update = Автооновлення (+)
section-bind = Сервер
section-lens = Лінза
section-budgets = Бюджети
section-other = Інше
section-per-format-mode = Режим за форматом
section-loudness = Гучність
section-tuning = Налаштування (+)
section-minhash-lsh = Параметри MinHash + LSH (+)
section-top-level = Верхній рівень
section-file-globs = Шаблони файлів
section-file-list-settings = Параметри вибраного списку файлів
section-editor-format = Редактор + формат (E + +)
section-api-server = Під'єднані ПК
section-freally-extras = Додатки Freally Sourcerer (+)
section-freally-additions = Доповнення Freally Sourcerer (+)
section-freally-extensions = Розширення Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Останнє значення
opt-use-last-value-default = Останнє значення (типово)
opt-low = Низький
opt-normal-default = Звичайний (типово)
opt-high = Високий
opt-disabled = Вимкнено
opt-off = Вимкнено
opt-on-battery = Від акумулятора
opt-always = Завжди
opt-clamp-default = Обмежувати (типово)
opt-wrap = Переносити
opt-none = Немає
opt-strict-refuse = Строго (відхиляти запити за пошкодження)
opt-lenient-warn = Поблажливо (попереджати, але виконувати запит)
opt-system-default = Типово для системи
opt-drag-select = Виділення перетягуванням
opt-auto-binary = Авто (двійковий)
opt-auto-decimal = Авто (десятковий)

# Unit suffixes shown next to number inputs.
unit-days = днів
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Активний
opt-lazy-default = Лінивий (типово)
opt-on = Увімкнено
opt-on-default = Увімкнено (типово)
opt-all = Усі
opt-weekly = Щотижня
opt-monthly = Щомісяця
opt-name-asc = Ім’я за зростанням
opt-name-desc = Ім’я за спаданням
opt-size-asc = Розмір за зростанням
opt-size-desc = Розмір за спаданням
opt-modified-asc = Дата змінення за зростанням
opt-modified-desc = Дата змінення за спаданням
opt-compact = Компактний
opt-comfortable = Комфортний
opt-details = Подробиці
opt-thumbnails = Мініатюри
opt-local-db-default = Локальна база даних (типово)
opt-file-list = Список файлів
opt-https-endpoint = Кінцева точка API HTTPS
opt-right-default = Праворуч (типово)
opt-bottom = Знизу
opt-or-and-default = OR > AND (типово)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (типово)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = True peak (4× передискретизація, типово)
opt-sample-peak = Sample peak
opt-auto-per-doc = Авто (на документ)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (типово)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } копій · { $bytes }
dupe-group-same-contents = Однаковий вміст · { $size }
status-comparing-contents = Порівняння вмісту: { $done } з { $total } файлів
status-file-list = Список файлів: { $name }
status-file-list-truncated = Показано перші 5000 записів
refine-label = У результатах
refine-input-label = Звузити поточні результати
refine-placeholder = Введіть, щоб звузити, Enter — додати
refine-count = { $shown } з { $total }
refine-remove-chip = Прибрати уточнення { $term }
refine-clear = Очистити
refine-close = Закрити панель уточнення
menu-search-within-results = Шукати в результатах
ctx-menu-label = Дії з результатом
ctx-open = Відкрити
ctx-reveal = Показати у файловому менеджері
ctx-view-hits = Показати збіги в контексті
ctx-open-with = Відкрити за допомогою
ctx-open-with-none = Немає зареєстрованих програм
ctx-loading = Завантаження…
ctx-copy-contents = Копіювати вміст
ctx-copy-as-file = Копіювати як файл
ctx-copy-path-list = Копіювати список шляхів
ctx-quote-lines = По одному в рядку
ctx-quote-quoted = У лапках
ctx-quote-space = Через пробіл
ctx-quote-escaped = З екрануванням для оболонки
ctx-terminal-here = Відкрити термінал тут
ctx-delete = Видалити…
verb-failed = Помилка { $verb }: { $error }
hitviewer-title = Збіги у { $name }
hitviewer-no-matches = Збігів немає
hitviewer-match-position = Збіг { $current } з { $total }
hitviewer-prev = Назад
hitviewer-next = Далі
hitviewer-loading = Видобування…
hitviewer-extractor = Видобуто засобом { $id }
hitviewer-truncated = Документ скорочено для показу
hitviewer-keys = F3 далі · Shift+F3 назад · Esc закрити
close = Закрити
toast-dismiss = Сховати
toast-file-list-opened = Відкрито { $name } — записів: { $count }
toast-file-list-open-failed = Не вдалося відкрити список файлів: { $error }
toast-export-done = Експортовано результатів: { $written } у форматі { $format }
toast-export-lossy = Експортовано { $written } з { $total } результатів у форматі { $format }
toast-export-failed = Помилка експорту: { $error }
toast-search-failed = Помилка пошуку: { $error }
toast-new-window-failed = Не вдалося відкрити нове вікно пошуку: { $error }
toast-settings-save-failed = Не вдалося зберегти налаштування: { $error }
toast-settings-reset-failed = Не вдалося відновити типові значення: { $error }
toast-index-root-failed = Не вдалося додати { $path } до індексу: { $error }
report-button = Повідомити
report-unavailable = Не вдалося відкрити сторінку звіту.
report-crashed = Минулого разу Freally Sourcerer несподівано завершив роботу.
report-dismiss = Приховати
settings-privacy-reports = Звіти про помилки пропонуються лише тоді, коли у Freally Sourcerer стається помилка або збій. «Повідомити» відкриває сторінку звіту на freallyproducts.com у вашому браузері й показує, що саме містить звіт: де в застосунку сталася помилка, версію застосунку та вашу ОС, а від кожного шляху до файлу лишається тільки ім’я файлу. Нічого не надсилається, доки ви самі не надішлете звіт із цієї сторінки.
logs-crash-drills = Перевірки звіту про збій
logs-simulate-crash = Змоделювати звіт про збій
logs-force-crash = Примусово спричинити тестовий збій і вийти
updates-check-now = Перевірити оновлення зараз
updates-checking = Перевірка…
updates-last-checked = Востаннє перевірено
updates-never-checked = Ніколи
updates-current = У вас найновіший випуск ({ $current }).
updates-available = Доступна версія { $version }. У вас { $current }.
updates-confirm-title = Встановити оновлення
updates-confirm-body = Доступний Freally Sourcerer { $version }.\n\nУ вас { $current }. Закрити Freally Sourcerer і встановити нову версію зараз?
updates-confirm-yes = Так, встановити
updates-confirm-no = Не зараз
updates-installing = Завантаження та встановлення { $version }… Freally Sourcerer буде закрито.
updates-failed = Не вдалося оновити: { $error }
updates-notes-heading = Що нового
toast-copied-paths = Скопійовано шляхів: { $count }
toast-copied-contents = Скопійовано вміст { $name }
toast-copied-files = Скопійовано файлів: { $count }
settings-node-custom-commands = Власні команди
settings-custom-commands-hint = Додані тут команди з’являються в контекстному меню результатів. Використовуйте { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } та { "{" }ext{ "}" } в аргументах.
settings-custom-commands-empty = Власних команд ще немає.
settings-custom-commands-unnamed = Команда без назви
settings-custom-commands-name = Назва
settings-custom-commands-program = Програма
settings-custom-commands-args = Аргументи
settings-custom-commands-extensions = Лише для розширень
settings-custom-commands-add = Додати команду
did-you-mean-label = Можливо, ви мали на увазі
menu-search-match-phonetic = Зіставляти фонетику CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Стан індексу…
health-title = Стан індексу
health-loading = Читання стану індексу…
health-all-good = Усі відстежувані розташування актуальні.
health-no-watched-roots = Жодна тека ще не індексується.
health-col-volume = Розташування
health-col-status = Стан
health-col-lag = Затримка
health-col-last-event = Остання зміна
health-col-applied = Застосовано
health-col-dropped = Втрачено
health-col-queue = Черга
health-status-live = У реальному часі
health-status-scan-only = Лише сканування
health-lag-value = { $last } мс (пік { $max } мс)
health-no-events-yet = Змін ще немає
health-never = Ніколи
health-ago = { $secs } с тому
health-legend = Затримка — це час від зміни на диску до її появи в результатах. «Застосовано» рахує проіндексовані події, об’єднані події — у дужках.
health-extraction-untracked = Черга видобування вмісту ще не відстежується.
health-extraction-backlog = Черга видобування вмісту: { $count }
health-fix-rebuild = Перебудувати індекс
health-advice-journal-stream-reset = Операційна система відкинула потік змін на { $root }. Зміни за цей час відсутні в індексі — перебудова їх поверне.
health-advice-events-dropped = { $count } змін на { $root } надійшли швидше, ніж їх можна було проіндексувати, і були втрачені. Перебудова їх поверне.
health-advice-not-monitoring = Зміни на { $root } не відстежуються, тому результати оновлюються лише після повторного сканування.
health-advice-high-lag = Зміни на { $root } з’являються в результатах із затримкою до { $count } мс.
health-advice-queue-saturated = Черга змін для { $root } майже заповнена ({ $count } очікує); зміни можуть почати втрачатися.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = не під’єднано — { $name }
results-similarity-score = схожість { $score }
results-offline-badge-title = Диск із цим файлом не під’єднано. Запис узято з каталогу цього пристрою, збереженого Freally Sourcerer.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Скасувати
menu-edit-redo = Повторити
menu-edit-bulk-rename = Перейменувати…
rename-title = Перейменувати { $count } вибраних
rename-find = Знайти
rename-replace = Замінити на
rename-use-regex = Регулярний вираз
rename-ignore-case = Ігнорувати регістр
rename-part = Застосувати до
rename-part-stem = Ім’я без розширення
rename-part-full = Усе ім’я файлу
rename-case = Регістр
rename-case-none = Без змін
rename-case-lower = нижній регістр
rename-case-upper = ВЕРХНІЙ РЕГІСТР
rename-case-title = Кожне Слово З Великої
rename-counter-start = Лічильник від
rename-hint = { "{" }n{ "}" } вставляє лічильник, { "{" }n:03{ "}" } доповнює його нулями. З регулярними виразами $1 вставляє групу.
rename-col-before = До
rename-col-after = Після
rename-col-status = Стан
rename-status-ok = Буде перейменовано
rename-status-unchanged = Без змін
rename-status-invalid = Неприпустиме ім’я
rename-status-collision = Два файли матимуть однакове ім’я
rename-status-exists = Файл із таким ім’ям уже існує
rename-invalid-empty = Ім’я буде порожнім
rename-invalid-path-separator = Ім’я не може містити роздільник тек
rename-invalid-dot-name = Ім’я не може бути . або ..
rename-invalid-forbidden-character = Ім’я містить неприпустимий символ
rename-invalid-reserved-name = Ім’я зарезервовано операційною системою
rename-invalid-bad-pattern = Шаблон пошуку неприпустимий
rename-summary = Буде перейменовано { $count } файлів.
rename-blocked = Виправте позначені рядки перед перейменуванням. До того нічого не зміниться.
rename-apply = Перейменувати
rename-toast-done = Перейменовано { $count } файлів
rename-nothing-selected = Спершу виберіть результати.
ops-toast-undone = Скасовано — повернуто { $count } файлів
ops-toast-redone = Повторено — знову перейменовано { $count } файлів
about-portable-on = Портативний режим увімкнено
about-portable-hint = Індекс, налаштування та закладки залишаються в цій теці. На цей комп'ютер нічого не записується.
settings-results-natural-sort = Природне сортування (file2 перед file10)
menu-search-ignore-punctuation = Ігнорувати пунктуацію
menu-search-ignore-whitespace = Ігнорувати пробіли
regex-builder-title = Конструктор регулярних виразів
regex-builder-placeholder = Введіть шаблон, наприклад ^звіт-\d+
regex-builder-match-count = Збігається { $matched } з { $total } показаних імен
regex-builder-no-results = Спершу виконайте пошук — конструктор перевіряє шаблон на іменах з екрана.
regex-builder-cheatsheet = Шпаргалка
regex-builder-flavor-note = Синтаксис Rust. Без зворотних посилань і без lookaround — пошуковий рушій їх не підтримує.
regex-builder-use = Використати цей шаблон
regex-cheat-any = Будь-який один символ
regex-cheat-classes = Цифра, символ слова, пробіл
regex-cheat-set = Один із набору або жоден із набору
regex-cheat-repeat = Нуль або більше, один або більше, необовʼязково
regex-cheat-count = Рівно, щонайменше або діапазон
regex-cheat-anchor = Початок і кінець імені
regex-cheat-alt = Одне або інше
regex-cheat-inline-flag = Далі ігнорувати регістр
regex-cheat-noncapturing = Групувати без захоплення
regex-cheat-escape = Екранувати спеціальний символ
quicklook-title = Великий перегляд
quicklook-position = { $at } з { $total }
quicklook-hint = Стрілки гортають результати · Пробіл або Esc закриває
quicklook-open-native = Відкрити у Швидкому перегляді macOS
menu-view-sidebar = Бічна панель
sidebar-title = Бічна панель
sidebar-bookmarks = Закладки
sidebar-filters = Фільтри
sidebar-volumes = Томи
sidebar-recent = Нещодавні запити
sidebar-no-bookmarks = Закладок ще немає
sidebar-no-volumes = Немає проіндексованих томів
sidebar-no-recent = Поки порожньо
sidebar-clear-recent = Очистити
menu-tools-permission-health = Стан доступу…
permissions-title = Стан доступу
permissions-all-clear = Усе, що ви попросили проіндексувати, вдалося прочитати.
permissions-summary = { $denied } тек не вдалося прочитати через відмову в доступі, ще { $other } не вдалося з інших причин. Файли в них не потрапили до індексу й не зʼявляться в результатах.
permissions-truncated = Ще { $dropped } враховано, але не показано.
permissions-how-to-fix = Як це виправити
permissions-by-volume = Де
permissions-group-counts = { $denied } відмов · { $other } інших
permissions-macos-granted = Freally Sourcerer уже має повний доступ до диска. Теки нижче захищені чимось іншим — перевірте власника та права.
permissions-macos-steps = macOS захищає ці теки, доки ви не надасте повний доступ до диска. Відкрийте «Конфіденційність і безпека» → «Повний доступ до диска», увімкніть Freally Sourcerer, закрийте та знову відкрийте Freally Sourcerer і проскануйте ще раз.
permissions-macos-open-settings = Відкрити налаштування повного доступу до диска
permissions-macos-undetermined = Freally Sourcerer не зміг визначити, чи вже надано повний доступ до диска, тож причина може бути інша.
permissions-linux-steps = Ваш користувач не може прочитати ці шляхи. Перевірте власника та режим теки або змонтуйте файлову систему з правами, через які ваш обліковий запис може пройти. Для системних шляхів службі може знадобитися запуск з підвищеними правами.
permissions-windows-steps = Правило доступу Windows забороняє вашому обліковому запису. Відкрийте «Властивості» → «Безпека» теки, щоб побачити правило, або запустіть службу індексування від імені користувача, який може її читати.
permissions-generic-steps = Операційна система відмовилася читати ці шляхи. Перевірте їхні права.
status-paths-skipped = пропущено тек: { $count }
media-open-externally = Відкрити в системному програвачі
media-play-pause = Відтворити або пауза
media-seek = Перемотати
media-loop = Повтор
media-volume = Гучність

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — лінза властивостей. Імена властивостей походять із ключа реєстру й не перекладаються.
lens-property = Властивості
settings-lp-blurb = Читає заголовки файлів — розміри зображень, EXIF, авторів документів, архітектуру бінарних файлів — під час першого запиту про файл і зберігає відповідь, доки файл не зміниться.
settings-lp-enable = Увімкнути лінзу властивостей
settings-lp-budget = Ліміт часу видобування на файл
section-lp-groups = Групи властивостей
section-lp-columns = Стовпці
settings-lp-auto-layouts = Автоматично змінювати стовпці, коли вибрано один тип
section-lp-sqlite = Бази SQLite
settings-lp-sqlite-blurb = Назви таблиць і стовпців індексуються завжди. Вміст рядків — лише якщо ввімкнути це: база в теці завантажень містить чиїсь дані застосунку.
settings-lp-sqlite-rows = Індексувати перші рядки текстових стовпців
column-add = Додати стовпець
column-remove = Прибрати стовпець «{ $name }»
stats-title = Статистика результатів
stats-open-hint = Показати статистику цих результатів
stats-loading = Підсумовування…
stats-failed = Не вдалося підсумувати ці результати: { $error }
stats-truncated = Пораховано перші 200 000 збігів; усі числа нижче — нижня межа.
stats-files = Файли
stats-folders = Теки
stats-total-bytes = Загальний розмір
stats-dupe-groups = Групи дублікатів
stats-dupe-freed = Звільниться, якщо залишити по одному
stats-extremes = Крайні значення
stats-largest = Найбільший
stats-oldest = Найстаріший
stats-newest = Найновіший
stats-by-kind = За видом
stats-by-extension = За розширенням
yes = Так
no = Ні

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Ширина
property-height = Висота
property-dimensions = Розміри
property-aspect-ratio = Співвідношення сторін
property-orientation = Орієнтація
property-megapixels = Мегапікселі
property-bit-depth = Глибина кольору
property-color-space = Колірний простір
property-has-alpha = З прозорістю
property-animated = Анімоване
property-frame-count = Кількість кадрів
property-progressive = Прогресивне
property-icc-profile = Профіль ICC
property-date-taken = Дата зйомки
property-camera-make = Виробник камери
property-camera-model = Модель камери
property-iso = ISO
property-aperture = Діафрагма
property-focal-length = Фокусна відстань
property-flash = Спалах
property-has-gps = З GPS
property-video-codec = Відеокодек
property-container = Контейнер
property-duration = Тривалість
property-resolution = Роздільність
property-framerate = Частота кадрів
property-video-bitrate = Бітрейт відео
property-audio-tracks = Звукові доріжки
property-subtitle-tracks = Доріжки субтитрів
property-author = Автор
property-title = Назва
property-subject = Тема
property-keywords = Ключові слова
property-page-count = Кількість сторінок
property-word-count = Кількість слів
property-created-with = Створено в
property-binary-type = Тип двійкового файлу
property-product-name = Назва продукту
property-company = Компанія
property-file-version = Версія файлу
property-product-version = Версія продукту
property-signature = Підпис
property-publisher = Видавець
property-package-name = Назва пакета
property-package-version = Версія пакета
property-package-arch = Архітектура пакета
property-package-vendor = Постачальник пакета
property-package-format = Формат пакета
property-bundle-id = Ідентифікатор пакета
property-link-target = Ціль ярлика
property-link-args = Аргументи ярлика
property-link-type = Тип ярлика
property-broken-link = Зламаний ярлик
property-entry-count = Кількість записів
property-compression-ratio = Ступінь стиснення
property-encrypted-archive = Зашифрований архів
property-multi-volume = Багатотомний
property-uncompressed-size = Розмір без стиснення
property-font-family = Родина шрифту
property-font-style = Накреслення
property-font-weight = Товщина шрифту
property-glyph-count = Кількість гліфів
property-font-scripts = Писемності
property-font-embedding = Вбудовування
property-from = Від
property-mail-to = Кому
property-mail-date = Дата надсилання
property-attachment-count = Кількість вкладень
property-message-count = Кількість листів
property-table-count = Кількість таблиць
property-table-names = Назви таблиць
property-column-names = Назви стовпців
property-row-count = Кількість рядків
property-artist = Виконавець
property-album-artist = Виконавець альбому
property-album = Альбом
property-genre = Жанр
property-year = Рік
property-track = Номер треку
property-composer = Композитор
property-loop = Петля
property-root-note = Основний тон
property-tempo = Темп
property-beats = Долі

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Ліцензійна угода з кінцевим користувачем
eula-version = Версія { $version }
eula-intro = Ознайомтеся з угодою нижче. Її потрібно прийняти перед використанням Freally Sourcerer.
eula-scroll-hint = Прокрутіть до кінця, щоб активувати «Приймаю».
eula-thanks = Дякуємо за прочитання.
eula-agree = Приймаю
eula-decline = Відхилити та вийти
eula-error = Не вдалося зберегти прийняття: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Згорнути
titlebar-maximize = Розгорнути
titlebar-restore = Відновити
titlebar-close = Закрити

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Попередній перегляд: { $name }
peek-play = Відтворити

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Теги…
ctx-note = Нотатка…
ctx-add-to-collection = Додати до колекції
ctx-new-collection = Нова колекція…
ctx-remove-from-collection = Прибрати з колекції
tags-title-one = Теги для { $name }
tags-title-many = Теги для файлів: { $count }
tags-none = Тегів поки немає.
tags-remove = Прибрати { $tag }
tags-keep = Залишити { $tag }
tags-add-label = Додати теги
tags-add-placeholder = робота, терміново
tags-hint = Розділяйте теги комами. Теги зберігаються поруч з індексом, ніколи у файлі.
note-title = Нотатка до { $name }
note-label = Нотатка
note-hint = Порожня нотатка видаляє нотатку.
collection-new-title = Нова колекція
collection-rename-title = Перейменувати { $name }
collection-name-label = Назва
collection-name-quote = Назва не може містити подвійні лапки.
collection-delete-confirm = Видалити колекцію { $name }? Її файли залишаться на місці.
sidebar-collections = Колекції
sidebar-no-collections = Поки немає: клацніть результат правою кнопкою й виберіть «Додати до колекції».
sidebar-collection-rename = Перейменувати { $name }
sidebar-collection-delete = Видалити { $name }
annotation-failed = Не збережено: { $error }
toast-tags-saved-one = Теги збережено
toast-tags-saved-many = Теги збережено для файлів: { $count }
toast-note-saved = Нотатку збережено
toast-note-removed = Нотатку видалено
toast-added-to-collection = Додано до { $name }: { $count }
toast-removed-from-collection = Прибрано з { $name }: { $count }
toast-collection-renamed = Нова назва: { $name }
toast-collection-deleted = { $name } видалено

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Упорядкувати макроси…
macros-title = Макроси
macros-hint = Макрос замінює пошук: дайте йому тут назву, а потім введіть цю назву з двокрапкою в пошуку, наприклад work:. Напишіть $1$ у його пошуку, щоб він приймав одне значення, наприклад by:lovelace.
macros-empty = Макросів ще немає.
macros-name = Назва
macros-add = Додати
macros-save = Зберегти
macros-edit = Змінити
macros-refused = Не збережено: { $reason }
macros-query = Пошук

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Зберегти знімок…
menu-search-snapshots = Знімки…
snapshots-title = Знімки
snapshots-save-label = Зберегти пошук на екрані як
snapshots-save = Зберегти знімок
snapshots-empty = Знімків ще немає.
snapshots-meta = Файлів: { $count } · зроблено { $date }
snapshots-compare = Порівняти з поточним
snapshots-since = Від «{ $name }»
snapshots-added = Додано: { $count }
snapshots-gone = Зникло: { $count }
snapshots-changed = Змінено: { $count }
snapshots-unchanged = Відтоді нічого не змінилося.
snapshots-refused = Не виконано: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Стежити за цим пошуком…
monitors-title = Спостереження
monitors-add-label = Стежити за пошуком на екрані під назвою
monitors-add = Стежити
monitors-empty = Спостережень ще немає.
monitors-new-count = Нових: { $count }
monitors-paused = Призупинено, поки ввімкнено режим конфіденційності
monitors-open = Відкрити
monitors-opened = Нових від останнього перегляду: { $count }
monitors-none-new = Від останнього перегляду нічого нового.
monitors-refused = Не виконано: { $reason }
monitors-toast = { $name }: нових { $count }
sidebar-monitors = Спостереження
sidebar-no-monitors = Немає спостережень

## Build 9 (TASK-053): file hashes
checksum-ask = Щоб знайти цю контрольну суму, треба прочитати файлів: { $files } ({ $size }). Прочитати зараз?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Пошук
tui-hint = ↑↓ переміщення · Tab наступна лінза · Enter вивести шлях · Esc вихід
tui-type-to-search = Почніть вводити для пошуку
tui-searching = Пошук…
tui-no-matches = Нічого не знайдено
tui-error = Індексатор не відповів: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Каталоги
catalogues-hint = Усі диски, які проіндексував Sourcerer, під’єднані чи ні. Файли від’єднаного диска й далі знаходяться; перейменуйте каталог, щоб розрізняти диски, або забудьте той, який більше не під’єднаєте.
catalogues-empty = Ще не проіндексовано жодного диска.
catalogues-online = Під’єднаний
catalogues-offline = Не під’єднаний
catalogues-name = Назва
catalogues-rename = Перейменувати
catalogues-mount = Під’єднаний у
catalogues-last-seen = Востаннє бачили
catalogues-holds = Містить
catalogues-totals = Файли: { $files } · { $size }
catalogues-forget = Забути…
catalogues-forget-plugged-in = Під’єднаний диск не можна забути.
catalogues-forget-confirm = Забути «{ $name }»? Його файли вийдуть з індексу Sourcerer (файли: { $files }, { $size }); файлів на самому диску це не торкнеться. Під’єднаний знову, він проіндексується наново.
catalogues-forgotten = «{ $name }» забуто (файли: { $files }).
catalogues-failed = Не вдалося змінити каталоги: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Доступність
a11y-hint = Кольори, що несуть значення, перефарбовуються для обраного режиму; кожне значення має також слово або знак.
a11y-color-vision = Кольоровий зір
a11y-color-vision-none = Стандартний
a11y-color-vision-red-green = Червоно-зелений
a11y-color-vision-blue-yellow = Синьо-жовтий
a11y-color-vision-mono = Монохромний
a11y-contrast = Контраст
a11y-contrast-system = Як у системі
a11y-contrast-normal = Звичайний
a11y-contrast-high = Високий
a11y-motion = Анімація
a11y-motion-system = Як у системі
a11y-motion-on = Зменшена
a11y-motion-off = Повна
a11y-text-size = Розмір тексту

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Дозвольте іншим вашим ПК у тій самій домашній мережі шукати в індексі цього ПК. Вони бачать назви файлів і тек, де вони лежать, їхній розмір і дату, але ніколи не вміст файлу. Увійти може лише ПК з приватною мережевою адресою, який має токен. Ніщо не слухає, доки ви це не ввімкнете, і в мережі нічого не оголошується.
lan-enable = Дозволити іншим ПК шукати на цьому
lan-listening = Слухає { $address }.
lan-not-listening = Не слухає: { $error }
lan-off = Вимкнено: ніщо не слухає.
lan-started = Тепер інші ПК можуть шукати на цьому.
lan-fingerprint = Сертифікат цього ПК (інший ПК покаже такий самий під час першого під'єднання):
lan-token-section = Токен
lan-token-once = Токен, показаний лише цього разу. Скопіюйте його на інший ПК:
lan-token-copy = Копіювати токен
lan-token-copied = Токен скопійовано.
lan-token-kept = Токен задано. Його показують лише під час створення: створіть новий, якщо він знову знадобиться (старий тоді перестане працювати).
lan-token-none = Токен створюється під час першого ввімкнення.
lan-token-made = Створено новий токен; старий більше не працює.
lan-failed = Помилка: { $error }
lan-remotes-intro = ПК, до яких під'єднувався цей, і сертифікат, який кожен показав першого разу. Забудьте ПК, щоб під'єднатися заново після того, як він створив новий сертифікат.
lan-remotes-none = Поки немає. Інструменти › Під'єднатися до іншого Sourcerer… під'єднує до одного.
lan-remotes-forget = Забути
lan-remotes-forget-named = Забути { $name }
lan-remotes-searched = зараз у пошуку
connect-title = Під'єднатися до іншого Sourcerer
connect-address = Адреса:
connect-token = Токен:
connect-hint = Адреса іншого ПК у вашій домашній мережі, наприклад 192.168.1.20 (додайте :порт, якщо це не 7437), і токен з його Параметри › Пошук з іншого ПК. Залиште токен порожнім для ПК, до якого ви вже під'єднувалися.
connect-go = Під'єднатися
connect-trust-question = Відповів цей сертифікат. Порівняйте його з сертифікатом у Параметри › Пошук з іншого ПК на тому ПК і під'єднуйтеся, лише якщо вони збігаються:
connect-trust = Збігаються: під'єднатися
connect-connected = Тепер пошук на { $name }.
connect-error-address = Це не адреса.
connect-error-unreachable = Не вдалося зв'язатися: { $error }
connect-error-changed = Його сертифікат змінився з останнього під'єднання. Якщо той ПК створив новий, забудьте його в Параметри › Інші ПК і під'єднайтеся знову.
connect-error-token = Токен відхилено.
connect-error-tries = Забагато неправильних токенів: спробуйте за хвилину.
connect-error-not-connected = Немає під'єднання до іншого ПК.
connect-error-refused = Відмовлено: { $error }
results-remote-badge = на { $name }
results-remote-badge-title = Знайдено на іншому ПК: відкривається там, а не тут
remote-open-there = { $name } на { $pc }: відкрийте його на тому ПК.
