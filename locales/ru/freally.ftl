# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Один поиск. Все источники. Любая ОС.
window-title = Freally Sourcerer
search-placeholder = Поиск…
about-version = Версия { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Готово
status-indexed = Проиндексировано ({ $count } файлов)
status-indexing = Индексация… { $done }/{ $total }
status-paused = Приостановлено
status-error = Ошибка
status-result-count-one = { $count } результат
status-result-count-many = { $count } результатов
status-selection = · выбрано: { $count }
status-selection-size = Выбрано: { $size }
status-query-timing = Запрос: { $ms } мс
status-endpoint-local = Локальная БД
status-endpoint-remote = Поиск на { $name }

menu-file = Файл
menu-edit = Правка
menu-view = Вид
menu-search = Поиск
menu-bookmarks = Закладки
menu-tools = Инструменты
menu-help = Справка

theme-system = Системная
theme-light = Светлая
theme-dark = Тёмная

lens-filename = Имя файла
lens-content = Содержимое
lens-audio = Аудио
lens-similarity = Сходство
lens-similarity-section = Возможно, вы ищете

parse-error-empty = Введите запрос, чтобы начать.
parse-error-unknown = Нераспознанный синтаксис рядом.

action-open = Открыть
action-reveal = Показать в папке
action-copy-path = Копировать путь
action-copy-name = Копировать имя
action-delete = Удалить

quick-filter-audio = Аудио
quick-filter-video = Видео
quick-filter-image = Изображения
quick-filter-document = Документы
quick-filter-executable = Исполняемые
quick-filter-archive = Архивы

wizard-title = Добро пожаловать в Freally Sourcerer
wizard-step-roots = Выберите, что индексировать
wizard-step-hotkey = Назначьте глобальную горячую клавишу
wizard-step-locale = Выберите язык
wizard-step-theme = Выберите тему
wizard-finish = Готово

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Параметры
settings-search-placeholder = Поиск параметров…
settings-restore-defaults = Сбросить настройки
settings-ok = ОК
settings-cancel = Отмена
settings-apply = Применить

# Tree nav groups (PRD §8.1.1).
settings-group-general = Общие
settings-group-indexes = Индексы
settings-group-lenses = Линзы
settings-group-network = Сеть

# Tree nav leaves.
settings-node-ui = Интерфейс
settings-node-home = Главная
settings-node-search = Поиск
settings-node-results = Результаты
settings-node-view = Вид
settings-node-context-menu = Контекстное меню
settings-node-fonts-colors = Шрифты и цвета
settings-node-keyboard = Клавиатура
settings-node-history = История
settings-node-indexes-top = (верхний уровень)
settings-node-volumes = Тома
settings-node-folders = Папки
settings-node-file-lists = Списки файлов
settings-node-exclude = Исключения
settings-node-https-server = Поиск с другого ПК
settings-node-etp-api = Другие ПК
settings-node-privacy = Конфиденциальность и обновления
settings-node-logs = Журналы и отладка
settings-node-backup = Резервная копия, экспорт, сброс
settings-node-locale = Язык
settings-node-about = О программе

# §8.2 General → UI.
settings-ui-theme = Тема
settings-ui-run-bg = Работать в фоне
settings-ui-run-bg-hint = При закрытии окна Sourcerer продолжает работать в области уведомлений (для возврата нужен его значок); Файл › Выход завершает его.
settings-ui-show-tray = Показывать значок в трее / строке меню
settings-ui-single-click-tray = Одиночный клик по трею / строке меню
settings-ui-new-window-from-tray = Открывать новое окно из значка в трее
tray-show = Показать Freally Sourcerer
settings-ui-new-window-on-launch = Открывать новое окно при запуске Freally Sourcerer
settings-ui-search-as-you-type = Поиск по мере ввода
settings-ui-select-on-mouse-click = Выделять поиск при клике мышью
settings-ui-focus-on-activate = Фокус на поиске при активации
settings-ui-full-row-select = Выделение всей строки
settings-ui-single-click-open = Открытие одиночным кликом
settings-ui-underline-titles = Подчёркивать подписи значков
settings-ui-row-density = Плотность результатов
settings-ui-row-density-compact = Компактная (32 px)
settings-ui-row-density-comfortable = Свободная (44 px)
settings-ui-show-timing-badges = Показывать метки времени для каждой линзы
settings-ui-anim-crossfade = Анимированный переход между темами

# §8.3 General → Home.
settings-home-match-case = Учитывать регистр
settings-home-match-whole-word = Слово целиком
settings-home-match-path = Искать по пути
settings-home-match-diacritics = Учитывать диакритику
settings-home-match-regex = Регулярное выражение
settings-home-search = Поиск (свой запрос по умолчанию)
settings-home-filter = Фильтр
settings-home-sort = Сортировка
settings-home-view = Вид
settings-home-index = Индекс
settings-home-default-lens-visibility = Видимость линз по умолчанию
settings-home-default-lens-result-limits = Лимиты результатов линз по умолчанию

# §8.4 General → Search.
settings-search-fast-ascii = Быстрый ASCII-поиск
settings-search-mp-sep = Искать по пути, если запрос содержит разделитель пути
settings-search-mw-fn = Сопоставлять имя файла целиком при использовании подстановочных знаков
settings-search-lit-ops = Разрешить буквальные операторы
settings-search-paren = Разрешить группировку круглыми скобками
settings-search-env = Раскрывать переменные среды
settings-search-fwd-slash = Заменять прямые слеши обратными
settings-search-precedence = Приоритет операторов
settings-search-strict-everything = Строгий режим синтаксиса Everything
settings-search-auto-regex = Автоопределение регулярных выражений
settings-search-mod-comp = Автодополнение модификаторов
settings-search-parse-tree = Показывать дерево разбора при наведении

# §8.5 General → Results.
settings-results-hide-empty = Скрывать результаты при пустом запросе
settings-results-clear-on-search = Сбрасывать выделение при поиске
settings-results-close-on-execute = Закрывать окно при выполнении
settings-results-dbl-path = Открывать путь двойным кликом в столбце пути
settings-results-auto-scroll = Автоматически прокручивать вид
settings-results-dquote-copy = Копировать путь в двойных кавычках
settings-results-no-ext-rename = Не выделять расширение при переименовании
settings-results-sort-date-desc = Сначала сортировать дату по убыванию
settings-results-sort-size-desc = Сначала сортировать размер по убыванию
settings-results-list-focus = Фокус на списке результатов
settings-results-icon-prio = Приоритет загрузки значков
settings-results-thumb-prio = Приоритет загрузки миниатюр
settings-results-ext-prio = Приоритет загрузки расширенных сведений
settings-results-group-by-lens = Группировать результаты по линзам
settings-results-snippet-inline = Показывать фрагмент-превью в строке

# §8.6 General → View.
settings-view-double-buffer = Двойная буферизация
settings-view-alt-rows = Чередовать цвет строк
settings-view-row-mouseover = Подсвечивать строку под курсором
settings-view-highlight-terms = Подсвечивать найденные термины
settings-view-status-show-selected = Показывать выбранный элемент в строке состояния
settings-view-rc-with-sel = Показывать число результатов вместе с числом выбранных
settings-view-status-show-size = Показывать размер в строке состояния
settings-view-tooltips = Показывать подсказки
settings-view-update-on-scroll = Обновлять экран сразу после прокрутки
settings-view-size-format = Формат размера
settings-view-selection-rect = Прямоугольник выделения
settings-view-audio-badges = Показывать метки LUFS / кодека / длительности в аудиострoках
settings-view-similarity-score = Показывать оценку сходства в строках сходства
settings-view-preview-pane = Панель предпросмотра
settings-view-hover-preview = Показывать предпросмотр при наведении
settings-view-hover-delay = Предпросмотр при наведении открывается через
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } с
settings-view-hover-sound = Предпросмотр при наведении воспроизводит звук

# §8.7 General → Context Menu.
settings-context-menu-visibility = Видимость
settings-context-menu-show = Показывать
settings-context-menu-shift = Показывать только при зажатом Shift
settings-context-menu-hide = Скрывать
settings-context-menu-command = Командный макрос
settings-context-menu-open-folders = Открыть (папки)
settings-context-menu-open-files = Открыть (файлы)
settings-context-menu-open-path = Открыть путь
settings-context-menu-explore = Обзор
settings-context-menu-explore-path = Обзор пути
settings-context-menu-copy-name = Копировать имя в буфер обмена
settings-context-menu-copy-path = Копировать путь в буфер обмена
settings-context-menu-copy-full-name = Копировать полное имя в буфер обмена
settings-context-menu-reveal = Показать в Freally Sourcerer
settings-context-menu-send-to = Отправить в Freally Sourcerer (путь)

# §8.8 General → Fonts & Colors.
settings-fc-font = Шрифт
settings-fc-size = Размер
settings-fc-state-normal = Обычный
settings-fc-state-highlighted = Подсвеченный
settings-fc-state-current-sort = Текущая сортировка
settings-fc-state-current-sort-h = Текущая сортировка (подсвеченная)
settings-fc-state-selected = Выбранный
settings-fc-state-selected-h = Выбранный (подсвеченный)
settings-fc-state-inactive-selected = Неактивный выбранный
settings-fc-state-inactive-selected-h = Неактивный выбранный (подсвеченный)
settings-fc-foreground = Передний план
settings-fc-background = Фон
settings-fc-bold = Полужирный
settings-fc-italic = Курсив
settings-fc-default = По умолчанию
settings-fc-per-lens-accent = Акцент для каждой линзы
settings-fc-theme-inherit = Автоматически менять свои цвета при смене темы

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Глобальная горячая клавиша
settings-keyboard-hotkey-unavailable = { $chord } недоступно: его уже использует другая программа или система.
settings-keyboard-new-window = Горячая клавиша нового окна
settings-keyboard-show-window = Горячая клавиша показа окна
settings-keyboard-toggle-window = Горячая клавиша переключения окна
settings-keyboard-show-commands = Показывать команды, содержащие
settings-keyboard-add-chord = + Добавить сочетание
settings-keyboard-remove-chord = Удалить

# §8.10 History.
settings-history-search-enable = Включить историю поиска
settings-history-search-keep = Хранить историю поиска { $days } дней
settings-history-run-enable = Включить историю запусков
settings-history-run-keep = Хранить историю запусков { $days } дней
settings-history-clear-now = Очистить сейчас
settings-history-privacy-mode = Режим конфиденциальности
settings-history-per-lens = История по линзам

# §8.11 Indexes (top-level).
settings-ix-database-location = Расположение базы данных
settings-ix-multiuser = Имя файла многопользовательской базы данных
settings-ix-compress = Сжимать базу данных
settings-ix-recent-changes = Индексировать недавние изменения
settings-ix-file-size = Индексировать размер файла
settings-ix-fast-size-sort = Быстрая сортировка по размеру
settings-ix-folder-size = Индексировать размер папки
settings-ix-fast-folder-size-sort = Быстрая сортировка по размеру папки
settings-ix-date-created = Индексировать дату создания
settings-ix-fast-date-created = Быстрая сортировка по дате создания
settings-ix-date-modified = Индексировать дату изменения
settings-ix-fast-date-modified = Быстрая сортировка по дате изменения
settings-ix-date-accessed = Индексировать дату доступа
settings-ix-fast-date-accessed = Быстрая сортировка по дате доступа
settings-ix-attributes = Индексировать атрибуты
settings-ix-fast-attributes = Быстрая сортировка по атрибутам
settings-ix-fast-path-sort = Быстрая сортировка по пути
settings-ix-fast-extension-sort = Быстрая сортировка по расширению
settings-ix-force-rebuild = Принудительно пересобрать
settings-ix-compact = Сжать индекс
settings-ix-verify = Проверить индекс
settings-ix-integrity-policy = Политика целостности индекса
settings-ix-memory-budget = Лимит памяти для индексатора
settings-ix-throttle = Ограничение фоновой индексации

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Автоматически добавлять новые фиксированные тома
settings-vol-auto-removable = Автоматически добавлять новые съёмные тома
settings-vol-detected = Обнаруженные тома
settings-vol-include = Включить в индекс
settings-vol-include-only = Включать только (glob/regex)
settings-vol-enable-usn = Включить журнал USN
settings-vol-enable-fsevents = Включить поток FSEvents
settings-vol-enable-inotify = Включить inotify (или fanotify с правами)
settings-vol-buffer = Размер буфера журнала (KB)
settings-vol-allocation-delta = Дельта выделения (KB)
settings-vol-load-recent = Загружать недавние изменения из журнала при запуске
settings-vol-monitor = Отслеживать изменения
settings-vol-recreate-journal = Пересоздать журнал
settings-vol-reset-stream = Сбросить поток FSEvents
settings-vol-upgrade-fanotify = Перейти на fanotify (polkit)
settings-vol-remove = Удалить

# §8.13 Indexes → Folders.
settings-folders-watched = Отслеживаемые папки
settings-folders-add = Добавить…
settings-folders-rescan-now = Пересканировать сейчас
settings-folders-rescan-all = Пересканировать всё сейчас
settings-folders-monitor = Пытаться отслеживать изменения
settings-folders-buffer = Размер буфера
settings-folders-rescan-on-full = Пересканировать при заполнении буфера

# §8.14 Indexes → File Lists.
settings-flists-add = Добавить…
settings-flists-monitor = Отслеживать изменения
settings-flists-editor = Редактор списка файлов…
settings-flists-format = Формат списка файлов
settings-flists-format-text = Текст (по одному пути в строке)
settings-flists-format-json = JSON (с метаданными)
settings-flists-format-srcb = Пакет Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Исключать скрытые файлы и папки
settings-exclude-system = Исключать системные файлы и папки
settings-exclude-list-en = Включить список исключений
settings-exclude-folders = Исключаемые папки
settings-exclude-include-only-files = Включать только файлы (glob)
settings-exclude-files = Исключаемые файлы (glob)
settings-exclude-os-recommended = Применять исключения, рекомендованные ОС
settings-exclude-by-class = Исключать по классу расширений

# §8.16 Lenses → Filename.
settings-lf-trigram = Агрессивность триграммного предфильтра
settings-lf-suffix-mem = Лимит памяти суффиксного массива
settings-lf-wildcard-limit = Предел раскрытия подстановочных знаков
settings-lf-regex-timeout = Тайм-аут регулярного выражения

# §8.17 Lenses → Content.
settings-lc-enable = Включить линзу содержимого
settings-lc-time-budget = Лимит времени на документ
settings-lc-mem-ceiling = Предел памяти на документ
settings-lc-snippet-len = Длина фрагмента
settings-lc-stop-words = Язык стоп-слов
settings-lc-re-extract = Извлекать заново при изменении настроек
settings-lc-verify-blobs = Проверять контрольные суммы блоба извлечённого текста при чтении

# §8.18 Lenses → Audio.
settings-la-enable = Включить аудиолинзу
settings-la-lufs-ref = Эталонный стандарт LUFS
settings-la-peak-compute = Вычислять пик через
settings-la-silence-thresh = Порог тишины
settings-la-re-extract-modify = Извлекать заново при событии изменения

# §8.19 Lenses → Similarity.
settings-ls-enable = Включить линзу сходства
settings-ls-sig-size = Размер сигнатуры MinHash (k)
settings-ls-bands = Полосы LSH
settings-ls-recall = Порог полноты
settings-ls-result-cap = Лимит результатов

# §8.20 Lenses → Custom.
settings-custom-registry = Реестр
settings-custom-trust = Доверие
settings-custom-refresh-hashes = Обновить хеши

# §8.21-§8.22 Network.
settings-net-bind = Слушать адрес
settings-net-port = Слушать порт
settings-net-token-regen = Создать новый токен

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Автообновление
settings-privacy-prerelease = Канал предварительных версий
settings-privacy-network-policy = Политика сетевых вызовов

# §8.24 Logs & Debug.
settings-logs-level = Уровень журналирования
settings-logs-location = Расположение файла журнала
settings-logs-retention = Срок хранения журналов
settings-logs-debug-overlay = Показывать отладочный оверлей
settings-logs-open-folder = Открыть папку журналов
settings-logs-export-bundle = Экспортировать пакет диагностики

# §8.25 Backup, Export, Reset.
settings-backup-export = Экспортировать настройки
settings-backup-import = Импортировать настройки
settings-backup-export-bookmarks = Экспортировать пакет закладок
settings-backup-import-bookmarks = Импортировать пакет закладок
settings-backup-reset-all = Сбросить все настройки к значениям по умолчанию

# §8.26 Locale.
settings-locale-current = Текущий язык
settings-locale-rtl-preview = Предпросмотр RTL
settings-locale-date-format = Формат даты
settings-locale-number-format = Формат чисел

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Лицензия
settings-about-credits = Благодарности
settings-about-notices = Уведомления об открытом ПО

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Мастер первого запуска
wizard-step-of-total = Шаг { $step } из { $total }
wizard-roots-hint = Добавьте папки или тома, которые Freally Sourcerer будет отслеживать. Это можно изменить позже в настройках индексов.
wizard-browse = Обзор…
wizard-roots-placeholder = …или вставьте путь
wizard-roots-add = Добавить
wizard-roots-remove = Удалить
wizard-roots-empty = Корневые папки ещё не настроены.
wizard-locale-hint = Freally Sourcerer доступен на 18 языках. Язык можно сменить позже.
wizard-theme-hint = Системная следует настройке оформления вашей ОС.
wizard-back = Назад
wizard-next = Далее

# Status bar polish.
statusbar-hotkey-hint = Горячая клавиша: { $hotkey }
statusbar-cycle-theme = Переключить тему
statusbar-indexed-suffix = проиндексировано

# Results / lenses.
lens-expand = Развернуть линзу
lens-collapse = Свернуть линзу
lens-no-matches = В этой линзе нет совпадений.

# Preview pane.
preview-header = Предпросмотр
preview-loading = Загрузка…
preview-select-file = Выберите файл для предпросмотра.
preview-unavailable = Предпросмотр недоступен

# Bookmarks.
bookmarks-label = ★ Закладки
bookmarks-empty-hint = Закладок пока нет. Нажмите Ctrl+D, чтобы сохранить текущий запрос.
bookmarks-organize-title = Упорядочить закладки
bookmarks-organize-empty = Закладок пока нет.
bookmarks-rename = Переименовать
bookmarks-close = Закрыть

# Settings tree extras.
settings-group-history = История
settings-group-privacy = Конфиденциальность и обновления
settings-group-logs = Журналы и отладка
settings-group-backup = Резервная копия, экспорт, сброс
settings-tree-custom-lens = Своя
settings-unsaved-changes = несохранённые изменения

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Закрыть
about-notices = Сведения о сторонних компонентах

# Connect endpoint dialog.

# UI panel.
ui-hint = Тема, интеграция с треем / строкой меню, поиск по мере ввода, плотность строк. Прямой паритет с voidtools-Everything плюс дополнения Freally Sourcerer, отмеченные (+).
ui-section-theme = Тема
ui-theme-system-default = Системная (по умолчанию)
ui-section-tray = Трей / строка меню
ui-section-search-behavior = Поведение поиска
ui-section-result-rows = Строки результатов
ui-single-click-system-default = Системные настройки (по умолчанию)
ui-single-click-always = Всегда одиночный клик
ui-single-click-always-double = Всегда двойной клик
ui-underline-always = Всегда
ui-underline-on-hover = При наведении
ui-underline-never = Никогда

# Home panel.
home-hint = Значения по умолчанию загружаются при запуске — каждый список может оставаться на «Использовать последнее значение» или закреплять фиксированное. Видимость линз / лимиты результатов — дополнения Freally Sourcerer (+).
home-section-match = Значения совпадения по умолчанию
home-section-search-sort = Значения поиска и сортировки по умолчанию
home-search-placeholder = По умолчанию пусто
home-section-index = Источник индекса
home-file-list-path = Путь к списку файлов
home-https-endpoint = URL конечной точки HTTPS API
home-endpoint-token = Токен (показан отпечаток)

# Backup panel.
backup-section-settings = Настройки (+)
backup-section-bookmarks = Закладки + свои экстракторы (+)
backup-section-reset = Сброс
backup-toast-exported = Настройки экспортированы в { $path }
backup-toast-export-failed = Сбой экспорта: { $error }
backup-toast-imported = Настройки импортированы
backup-toast-import-failed = Сбой импорта: { $error }
backup-toast-bookmarks-exported = Закладки экспортированы
backup-toast-bookmarks-export-failed = Сбой экспорта закладок: { $error }
backup-toast-bookmarks-imported = Закладки импортированы
backup-toast-bookmarks-import-failed = Сбой импорта закладок: { $error }
backup-confirm-reset = Сбросить все настройки к значениям по умолчанию? Это нельзя отменить (диалог останется открытым).
backup-confirm-import-commands = Этот файл настроек добавляет пользовательские команды, способные запускать программы на вашем компьютере: { $programs }. Импортировать их?
backup-toast-reset = Все настройки сброшены

# Keyboard panel.
keyboard-section-global = Глобальные горячие клавиши
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Команды
keyboard-placeholder-command = идентификатор команды (например, file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = История поиска
history-section-run = История запусков
history-section-privacy = Конфиденциальность (+)
history-record-filename = Записывать историю линзы имён файлов
history-record-content = Записывать историю линзы содержимого
history-record-audio = Записывать историю аудиолинзы
history-record-similarity = Записывать историю линзы сходства

# Locale panel.
locale-section-language = Язык (+)
locale-section-time-date = Время / дата (+)
locale-date-os = По умолчанию ОС
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Свой
locale-date-custom-format = Свой формат
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Числа (+)
locale-number-os = По умолчанию ОС
locale-number-custom = Свой
locale-thousands-sep = Разделитель тысяч
locale-decimal-sep = Десятичный разделитель

# Folders panel.
folders-hint = Дополнительные отслеживаемые папки помимо томов по умолчанию.
folders-list-title = Отслеживаемые папки
folders-empty = Папки ещё не добавлены.
folders-remove = Удалить
folders-section-title-dynamic = Настройки для { $path }
folders-section-schedule = Расписание пересканирования
folders-schedule-daily = Каждый день в ЧЧ:ММ
folders-schedule-hours = Каждые N часов
folders-schedule-minutes = Каждые N минут
folders-minutes = Минуты
folders-network-note = Папка на другом компьютере: у неё нет журнала изменений, который может читать этот ПК, поэтому она пересканируется по расписанию (каждые 30 минут, если вы не измените), а не отслеживается.
folders-schedule-never = Никогда
folders-hour = Час
folders-minute = Минута
folders-hours = Часы
folders-id-label = ID папки (только чтение)
folders-select-prompt = Выберите папку для настройки.
folders-section-extras = Дополнения Freally Sourcerer (+)
folders-extras-note = Пересканирование при выходе из сна включено по умолчанию в этой сборке; переключатель присоединится к элементам управления на уровне папок в этапе полировки фазы 13.

# Volumes panel.
volumes-hint = Кроссплатформенный аналог панелей NTFS / ReFS из voidtools-Everything. Автоопределяет NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Автодобавление
volumes-list-title = Обнаруженные тома
volumes-detecting = Обнаружение…
volumes-empty = Тома не обнаружены.
volumes-select-prompt = Выберите том для настройки.

# About panel polish.
about-section-version = Версия (+)
about-section-license = Лицензия (+)
about-license-text = Свободное программное обеспечение по лицензии GNU AGPL, версия 3. Коммерческая лицензия доступна по запросу.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Благодарности (+)
about-credits-inspired = Вдохновлено программой Everything от voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Репозиторий проекта

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Содержит команды для работы с Freally Sourcerer.
menu-file-new-window = Новое окно поиска
menu-file-open-list = Открыть список файлов…
menu-file-close-list = Закрыть список файлов
menu-file-close = Закрыть
menu-file-export-results = Экспортировать результаты…
menu-file-exit = Выход

# Edit menu.
menu-edit-hint = Содержит команды для редактирования результатов поиска.
menu-edit-cut = Вырезать
menu-edit-copy = Копировать
menu-edit-paste = Вставить
menu-edit-copy-to-folder = Копировать в папку…
menu-edit-move-to-folder = Переместить в папку…
menu-edit-select-all = Выделить всё
menu-edit-invert-selection = Инвертировать выделение
menu-edit-delete = Удалить…
menu-edit-select-dupes = Выбрать дубликаты
menu-edit-keep-oldest = Оставить самый старый
menu-edit-keep-newest = Оставить самый новый
menu-edit-keep-shortest = Оставить самый короткий путь
delete-confirm-bin-one = Переместить этот файл в корзину?
delete-confirm-bin-many = Переместить эти файлы ({ $count }) в корзину?
delete-confirm-trash-one = Переместить этот файл в корзину?
delete-confirm-trash-many = Переместить эти файлы ({ $count }) в корзину?
menu-edit-advanced = Дополнительно
menu-edit-copy-full-name = Копировать полное имя
menu-edit-copy-path = Копировать путь
menu-edit-copy-filename = Копировать имя файла
menu-edit-copy-as-json = Копировать как JSON
menu-edit-copy-with-metadata = Копировать с метаданными

# View menu.
menu-view-hint = Содержит команды для управления видом.
menu-view-filters = Фильтры
menu-view-preview = Предпросмотр
menu-view-status-bar = Строка состояния
menu-view-thumbs-xl = Очень крупные миниатюры
menu-view-thumbs-l = Крупные миниатюры
menu-view-thumbs-m = Средние миниатюры
menu-view-details = Таблица
menu-view-window-size = Размер окна
menu-view-window-size-hint = Содержит команды для изменения размера окна.
menu-view-window-small = Маленький
menu-view-window-medium = Средний
menu-view-window-large = Большой
menu-view-window-auto = Автоподбор
menu-view-zoom = Масштаб
menu-view-zoom-hint = Содержит команды для изменения размера шрифта и значков.
menu-view-zoom-in = Увеличить
menu-view-zoom-out = Уменьшить
menu-view-zoom-reset = Сбросить
menu-view-sort-by = Сортировать по
menu-view-sort-by-hint = Содержит команды для сортировки списка результатов.
menu-view-sort-name = Имя
menu-view-sort-path = Путь
menu-view-sort-size = Размер
menu-view-sort-ext = Расширение
menu-view-sort-type = Тип
menu-view-sort-modified = Дата изменения
menu-view-sort-attributes = Атрибуты
menu-view-sort-run-count = Число запусков
menu-view-sort-run-date = Дата запуска
menu-view-sort-length = Длительность
menu-view-sort-similarity = Оценка сходства
menu-view-sort-asc = По возрастанию
menu-view-sort-desc = По убыванию
menu-view-go-to = Перейти к
menu-view-refresh = Обновить
menu-view-theme = Тема
menu-view-theme-hint = Переключение между системной, светлой и тёмной темами.
menu-view-lenses = Линзы
menu-view-lenses-hint = Переключение видимости каждой линзы в списке результатов.
menu-view-on-top = Поверх всех
menu-view-on-top-hint = Содержит команды для удержания этого окна поверх других окон.
menu-view-on-top-never = Никогда
menu-view-on-top-always = Всегда
menu-view-on-top-while-searching = Во время поиска

# Search menu.
menu-search-hint = Содержит переключатели поиска.
menu-search-match-case = Учитывать регистр
menu-search-match-whole-word = Слово целиком
menu-search-match-path = Искать по пути
menu-search-match-diacritics = Учитывать диакритику
menu-search-enable-regex = Включить регулярные выражения
menu-search-advanced = Расширенный поиск…
menu-search-add-to-filters = Добавить в фильтры…
menu-search-organize-filters = Упорядочить фильтры…
menu-search-filter-everything = Everything
menu-search-filter-archive = Сжатые (архивы)
menu-search-filter-folder = Папка
menu-search-filter-custom = Свой фильтр…

# Bookmarks menu.
menu-bookmarks-hint = Содержит команды для работы с закладками.
menu-bookmarks-add = Добавить в закладки
menu-bookmarks-organize = Упорядочить закладки…

# Tools menu.
menu-tools-hint = Содержит команды инструментов.
menu-tools-connect = Подключиться к другому Sourcerer…
menu-tools-disconnect = Отключиться от другого Sourcerer
menu-tools-file-list-editor = Редактор списка файлов…
menu-tools-index-maintenance = Обслуживание индекса
menu-tools-index-maintenance-hint = Инструменты обслуживания индекса.
menu-tools-verify-index = Проверить индекс…
menu-tools-compact-index = Сжать индекс…
menu-tools-rebuild-index = Принудительно пересобрать индекс…
menu-tools-custom-extractor = Менеджер своих экстракторов…
menu-tools-custom-extractor-hint = Управление своими экстракторами в песочнице Wasm.
menu-tools-options = Параметры…

# Help menu.
menu-help-hint = Содержит команды справки.
menu-help-help = Справка Freally Sourcerer
menu-help-search-syntax = Синтаксис поиска
menu-help-regex-syntax = Синтаксис регулярных выражений
menu-help-audio-ref = Справочник модификаторов аудио
menu-help-similarity-ref = Справочник модификаторов сходства
menu-help-cli-options = Параметры командной строки
menu-help-website = Веб-сайт Freally Sourcerer
menu-help-check-updates = Проверить обновления…
menu-help-sponsor = Спонсировать / пожертвовать
menu-help-about = О программе Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Имя
column-path = Путь
column-size = Размер
column-modified = Изменён
column-type = Тип
column-ext = Расш.
column-sort-by = Сортировать по { $name }
column-resize = Изменить ширину столбца { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Поведение
section-rendering = Отрисовка
section-status-bar = Строка состояния
section-display-format = Формат отображения
section-loading-priority = Приоритет загрузки
section-compatibility = Совместимость
section-storage = Хранилище
section-index-fields = Поля индекса
section-maintenance = Обслуживание
section-logging = Журналирование
section-tools = Инструменты
section-privacy = Конфиденциальность
section-auto-update = Автообновление (+)
section-bind = Сервер
section-lens = Линза
section-budgets = Лимиты
section-other = Прочее
section-per-format-mode = Режим для каждого формата
section-loudness = Громкость
section-tuning = Тонкая настройка (+)
section-minhash-lsh = Параметры MinHash + LSH (+)
section-top-level = Верхний уровень
section-file-globs = Маски файлов
section-file-list-settings = Настройки выбранного списка файлов
section-editor-format = Редактор + формат (E + +)
section-api-server = Подключённые ПК
section-freally-extras = Дополнения Freally Sourcerer (+)
section-freally-additions = Дополнения Freally Sourcerer (+)
section-freally-extensions = Расширения Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Использовать последнее значение
opt-use-last-value-default = Использовать последнее значение (по умолчанию)
opt-low = Низкий
opt-normal-default = Обычный (по умолчанию)
opt-high = Высокий
opt-disabled = Отключено
opt-off = Выкл.
opt-on-battery = При работе от батареи
opt-always = Всегда
opt-clamp-default = Ограничивать (по умолчанию)
opt-wrap = Переносить
opt-none = Нет
opt-strict-refuse = Строгий (отклонять запросы при повреждении)
opt-lenient-warn = Мягкий (предупреждать, но выполнять)
opt-system-default = По умолчанию системы
opt-drag-select = Выделение перетаскиванием
opt-auto-binary = Авто (двоичный)
opt-auto-decimal = Авто (десятичный)

# Unit suffixes shown next to number inputs.
unit-days = дн.
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Немедленно
opt-lazy-default = Отложенно (по умолчанию)
opt-on = Вкл.
opt-on-default = Вкл. (по умолчанию)
opt-all = Все
opt-weekly = Еженедельно
opt-monthly = Ежемесячно
opt-name-asc = Имя по возр.
opt-name-desc = Имя по убыв.
opt-size-asc = Размер по возр.
opt-size-desc = Размер по убыв.
opt-modified-asc = Дата изменения по возр.
opt-modified-desc = Дата изменения по убыв.
opt-compact = Компактный
opt-comfortable = Свободный
opt-details = Таблица
opt-thumbnails = Миниатюры
opt-local-db-default = Локальная база данных (по умолчанию)
opt-file-list = Список файлов
opt-https-endpoint = Конечная точка HTTPS API
opt-right-default = Справа (по умолчанию)
opt-bottom = Снизу
opt-or-and-default = OR > AND (по умолчанию)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (по умолчанию)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = Истинный пик (4× передискретизация, по умолчанию)
opt-sample-peak = Пиковый отсчёт
opt-auto-per-doc = Авто (на документ)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (по умолчанию)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } копий · { $bytes }
dupe-group-same-contents = Одинаковое содержимое · { $size }
status-comparing-contents = Сравнение содержимого: { $done } из { $total } файлов
status-file-list = Список файлов: { $name }
status-file-list-truncated = Показаны первые 5000 записей
refine-label = В результатах
refine-input-label = Сузить текущие результаты
refine-placeholder = Введите, чтобы сузить, Enter — добавить
refine-count = { $shown } из { $total }
refine-remove-chip = Убрать уточнение { $term }
refine-clear = Очистить
refine-close = Закрыть панель уточнения
menu-search-within-results = Искать в результатах
ctx-menu-label = Действия с результатом
ctx-open = Открыть
ctx-reveal = Показать в файловом менеджере
ctx-view-hits = Показать совпадения в контексте
ctx-open-with = Открыть с помощью
ctx-open-with-none = Нет зарегистрированных приложений
ctx-loading = Загрузка…
ctx-copy-contents = Копировать содержимое
ctx-copy-as-file = Копировать как файл
ctx-copy-path-list = Копировать список путей
ctx-quote-lines = По одному в строке
ctx-quote-quoted = В кавычках
ctx-quote-space = Через пробел
ctx-quote-escaped = С экранированием для оболочки
ctx-terminal-here = Открыть терминал здесь
ctx-delete = Удалить…
verb-failed = Сбой { $verb }: { $error }
hitviewer-title = Совпадения в { $name }
hitviewer-no-matches = Совпадений нет
hitviewer-match-position = Совпадение { $current } из { $total }
hitviewer-prev = Назад
hitviewer-next = Вперёд
hitviewer-loading = Извлечение…
hitviewer-extractor = Извлечено средством { $id }
hitviewer-truncated = Документ сокращён для показа
hitviewer-keys = F3 далее · Shift+F3 назад · Esc закрыть
close = Закрыть
toast-dismiss = Скрыть
toast-file-list-opened = Открыт { $name } — записей: { $count }
toast-file-list-open-failed = Не удалось открыть список файлов: { $error }
toast-export-done = Экспортировано результатов: { $written } в формате { $format }
toast-export-lossy = Экспортировано { $written } из { $total } результатов в формате { $format }
toast-export-failed = Сбой экспорта: { $error }
toast-search-failed = Сбой поиска: { $error }
toast-new-window-failed = Не удалось открыть новое окно поиска: { $error }
toast-settings-save-failed = Не удалось сохранить настройки: { $error }
toast-settings-reset-failed = Не удалось восстановить значения по умолчанию: { $error }
toast-index-root-failed = Не удалось добавить { $path } в индекс: { $error }
report-button = Сообщить
report-unavailable = Не удалось открыть страницу отчёта.
report-crashed = В прошлый раз Freally Sourcerer неожиданно завершил работу.
report-dismiss = Скрыть
settings-privacy-reports = Отчёты об ошибках предлагаются только тогда, когда в Freally Sourcerer происходит ошибка или сбой. «Сообщить» открывает страницу отчёта на freallyproducts.com в вашем браузере и показывает, что именно содержит отчёт: где в приложении произошла ошибка, версию приложения и вашу ОС, а от каждого пути к файлу остаётся только имя файла. Ничего не отправляется, пока вы сами не отправите отчёт с этой страницы.
logs-crash-drills = Проверки отчёта о сбое
logs-simulate-crash = Смоделировать отчёт о сбое
logs-force-crash = Принудительно вызвать тестовый сбой и выйти
updates-check-now = Проверить обновления сейчас
updates-checking = Проверка…
updates-last-checked = Последняя проверка
updates-never-checked = Никогда
updates-current = У вас последняя версия ({ $current }).
updates-available = Доступна версия { $version }. У вас { $current }.
updates-confirm-title = Установить обновление
updates-confirm-body = Доступен Freally Sourcerer { $version }.\n\nУ вас { $current }. Закрыть Freally Sourcerer и установить новую версию сейчас?
updates-confirm-yes = Да, установить
updates-confirm-no = Не сейчас
updates-installing = Загрузка и установка { $version }… Freally Sourcerer будет закрыт.
updates-failed = Не удалось обновить: { $error }
updates-notes-heading = Что нового
toast-copied-paths = Скопировано путей: { $count }
toast-copied-contents = Скопировано содержимое { $name }
toast-copied-files = Скопировано файлов: { $count }
settings-node-custom-commands = Пользовательские команды
settings-custom-commands-hint = Добавленные здесь команды появляются в контекстном меню результатов. Используйте { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } и { "{" }ext{ "}" } в аргументах.
settings-custom-commands-empty = Пользовательских команд пока нет.
settings-custom-commands-unnamed = Команда без имени
settings-custom-commands-name = Название
settings-custom-commands-program = Программа
settings-custom-commands-args = Аргументы
settings-custom-commands-extensions = Только для расширений
settings-custom-commands-add = Добавить команду
did-you-mean-label = Возможно, вы имели в виду
menu-search-match-phonetic = Сопоставлять фонетику CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Состояние индекса…
health-title = Состояние индекса
health-loading = Чтение состояния индекса…
health-all-good = Все отслеживаемые расположения актуальны.
health-no-watched-roots = Ни одна папка ещё не индексируется.
health-col-volume = Расположение
health-col-status = Состояние
health-col-lag = Задержка
health-col-last-event = Последнее изменение
health-col-applied = Применено
health-col-dropped = Потеряно
health-col-queue = Очередь
health-status-live = В реальном времени
health-status-scan-only = Только сканирование
health-lag-value = { $last } мс (пик { $max } мс)
health-no-events-yet = Изменений пока нет
health-never = Никогда
health-ago = { $secs } с назад
health-legend = Задержка — время от изменения на диске до его появления в результатах. «Применено» считает проиндексированные события, объединённые события указаны в скобках.
health-extraction-untracked = Очередь извлечения содержимого пока не отслеживается.
health-extraction-backlog = Очередь извлечения содержимого: { $count }
health-fix-rebuild = Перестроить индекс
health-advice-journal-stream-reset = Операционная система сбросила поток изменений на { $root }. Изменения за это время отсутствуют в индексе — перестроение вернёт их.
health-advice-events-dropped = { $count } изменений на { $root } поступили быстрее, чем их удавалось проиндексировать, и были потеряны. Перестроение вернёт их.
health-advice-not-monitoring = Изменения на { $root } не отслеживаются, поэтому результаты обновляются только при повторном сканировании.
health-advice-high-lag = Изменения на { $root } появляются в результатах с задержкой до { $count } мс.
health-advice-queue-saturated = Очередь изменений для { $root } почти заполнена ({ $count } в ожидании); изменения могут начать теряться.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = не подключён — { $name }
results-similarity-score = сходство { $score }
results-offline-badge-title = Диск с этим файлом не подключён. Запись взята из каталога этого устройства, сохранённого Freally Sourcerer.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Отменить
menu-edit-redo = Повторить
menu-edit-bulk-rename = Переименовать…
rename-title = Переименовать { $count } выбранных
rename-find = Найти
rename-replace = Заменить на
rename-use-regex = Регулярное выражение
rename-ignore-case = Игнорировать регистр
rename-part = Применить к
rename-part-stem = Имя без расширения
rename-part-full = Всё имя файла
rename-case = Регистр
rename-case-none = Без изменений
rename-case-lower = нижний регистр
rename-case-upper = ВЕРХНИЙ РЕГИСТР
rename-case-title = Каждое Слово С Заглавной
rename-counter-start = Счётчик с
rename-hint = { "{" }n{ "}" } вставляет счётчик, { "{" }n:03{ "}" } дополняет его нулями. С регулярными выражениями $1 вставляет группу.
rename-col-before = До
rename-col-after = После
rename-col-status = Состояние
rename-status-ok = Будет переименован
rename-status-unchanged = Без изменений
rename-status-invalid = Недопустимое имя
rename-status-collision = Два файла получат одинаковое имя
rename-status-exists = Файл с таким именем уже есть
rename-invalid-empty = Имя окажется пустым
rename-invalid-path-separator = Имя не может содержать разделитель папок
rename-invalid-dot-name = Имя не может быть . или ..
rename-invalid-forbidden-character = Имя содержит недопустимый символ
rename-invalid-reserved-name = Имя зарезервировано операционной системой
rename-invalid-bad-pattern = Шаблон поиска недопустим
rename-summary = Будет переименовано { $count } файлов.
rename-blocked = Исправьте выделенные строки перед переименованием. До этого ничего не изменится.
rename-apply = Переименовать
rename-toast-done = Переименовано { $count } файлов
rename-nothing-selected = Сначала выберите результаты.
ops-toast-undone = Отменено — возвращено { $count } файлов
ops-toast-redone = Повторено — снова переименовано { $count } файлов
about-portable-on = Портативный режим включён
about-portable-hint = Индекс, настройки и закладки остаются в этой папке. На этот компьютер ничего не записывается.
settings-results-natural-sort = Естественная сортировка (file2 перед file10)
menu-search-ignore-punctuation = Игнорировать пунктуацию
menu-search-ignore-whitespace = Игнорировать пробелы
regex-builder-title = Конструктор регулярных выражений
regex-builder-placeholder = Введите шаблон, например ^отчёт-\d+
regex-builder-match-count = Совпадает { $matched } из { $total } показанных имён
regex-builder-no-results = Сначала выполните поиск — конструктор проверяет шаблон на именах с экрана.
regex-builder-cheatsheet = Шпаргалка
regex-builder-flavor-note = Синтаксис Rust. Без обратных ссылок и просмотра назад — поисковый движок их не поддерживает.
regex-builder-use = Использовать этот шаблон
regex-cheat-any = Любой один символ
regex-cheat-classes = Цифра, символ слова, пробел
regex-cheat-set = Один из набора или ни один из набора
regex-cheat-repeat = Ноль или больше, один или больше, необязательно
regex-cheat-count = Ровно, не менее или диапазон
regex-cheat-anchor = Начало и конец имени
regex-cheat-alt = Одно или другое
regex-cheat-inline-flag = Дальше игнорировать регистр
regex-cheat-noncapturing = Группировать без захвата
regex-cheat-escape = Экранировать специальный символ
quicklook-title = Большой предпросмотр
quicklook-position = { $at } из { $total }
quicklook-hint = Стрелки перемещают по результатам · Пробел или Esc закрывает
quicklook-open-native = Открыть в Быстром просмотре macOS
menu-view-sidebar = Боковая панель
sidebar-title = Боковая панель
sidebar-bookmarks = Закладки
sidebar-filters = Фильтры
sidebar-volumes = Тома
sidebar-recent = Недавние запросы
sidebar-no-bookmarks = Закладок пока нет
sidebar-no-volumes = Нет проиндексированных томов
sidebar-no-recent = Пока пусто
sidebar-clear-recent = Очистить
menu-tools-permission-health = Состояние доступа…
permissions-title = Состояние доступа
permissions-all-clear = Всё, что вы попросили проиндексировать, удалось прочитать.
permissions-summary = { $denied } папок не удалось прочитать из-за отказа в доступе, ещё { $other } не удалось по другим причинам. Файлы внутри них не попали в индекс и не появятся в результатах.
permissions-truncated = Ещё { $dropped } учтено, но не показано.
permissions-how-to-fix = Как это исправить
permissions-by-volume = Где
permissions-group-counts = { $denied } отказов · { $other } прочих
permissions-macos-granted = У Freally Sourcerer уже есть полный доступ к диску. Папки ниже защищены чем-то другим — проверьте их владельца и права.
permissions-macos-steps = macOS защищает эти папки, пока вы не предоставите полный доступ к диску. Откройте «Конфиденциальность и безопасность» → «Полный доступ к диску», включите Freally Sourcerer, закройте и снова откройте Freally Sourcerer и повторите сканирование.
permissions-macos-open-settings = Открыть настройки полного доступа к диску
permissions-macos-undetermined = Freally Sourcerer не смог определить, предоставлен ли уже полный доступ к диску, так что причина может быть иной.
permissions-linux-steps = Ваш пользователь не может прочитать эти пути. Проверьте владельца и права папки или смонтируйте файловую систему с правами, через которые ваша учётная запись может пройти. Для системных путей службе может потребоваться запуск с повышенными правами.
permissions-windows-steps = Правило доступа Windows запрещает вашей учётной записи. Откройте «Свойства» → «Безопасность» папки, чтобы увидеть правило, или запустите службу индексирования от имени пользователя, который может её читать.
permissions-generic-steps = Операционная система отказалась читать эти пути. Проверьте их права.
status-paths-skipped = пропущено папок: { $count }
media-open-externally = Открыть в системном плеере
media-play-pause = Воспроизвести или пауза
media-seek = Перемотка
media-loop = Повтор
media-volume = Громкость

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — линза свойств. Имена свойств выводятся из ключа реестра и не переводятся.
lens-property = Свойства
settings-lp-blurb = Читает заголовки файлов — размеры изображений, EXIF, авторов документов, архитектуру бинарных файлов — при первом запросе о файле и запоминает ответ, пока файл не изменится.
settings-lp-enable = Включить линзу свойств
settings-lp-budget = Лимит времени извлечения на файл
section-lp-groups = Группы свойств
section-lp-columns = Столбцы
settings-lp-auto-layouts = Автоматически менять столбцы при выборе одного типа
section-lp-sqlite = Базы SQLite
settings-lp-sqlite-blurb = Имена таблиц и столбцов индексируются всегда. Содержимое строк — только если включить это: база в папке загрузок содержит чьи-то данные приложения.
settings-lp-sqlite-rows = Индексировать первые строки текстовых столбцов
column-add = Добавить столбец
column-remove = Убрать столбец «{ $name }»
stats-title = Статистика результатов
stats-open-hint = Показать статистику этих результатов
stats-loading = Подсчёт…
stats-failed = Не удалось подсчитать эти результаты: { $error }
stats-truncated = Учтены первые 200 000 совпадений; все числа ниже — нижняя граница.
stats-files = Файлы
stats-folders = Папки
stats-total-bytes = Общий размер
stats-dupe-groups = Группы дубликатов
stats-dupe-freed = Освободится, если оставить по одному
stats-extremes = Крайние значения
stats-largest = Самый большой
stats-oldest = Самый старый
stats-newest = Самый новый
stats-by-kind = По типу
stats-by-extension = По расширению
yes = Да
no = Нет

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Ширина
property-height = Высота
property-dimensions = Размеры
property-aspect-ratio = Соотношение сторон
property-orientation = Ориентация
property-megapixels = Мегапиксели
property-bit-depth = Глубина цвета
property-color-space = Цветовое пространство
property-has-alpha = С прозрачностью
property-animated = Анимированное
property-frame-count = Число кадров
property-progressive = Прогрессивное
property-icc-profile = Профиль ICC
property-date-taken = Дата съёмки
property-camera-make = Производитель камеры
property-camera-model = Модель камеры
property-iso = ISO
property-aperture = Диафрагма
property-focal-length = Фокусное расстояние
property-flash = Вспышка
property-has-gps = С GPS
property-video-codec = Видеокодек
property-container = Контейнер
property-duration = Длительность
property-resolution = Разрешение
property-framerate = Частота кадров
property-video-bitrate = Битрейт видео
property-audio-tracks = Звуковые дорожки
property-subtitle-tracks = Дорожки субтитров
property-author = Автор
property-title = Название
property-subject = Тема
property-keywords = Ключевые слова
property-page-count = Число страниц
property-word-count = Число слов
property-created-with = Создано в
property-binary-type = Тип двоичного файла
property-product-name = Название продукта
property-company = Компания
property-file-version = Версия файла
property-product-version = Версия продукта
property-signature = Подпись
property-publisher = Издатель
property-package-name = Имя пакета
property-package-version = Версия пакета
property-package-arch = Архитектура пакета
property-package-vendor = Поставщик пакета
property-package-format = Формат пакета
property-bundle-id = Идентификатор пакета
property-link-target = Цель ярлыка
property-link-args = Аргументы ярлыка
property-link-type = Тип ярлыка
property-broken-link = Битый ярлык
property-entry-count = Число записей
property-compression-ratio = Степень сжатия
property-encrypted-archive = Зашифрованный архив
property-multi-volume = Многотомный
property-uncompressed-size = Размер без сжатия
property-font-family = Семейство шрифта
property-font-style = Начертание
property-font-weight = Насыщенность шрифта
property-glyph-count = Число глифов
property-font-scripts = Письменности
property-font-embedding = Встраивание
property-from = От
property-mail-to = Кому
property-mail-date = Дата отправки
property-attachment-count = Число вложений
property-message-count = Число писем
property-table-count = Число таблиц
property-table-names = Имена таблиц
property-column-names = Имена столбцов
property-row-count = Число строк
property-artist = Исполнитель
property-album-artist = Исполнитель альбома
property-album = Альбом
property-genre = Жанр
property-year = Год
property-track = Номер трека
property-composer = Композитор
property-loop = Петля
property-root-note = Основной тон
property-tempo = Темп
property-beats = Доли

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Лицензионное соглашение с конечным пользователем
eula-version = Версия { $version }
eula-intro = Ознакомьтесь с соглашением ниже. Его необходимо принять перед использованием Freally Sourcerer.
eula-scroll-hint = Прокрутите до конца, чтобы активировать «Принимаю».
eula-thanks = Спасибо за прочтение.
eula-agree = Принимаю
eula-decline = Отклонить и выйти
eula-error = Не удалось сохранить принятие: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Свернуть
titlebar-maximize = Развернуть
titlebar-restore = Свернуть в окно
titlebar-close = Закрыть

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Предпросмотр: { $name }
peek-play = Воспроизвести

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Теги…
ctx-note = Заметка…
ctx-add-to-collection = Добавить в коллекцию
ctx-new-collection = Новая коллекция…
ctx-remove-from-collection = Убрать из коллекции
tags-title-one = Теги для { $name }
tags-title-many = Теги для файлов: { $count }
tags-none = Тегов пока нет.
tags-remove = Убрать { $tag }
tags-keep = Оставить { $tag }
tags-add-label = Добавить теги
tags-add-placeholder = работа, срочно
tags-hint = Разделяйте теги запятыми. Теги хранятся рядом с индексом, никогда в файле.
note-title = Заметка к { $name }
note-label = Заметка
note-hint = Пустая заметка удаляет заметку.
collection-new-title = Новая коллекция
collection-rename-title = Переименовать { $name }
collection-name-label = Название
collection-name-quote = Название не может содержать двойные кавычки.
collection-delete-confirm = Удалить коллекцию { $name }? Её файлы останутся на месте.
sidebar-collections = Коллекции
sidebar-no-collections = Пока нет: щёлкните результат правой кнопкой и выберите «Добавить в коллекцию».
sidebar-collection-rename = Переименовать { $name }
sidebar-collection-delete = Удалить { $name }
annotation-failed = Не сохранено: { $error }
toast-tags-saved-one = Теги сохранены
toast-tags-saved-many = Теги сохранены для файлов: { $count }
toast-note-saved = Заметка сохранена
toast-note-removed = Заметка удалена
toast-added-to-collection = Добавлено в { $name }: { $count }
toast-removed-from-collection = Убрано из { $name }: { $count }
toast-collection-renamed = Новое название: { $name }
toast-collection-deleted = { $name } удалена

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Упорядочить макросы…
macros-title = Макросы
macros-hint = Макрос заменяет поиск: задайте ему здесь имя, затем введите это имя с двоеточием в поиске, например work:. Напишите $1$ в его поиске, чтобы он принимал одно значение, например by:lovelace.
macros-empty = Макросов пока нет.
macros-name = Название
macros-add = Добавить
macros-save = Сохранить
macros-edit = Изменить
macros-refused = Не сохранено: { $reason }
macros-query = Поиск

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Сохранить снимок…
menu-search-snapshots = Снимки…
snapshots-title = Снимки
snapshots-save-label = Сохранить поиск на экране как
snapshots-save = Сохранить снимок
snapshots-empty = Снимков пока нет.
snapshots-meta = Файлов: { $count } · снят { $date }
snapshots-compare = Сравнить с текущим
snapshots-since = С момента «{ $name }»
snapshots-added = Добавлено: { $count }
snapshots-gone = Исчезло: { $count }
snapshots-changed = Изменено: { $count }
snapshots-unchanged = С тех пор ничего не изменилось.
snapshots-refused = Не выполнено: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Следить за этим поиском…
monitors-title = Наблюдения
monitors-add-label = Следить за поиском на экране под именем
monitors-add = Следить
monitors-empty = Наблюдений пока нет.
monitors-new-count = Новых: { $count }
monitors-paused = Приостановлено, пока включён режим конфиденциальности
monitors-open = Открыть
monitors-opened = Новых с прошлого просмотра: { $count }
monitors-none-new = С прошлого просмотра ничего нового.
monitors-refused = Не выполнено: { $reason }
monitors-toast = { $name }: новых { $count }
sidebar-monitors = Наблюдения
sidebar-no-monitors = Нет наблюдений

## Build 9 (TASK-053): file hashes
checksum-ask = Чтобы найти эту контрольную сумму, нужно прочитать файлов: { $files } ({ $size }). Прочитать сейчас?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Поиск
tui-hint = ↑↓ перемещение · Tab следующая линза · Enter вывести путь · Esc выход
tui-type-to-search = Начните вводить для поиска
tui-searching = Поиск…
tui-no-matches = Ничего не найдено
tui-error = Индексатор не ответил: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Каталоги
catalogues-hint = Все диски, которые проиндексировал Sourcerer, подключённые или нет. Файлы отключённого диска по-прежнему находятся; переименуйте каталог, чтобы различать диски, или забудьте тот, который больше не подключите.
catalogues-empty = Пока не проиндексировано ни одного диска.
catalogues-online = Подключён
catalogues-offline = Не подключён
catalogues-name = Имя
catalogues-rename = Переименовать
catalogues-mount = Подключён в
catalogues-last-seen = Последний раз
catalogues-holds = Содержит
catalogues-totals = Файлы: { $files } · { $size }
catalogues-forget = Забыть…
catalogues-forget-plugged-in = Подключённый диск нельзя забыть.
catalogues-forget-confirm = Забыть «{ $name }»? Его файлы уйдут из индекса Sourcerer (файлы: { $files }, { $size }); файлов на самом диске это не коснётся. Если подключить его снова, он проиндексируется заново.
catalogues-forgotten = «{ $name }» забыт (файлы: { $files }).
catalogues-failed = Не удалось изменить каталоги: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Специальные возможности
a11y-hint = Цвета, несущие смысл, перекрашиваются для выбранного режима; у каждого смысла есть также слово или знак.
a11y-color-vision = Цветовое зрение
a11y-color-vision-none = Стандартное
a11y-color-vision-red-green = Красно-зелёное
a11y-color-vision-blue-yellow = Сине-жёлтое
a11y-color-vision-mono = Монохромное
a11y-contrast = Контраст
a11y-contrast-system = Как в системе
a11y-contrast-normal = Обычный
a11y-contrast-high = Высокий
a11y-motion = Анимация
a11y-motion-system = Как в системе
a11y-motion-on = Уменьшенная
a11y-motion-off = Полная
a11y-text-size = Размер текста

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Позвольте другим вашим ПК в той же домашней сети искать в индексе этого ПК. Они видят имена файлов и папок, где они лежат, их размер и дату, но никогда не содержимое файла. Войти может только ПК с частным сетевым адресом, у которого есть токен. Ничто не слушает, пока вы это не включите, и в сети ничего не объявляется.
lan-enable = Разрешить другим ПК искать на этом
lan-listening = Слушает { $address }.
lan-not-listening = Не слушает: { $error }
lan-off = Выключено: ничто не слушает.
lan-started = Теперь другие ПК могут искать на этом.
lan-fingerprint = Сертификат этого ПК (другой ПК покажет такой же при первом подключении):
lan-token-section = Токен
lan-token-once = Токен, показанный только один раз. Скопируйте его на другой ПК:
lan-token-copy = Копировать токен
lan-token-copied = Токен скопирован.
lan-token-kept = Токен задан. Он показывается только при создании: создайте новый, если он снова понадобится (старый тогда перестанет работать).
lan-token-none = Токен создаётся при первом включении.
lan-token-made = Создан новый токен; старый больше не работает.
lan-failed = Ошибка: { $error }
lan-remotes-intro = ПК, к которым подключался этот, и сертификат, который каждый показал в первый раз. Забудьте ПК, чтобы подключиться заново после того, как он создал новый сертификат.
lan-remotes-none = Пока нет. Инструменты › Подключиться к другому Sourcerer… подключает к одному.
lan-remotes-forget = Забыть
lan-remotes-forget-named = Забыть { $name }
lan-remotes-searched = сейчас в поиске
connect-title = Подключиться к другому Sourcerer
connect-address = Адрес:
connect-token = Токен:
connect-hint = Адрес другого ПК в вашей домашней сети, например 192.168.1.20 (добавьте :порт, если это не 7437), и токен из его Параметры › Поиск с другого ПК. Оставьте токен пустым для ПК, к которому вы уже подключались.
connect-go = Подключиться
connect-trust-question = Ответил этот сертификат. Сравните его с сертификатом в Параметры › Поиск с другого ПК на том ПК и подключайтесь, только если они совпадают:
connect-trust = Совпадают: подключиться
connect-connected = Теперь поиск на { $name }.
connect-error-address = Это не адрес.
connect-error-unreachable = Не удалось связаться: { $error }
connect-error-changed = Его сертификат изменился с прошлого подключения. Если тот ПК создал новый, забудьте его в Параметры › Другие ПК и подключитесь снова.
connect-error-token = Токен отклонён.
connect-error-tries = Слишком много неверных токенов: попробуйте через минуту.
connect-error-not-connected = Нет подключения к другому ПК.
connect-error-refused = Отказано: { $error }
results-remote-badge = на { $name }
results-remote-badge-title = Найдено на другом ПК: открывается там, а не здесь
remote-open-there = { $name } находится на { $pc }: откройте его на том ПК.
