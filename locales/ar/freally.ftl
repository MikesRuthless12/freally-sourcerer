# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = بحث واحد. كل المصادر. كل أنظمة التشغيل.
window-title = Freally Sourcerer
search-placeholder = بحث…
about-version = الإصدار { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = جاهز
status-indexed = تمت الفهرسة ({ $count } ملف)
status-indexing = جارٍ الفهرسة… { $done }/{ $total }
status-paused = متوقّف مؤقتًا
status-error = خطأ
status-result-count-one = نتيجة واحدة ({ $count })
status-result-count-many = { $count } نتيجة
status-selection = · { $count } محدّد
status-selection-size = المحدّد: { $size }
status-query-timing = الاستعلام: { $ms } مللي ثانية
status-endpoint-local = قاعدة بيانات محلية
status-endpoint-remote = البحث في { $name }

menu-file = ملف
menu-edit = تحرير
menu-view = عرض
menu-search = بحث
menu-bookmarks = الإشارات المرجعية
menu-tools = أدوات
menu-help = مساعدة

theme-system = النظام
theme-light = فاتح
theme-dark = داكن

lens-filename = اسم الملف
lens-content = المحتوى
lens-audio = الصوت
lens-similarity = التشابه
lens-similarity-section = ربما تقصد

parse-error-empty = اكتب استعلامًا للبدء.
parse-error-unknown = صيغة غير معروفة قرب هذا الموضع.

action-open = فتح
action-reveal = إظهار في المجلد
action-copy-path = نسخ المسار
action-copy-name = نسخ الاسم
action-delete = حذف

quick-filter-audio = صوت
quick-filter-video = فيديو
quick-filter-image = صورة
quick-filter-document = مستند
quick-filter-executable = ملف تنفيذي
quick-filter-archive = أرشيف

wizard-title = مرحبًا بك في Freally Sourcerer
wizard-step-roots = اختر ما تريد فهرسته
wizard-step-hotkey = اختر مفتاح اختصار عامًّا
wizard-step-locale = اختر لغتك
wizard-step-theme = اختر سمة
wizard-finish = إنهاء

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = الخيارات
settings-search-placeholder = البحث في الخيارات…
settings-restore-defaults = استعادة الإعدادات الافتراضية
settings-ok = موافق
settings-cancel = إلغاء
settings-apply = تطبيق

# Tree nav groups (PRD §8.1.1).
settings-group-general = عام
settings-group-indexes = الفهارس
settings-group-lenses = العدسات
settings-group-network = الشبكة

# Tree nav leaves.
settings-node-ui = الواجهة
settings-node-home = الرئيسية
settings-node-search = البحث
settings-node-results = النتائج
settings-node-view = العرض
settings-node-context-menu = قائمة السياق
settings-node-fonts-colors = الخطوط والألوان
settings-node-keyboard = لوحة المفاتيح
settings-node-history = السجل
settings-node-indexes-top = (المستوى الأعلى)
settings-node-volumes = وحدات التخزين
settings-node-folders = المجلدات
settings-node-file-lists = قوائم الملفات
settings-node-exclude = الاستبعاد
settings-node-https-server = البحث من جهاز آخر
settings-node-etp-api = أجهزة أخرى
settings-node-privacy = الخصوصية والتحديثات
settings-node-logs = السجلات والتصحيح
settings-node-backup = النسخ الاحتياطي والتصدير وإعادة التعيين
settings-node-locale = اللغة والمنطقة
settings-node-about = حول

# §8.2 General → UI.
settings-ui-theme = السمة
settings-ui-run-bg = التشغيل في الخلفية
settings-ui-run-bg-hint = إغلاق النافذة يُبقي Sourcerer يعمل في منطقة الإشعارات (يلزم رمزه هناك للعودة)؛ ملف › خروج يُنهيه.
settings-ui-show-tray = إظهار أيقونة شريط المهام / شريط القوائم
settings-ui-single-click-tray = نقرة واحدة على شريط المهام / شريط القوائم
settings-ui-new-window-from-tray = فتح نافذة جديدة من أيقونة شريط المهام
tray-show = إظهار Freally Sourcerer
settings-ui-new-window-on-launch = فتح نافذة جديدة عند تشغيل Freally Sourcerer
settings-ui-search-as-you-type = البحث أثناء الكتابة
settings-ui-select-on-mouse-click = تحديد البحث عند النقر بالفأرة
settings-ui-focus-on-activate = التركيز على البحث عند التنشيط
settings-ui-full-row-select = تحديد الصف بالكامل
settings-ui-single-click-open = الفتح بنقرة واحدة
settings-ui-underline-titles = تسطير عناوين الأيقونات
settings-ui-row-density = كثافة النتائج
settings-ui-row-density-compact = مضغوط (32 بكسل)
settings-ui-row-density-comfortable = مريح (44 بكسل)
settings-ui-show-timing-badges = إظهار شارات التوقيت لكل عدسة
settings-ui-anim-crossfade = تلاشٍ متحرّك بين السمات

# §8.3 General → Home.
settings-home-match-case = مطابقة حالة الأحرف
settings-home-match-whole-word = مطابقة الكلمة بالكامل
settings-home-match-path = مطابقة المسار
settings-home-match-diacritics = مطابقة التشكيل
settings-home-match-regex = مطابقة التعبير النمطي
settings-home-search = البحث (استعلام افتراضي مخصّص)
settings-home-filter = التصفية
settings-home-sort = الترتيب
settings-home-view = العرض
settings-home-index = الفهرس
settings-home-default-lens-visibility = الظهور الافتراضي للعدسات
settings-home-default-lens-result-limits = حدود النتائج الافتراضية للعدسات

# §8.4 General → Search.
settings-search-fast-ascii = بحث ASCII سريع
settings-search-mp-sep = مطابقة المسار عند احتواء مصطلح البحث على فاصل مسار
settings-search-mw-fn = مطابقة اسم الملف بالكامل عند استخدام أحرف البدل
settings-search-lit-ops = السماح بالعوامل الحرفية
settings-search-paren = السماح بالتجميع بالأقواس الدائرية
settings-search-env = توسيع متغيرات البيئة
settings-search-fwd-slash = استبدال الشرطات المائلة الأمامية بالخلفية
settings-search-precedence = أسبقية العوامل
settings-search-strict-everything = وضع صيغة Everything الصارم
settings-search-auto-regex = الكشف التلقائي عن التعبير النمطي
settings-search-mod-comp = إكمال المُعدِّلات
settings-search-parse-tree = إظهار شجرة التحليل عند التمرير

# §8.5 General → Results.
settings-results-hide-empty = إخفاء النتائج عند خلو البحث
settings-results-clear-on-search = مسح التحديد عند البحث
settings-results-close-on-execute = إغلاق النافذة عند التنفيذ
settings-results-dbl-path = فتح المسار بنقرة مزدوجة في عمود المسار
settings-results-auto-scroll = تمرير العرض تلقائيًا
settings-results-dquote-copy = النسخ بين علامتي اقتباس مزدوجتين كمسار
settings-results-no-ext-rename = عدم تحديد الامتداد عند إعادة التسمية
settings-results-sort-date-desc = ترتيب التاريخ تنازليًا أولًا
settings-results-sort-size-desc = ترتيب الحجم تنازليًا أولًا
settings-results-list-focus = التركيز على قائمة النتائج
settings-results-icon-prio = أولوية تحميل الأيقونات
settings-results-thumb-prio = أولوية تحميل الصور المصغّرة
settings-results-ext-prio = أولوية تحميل المعلومات الموسّعة
settings-results-group-by-lens = تجميع النتائج حسب العدسة
settings-results-snippet-inline = إظهار معاينة المقتطف ضمن السطر

# §8.6 General → View.
settings-view-double-buffer = تخزين مؤقت مزدوج
settings-view-alt-rows = تلوين الصفوف بالتناوب
settings-view-row-mouseover = إظهار تمرير الفأرة فوق الصف
settings-view-highlight-terms = إبراز مصطلحات البحث
settings-view-status-show-selected = إظهار العنصر المحدّد في شريط الحالة
settings-view-rc-with-sel = إظهار عدد النتائج مع عدد المحدّد
settings-view-status-show-size = إظهار الحجم في شريط الحالة
settings-view-tooltips = إظهار التلميحات
settings-view-update-on-scroll = تحديث العرض فور التمرير
settings-view-size-format = تنسيق الحجم
settings-view-selection-rect = مستطيل التحديد
settings-view-audio-badges = إظهار شارات LUFS / المرمّز / المدة على صفوف الصوت
settings-view-similarity-score = إظهار درجة التشابه على صفوف التشابه
settings-view-preview-pane = جزء المعاينة
settings-view-hover-preview = إظهار معاينة عند التمرير
settings-view-hover-delay = تُفتح معاينة التمرير بعد
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } ث
settings-view-hover-sound = تشغّل معاينة التمرير الصوت

# §8.7 General → Context Menu.
settings-context-menu-visibility = الظهور
settings-context-menu-show = إظهار
settings-context-menu-shift = الإظهار فقط عند الضغط على Shift
settings-context-menu-hide = إخفاء
settings-context-menu-command = ماكرو أوامر
settings-context-menu-open-folders = فتح (المجلدات)
settings-context-menu-open-files = فتح (الملفات)
settings-context-menu-open-path = فتح المسار
settings-context-menu-explore = استكشاف
settings-context-menu-explore-path = استكشاف المسار
settings-context-menu-copy-name = نسخ الاسم إلى الحافظة
settings-context-menu-copy-path = نسخ المسار إلى الحافظة
settings-context-menu-copy-full-name = نسخ الاسم الكامل إلى الحافظة
settings-context-menu-reveal = إظهار في Freally Sourcerer
settings-context-menu-send-to = إرسال إلى Freally Sourcerer (المسار)

# §8.8 General → Fonts & Colors.
settings-fc-font = الخط
settings-fc-size = الحجم
settings-fc-state-normal = عادي
settings-fc-state-highlighted = مُبرَز
settings-fc-state-current-sort = الترتيب الحالي
settings-fc-state-current-sort-h = الترتيب الحالي (مُبرَز)
settings-fc-state-selected = محدّد
settings-fc-state-selected-h = محدّد (مُبرَز)
settings-fc-state-inactive-selected = محدّد غير نشط
settings-fc-state-inactive-selected-h = محدّد غير نشط (مُبرَز)
settings-fc-foreground = المقدّمة
settings-fc-background = الخلفية
settings-fc-bold = عريض
settings-fc-italic = مائل
settings-fc-default = افتراضي
settings-fc-per-lens-accent = لون مميّز لكل عدسة
settings-fc-theme-inherit = قلب الألوان المخصّصة تلقائيًا عند تبديل السمة

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = مفتاح اختصار عام
settings-keyboard-hotkey-unavailable = { $chord } غير متاح: يستخدمه برنامج آخر أو النظام بالفعل.
settings-keyboard-new-window = مفتاح اختصار النافذة الجديدة
settings-keyboard-show-window = مفتاح اختصار إظهار النافذة
settings-keyboard-toggle-window = مفتاح اختصار تبديل النافذة
settings-keyboard-show-commands = إظهار الأوامر التي تحتوي على
settings-keyboard-add-chord = + إضافة تسلسل مفاتيح
settings-keyboard-remove-chord = إزالة

# §8.10 History.
settings-history-search-enable = تفعيل سجل البحث
settings-history-search-keep = الاحتفاظ بسجل البحث لمدة { $days } يوم
settings-history-run-enable = تفعيل سجل التشغيل
settings-history-run-keep = الاحتفاظ بسجل التشغيل لمدة { $days } يوم
settings-history-clear-now = مسح الآن
settings-history-privacy-mode = وضع الخصوصية
settings-history-per-lens = سجل لكل عدسة

# §8.11 Indexes (top-level).
settings-ix-database-location = موقع قاعدة البيانات
settings-ix-multiuser = اسم ملف قاعدة البيانات متعدّدة المستخدمين
settings-ix-compress = ضغط قاعدة البيانات
settings-ix-recent-changes = فهرسة التغييرات الأخيرة
settings-ix-file-size = فهرسة حجم الملف
settings-ix-fast-size-sort = ترتيب سريع حسب الحجم
settings-ix-folder-size = فهرسة حجم المجلد
settings-ix-fast-folder-size-sort = ترتيب سريع حسب حجم المجلد
settings-ix-date-created = فهرسة تاريخ الإنشاء
settings-ix-fast-date-created = ترتيب سريع حسب تاريخ الإنشاء
settings-ix-date-modified = فهرسة تاريخ التعديل
settings-ix-fast-date-modified = ترتيب سريع حسب تاريخ التعديل
settings-ix-date-accessed = فهرسة تاريخ الوصول
settings-ix-fast-date-accessed = ترتيب سريع حسب تاريخ الوصول
settings-ix-attributes = فهرسة السمات
settings-ix-fast-attributes = ترتيب سريع حسب السمات
settings-ix-fast-path-sort = ترتيب سريع حسب المسار
settings-ix-fast-extension-sort = ترتيب سريع حسب الامتداد
settings-ix-force-rebuild = فرض إعادة البناء
settings-ix-compact = ضغط الفهرس
settings-ix-verify = التحقّق من الفهرس
settings-ix-integrity-policy = سياسة سلامة الفهرس
settings-ix-memory-budget = ميزانية الذاكرة للمفهرس
settings-ix-throttle = تقييد الفهرسة في الخلفية

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = تضمين وحدات التخزين الثابتة الجديدة تلقائيًا
settings-vol-auto-removable = تضمين وحدات التخزين القابلة للإزالة الجديدة تلقائيًا
settings-vol-detected = وحدات التخزين المكتشفة
settings-vol-include = تضمين في الفهرس
settings-vol-include-only = التضمين فقط (glob/regex)
settings-vol-enable-usn = تفعيل سجل USN
settings-vol-enable-fsevents = تفعيل تدفق FSEvents
settings-vol-enable-inotify = تفعيل inotify (أو fanotify عند الترقية)
settings-vol-buffer = حجم مخزّن السجل المؤقت (KB)
settings-vol-allocation-delta = فرق التخصيص (KB)
settings-vol-load-recent = تحميل التغييرات الأخيرة من السجل عند بدء التشغيل
settings-vol-monitor = مراقبة التغييرات
settings-vol-recreate-journal = إعادة إنشاء السجل
settings-vol-reset-stream = إعادة تعيين تدفق FSEvents
settings-vol-upgrade-fanotify = الترقية إلى fanotify (polkit)
settings-vol-remove = إزالة

# §8.13 Indexes → Folders.
settings-folders-watched = المجلدات المراقَبة
settings-folders-add = إضافة…
settings-folders-rescan-now = إعادة الفحص الآن
settings-folders-rescan-all = إعادة فحص الكل الآن
settings-folders-monitor = محاولة مراقبة التغييرات
settings-folders-buffer = حجم المخزّن المؤقت
settings-folders-rescan-on-full = إعادة الفحص عند امتلاء المخزّن المؤقت

# §8.14 Indexes → File Lists.
settings-flists-add = إضافة…
settings-flists-monitor = مراقبة التغييرات
settings-flists-editor = محرّر قائمة الملفات…
settings-flists-format = تنسيق قائمة الملفات
settings-flists-format-text = نص (مسار واحد لكل سطر)
settings-flists-format-json = JSON (مع البيانات الوصفية)
settings-flists-format-srcb = حزمة Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = استبعاد الملفات والمجلدات المخفية
settings-exclude-system = استبعاد ملفات ومجلدات النظام
settings-exclude-list-en = تفعيل قائمة الاستبعاد
settings-exclude-folders = استبعاد المجلدات
settings-exclude-include-only-files = تضمين الملفات فقط (glob)
settings-exclude-files = استبعاد الملفات (glob)
settings-exclude-os-recommended = تطبيق الاستبعادات الموصى بها من نظام التشغيل
settings-exclude-by-class = الاستبعاد حسب فئة الامتداد

# §8.16 Lenses → Filename.
settings-lf-trigram = شدّة التصفية المسبقة بالثلاثيات
settings-lf-suffix-mem = ميزانية ذاكرة مصفوفة اللواحق
settings-lf-wildcard-limit = حدّ توسيع أحرف البدل
settings-lf-regex-timeout = مهلة التعبير النمطي

# §8.17 Lenses → Content.
settings-lc-enable = تفعيل عدسة المحتوى
settings-lc-time-budget = ميزانية الوقت لكل مستند
settings-lc-mem-ceiling = الحدّ الأقصى للذاكرة لكل مستند
settings-lc-snippet-len = طول المقتطف
settings-lc-stop-words = لغة كلمات التوقف
settings-lc-re-extract = إعادة الاستخراج عند تغيير الإعدادات
settings-lc-verify-blobs = التحقّق من اختبارات تجزئة كتل النص المستخرج عند القراءة

# §8.18 Lenses → Audio.
settings-la-enable = تفعيل عدسة الصوت
settings-la-lufs-ref = معيار مرجع LUFS
settings-la-peak-compute = حساب الذروة عبر
settings-la-silence-thresh = عتبة الصمت
settings-la-re-extract-modify = إعادة الاستخراج عند حدث التعديل

# §8.19 Lenses → Similarity.
settings-ls-enable = تفعيل عدسة التشابه
settings-ls-sig-size = حجم توقيع MinHash (k)
settings-ls-bands = نطاقات LSH
settings-ls-recall = عتبة الاستدعاء
settings-ls-result-cap = الحدّ الأقصى للنتائج

# §8.20 Lenses → Custom.
settings-custom-registry = السجلّ
settings-custom-trust = الثقة
settings-custom-refresh-hashes = تحديث التجزئات

# §8.21-§8.22 Network.
settings-net-bind = الاستماع على العنوان
settings-net-port = الاستماع على المنفذ
settings-net-token-regen = إنشاء رمز جديد

# §8.23 Privacy & Updates.
settings-privacy-auto-update = التحديث التلقائي
settings-privacy-prerelease = قناة الإصدارات الأولية
settings-privacy-network-policy = سياسة اتصالات الشبكة

# §8.24 Logs & Debug.
settings-logs-level = مستوى السجل
settings-logs-location = موقع ملف السجل
settings-logs-retention = الاحتفاظ بالسجل
settings-logs-debug-overlay = إظهار تراكب التصحيح
settings-logs-open-folder = فتح مجلد السجل
settings-logs-export-bundle = تصدير حزمة التشخيص

# §8.25 Backup, Export, Reset.
settings-backup-export = تصدير الإعدادات
settings-backup-import = استيراد الإعدادات
settings-backup-export-bookmarks = تصدير حزمة الإشارات المرجعية
settings-backup-import-bookmarks = استيراد حزمة الإشارات المرجعية
settings-backup-reset-all = إعادة تعيين كل الإعدادات إلى الافتراضي

# §8.26 Locale.
settings-locale-current = اللغة والمنطقة الحالية
settings-locale-rtl-preview = معاينة من اليمين إلى اليسار
settings-locale-date-format = تنسيق التاريخ
settings-locale-number-format = تنسيق الأرقام

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = الترخيص
settings-about-credits = شكر وتقدير
settings-about-notices = إشعارات المصادر المفتوحة

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = معالج التشغيل الأول
wizard-step-of-total = الخطوة { $step } من { $total }
wizard-roots-hint = أضف المجلدات أو وحدات التخزين التي تريد أن يراقبها Freally Sourcerer. يمكنك تغيير ذلك لاحقًا من إعدادات الفهارس.
wizard-browse = استعراض…
wizard-roots-placeholder = …أو الصق مسارًا
wizard-roots-add = إضافة
wizard-roots-remove = إزالة
wizard-roots-empty = لم تُضبط أي جذور بعد.
wizard-locale-hint = يتوفّر Freally Sourcerer بـ 18 لغة. يمكنك التبديل لاحقًا.
wizard-theme-hint = يتبع وضع النظام إعداد مظهر نظام التشغيل لديك.
wizard-back = رجوع
wizard-next = التالي

# Status bar polish.
statusbar-hotkey-hint = مفتاح الاختصار: { $hotkey }
statusbar-cycle-theme = تبديل السمة
statusbar-indexed-suffix = مفهرس

# Results / lenses.
lens-expand = توسيع العدسة
lens-collapse = طيّ العدسة
lens-no-matches = لا توجد مطابقات في هذه العدسة.

# Preview pane.
preview-header = معاينة
preview-loading = جارٍ التحميل…
preview-select-file = حدّد ملفًا لمعاينته.
preview-unavailable = لا تتوفّر معاينة

# Bookmarks.
bookmarks-label = ★ الإشارات المرجعية
bookmarks-empty-hint = لا توجد إشارات مرجعية بعد. اضغط Ctrl+D لحفظ الاستعلام الحالي.
bookmarks-organize-title = تنظيم الإشارات المرجعية
bookmarks-organize-empty = لا توجد إشارات مرجعية بعد.
bookmarks-rename = إعادة تسمية
bookmarks-close = إغلاق

# Settings tree extras.
settings-group-history = السجل
settings-group-privacy = الخصوصية والتحديثات
settings-group-logs = السجلات والتصحيح
settings-group-backup = النسخ الاحتياطي والتصدير وإعادة التعيين
settings-tree-custom-lens = مخصّص
settings-unsaved-changes = تغييرات غير محفوظة

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = حقوق النشر © 2026 Mike Weaver.
about-close = إغلاق
about-notices = إشعارات الأطراف الثالثة

# Connect endpoint dialog.

# UI panel.
ui-hint = السمة، تكامل شريط المهام / شريط القوائم، البحث أثناء الكتابة، كثافة الصفوف. تطابق مباشر مع voidtools-Everything إضافةً إلى إضافات Freally Sourcerer المميّزة بـ (+).
ui-section-theme = السمة
ui-theme-system-default = النظام (افتراضي)
ui-section-tray = شريط المهام / شريط القوائم
ui-section-search-behavior = سلوك البحث
ui-section-result-rows = صفوف النتائج
ui-single-click-system-default = إعدادات النظام (افتراضي)
ui-single-click-always = نقرة واحدة دائمًا
ui-single-click-always-double = نقرة مزدوجة دائمًا
ui-underline-always = دائمًا
ui-underline-on-hover = عند التمرير
ui-underline-never = أبدًا

# Home panel.
home-hint = إعدادات افتراضية تُحمَّل عند تشغيل التطبيق — يمكن لكل قائمة منسدلة أن تلتزم بـ "استخدام آخر قيمة" أو تثبيت قيمة ثابتة. ظهور العدسات / حدود النتائج من إضافات Freally Sourcerer (+).
home-section-match = إعدادات المطابقة الافتراضية
home-section-search-sort = إعدادات البحث والترتيب الافتراضية
home-search-placeholder = فارغ افتراضيًا
home-section-index = مصدر الفهرس
home-file-list-path = مسار قائمة الملفات
home-https-endpoint = رابط نقطة نهاية واجهة HTTPS API
home-endpoint-token = الرمز المميّز (تظهر البصمة)

# Backup panel.
backup-section-settings = الإعدادات (+)
backup-section-bookmarks = الإشارات المرجعية + المُستخرِجات المخصّصة (+)
backup-section-reset = إعادة التعيين
backup-toast-exported = تم تصدير الإعدادات إلى { $path }
backup-toast-export-failed = فشل التصدير: { $error }
backup-toast-imported = تم استيراد الإعدادات
backup-toast-import-failed = فشل الاستيراد: { $error }
backup-toast-bookmarks-exported = تم تصدير الإشارات المرجعية
backup-toast-bookmarks-export-failed = فشل تصدير الإشارات المرجعية: { $error }
backup-toast-bookmarks-imported = تم استيراد الإشارات المرجعية
backup-toast-bookmarks-import-failed = فشل استيراد الإشارات المرجعية: { $error }
backup-confirm-reset = إعادة تعيين كل الإعدادات إلى الافتراضي؟ لا يمكن التراجع عن ذلك (تبقى نافذة الحوار مفتوحة).
backup-confirm-import-commands = يضيف ملف الإعدادات هذا أوامر مخصصة يمكنها تشغيل برامج على جهازك: { $programs }. هل تريد استيرادها؟
backup-toast-reset = تمت إعادة تعيين كل الإعدادات

# Keyboard panel.
keyboard-section-global = مفاتيح الاختصار العامة
keyboard-placeholder-example = Super+Space
keyboard-section-commands = الأوامر
keyboard-placeholder-command = معرّف الأمر (مثل file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = سجل البحث
history-section-run = سجل التشغيل
history-section-privacy = الخصوصية (+)
history-record-filename = تسجيل سجل عدسة اسم الملف
history-record-content = تسجيل سجل عدسة المحتوى
history-record-audio = تسجيل سجل عدسة الصوت
history-record-similarity = تسجيل سجل عدسة التشابه

# Locale panel.
locale-section-language = اللغة (+)
locale-section-time-date = الوقت / التاريخ (+)
locale-date-os = افتراضي نظام التشغيل
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = مخصّص
locale-date-custom-format = تنسيق مخصّص
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = الأرقام (+)
locale-number-os = افتراضي نظام التشغيل
locale-number-custom = مخصّص
locale-thousands-sep = فاصل الآلاف
locale-decimal-sep = الفاصل العشري

# Folders panel.
folders-hint = مجلدات مراقَبة إضافية تتجاوز وحدات التخزين الافتراضية.
folders-list-title = المجلدات المراقَبة
folders-empty = لم تُضَف أي مجلدات بعد.
folders-remove = إزالة
folders-section-title-dynamic = إعدادات { $path }
folders-section-schedule = جدول إعادة الفحص
folders-schedule-daily = كل يوم في الساعة HH:MM
folders-schedule-hours = كل N ساعة
folders-schedule-minutes = كل N دقيقة
folders-minutes = الدقائق
folders-network-note = مجلد على جهاز آخر: ليس له سجل تغييرات يستطيع هذا الجهاز قراءته، لذا يُعاد فحصه حسب جدوله (كل 30 دقيقة ما لم تغيّر ذلك) ولا يُراقَب أبدًا.
folders-schedule-never = أبدًا
folders-hour = الساعة
folders-minute = الدقيقة
folders-hours = ساعات
folders-id-label = معرّف المجلد (للقراءة فقط)
folders-select-prompt = حدّد مجلدًا لتهيئته.
folders-section-extras = إضافات Freally Sourcerer (+)
folders-extras-note = إعادة الفحص عند الاستئناف من وضع السكون مفعّلة افتراضيًا في هذا الإصدار؛ سينضمّ المفتاح إلى عناصر التحكم على مستوى المجلد في تحسينات المرحلة 13.

# Volumes panel.
volumes-hint = نظير متعدّد المنصّات للوحات NTFS / ReFS في voidtools-Everything. يكتشف تلقائيًا NTFS / ReFS / exFAT / FAT32 (ويندوز)، وAPFS / HFS+ (ماك)، وext4 / Btrfs / ZFS / XFS / F2FS (لينكس).
volumes-section-auto-include = التضمين التلقائي
volumes-list-title = وحدات التخزين المكتشفة
volumes-detecting = جارٍ الاكتشاف…
volumes-empty = لم تُكتشف أي وحدات تخزين.
volumes-select-prompt = حدّد وحدة تخزين لتهيئتها.

# About panel polish.
about-section-version = الإصدار (+)
about-section-license = الترخيص (+)
about-license-text = برنامج حر بموجب رخصة GNU AGPL، الإصدار 3. يتوفر ترخيص تجاري عند الطلب.
about-license-spdx = SPDX: { $spdx }
about-section-credits = شكر وتقدير (+)
about-credits-inspired = مستوحى من Everything من voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = مستودع المشروع

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = يحتوي على أوامر للعمل مع Freally Sourcerer.
menu-file-new-window = نافذة بحث جديدة
menu-file-open-list = فتح قائمة ملفات…
menu-file-close-list = إغلاق قائمة الملفات
menu-file-close = إغلاق
menu-file-export-results = تصدير النتائج…
menu-file-exit = خروج

# Edit menu.
menu-edit-hint = يحتوي على أوامر لتحرير نتائج البحث.
menu-edit-cut = قص
menu-edit-copy = نسخ
menu-edit-paste = لصق
menu-edit-copy-to-folder = نسخ إلى مجلد…
menu-edit-move-to-folder = نقل إلى مجلد…
menu-edit-select-all = تحديد الكل
menu-edit-invert-selection = عكس التحديد
menu-edit-delete = حذف…
menu-edit-select-dupes = تحديد النسخ المكررة
menu-edit-keep-oldest = الإبقاء على الأقدم
menu-edit-keep-newest = الإبقاء على الأحدث
menu-edit-keep-shortest = الإبقاء على أقصر مسار
delete-confirm-bin-one = نقل هذا الملف إلى سلة المحذوفات؟
delete-confirm-bin-many = نقل هذه الملفات ({ $count }) إلى سلة المحذوفات؟
delete-confirm-trash-one = نقل هذا الملف إلى المهملات؟
delete-confirm-trash-many = نقل هذه الملفات ({ $count }) إلى المهملات؟
menu-edit-advanced = متقدّم
menu-edit-copy-full-name = نسخ الاسم الكامل
menu-edit-copy-path = نسخ المسار
menu-edit-copy-filename = نسخ اسم الملف
menu-edit-copy-as-json = نسخ كـ JSON
menu-edit-copy-with-metadata = نسخ مع البيانات الوصفية

# View menu.
menu-view-hint = يحتوي على أوامر للتحكّم في العرض.
menu-view-filters = عوامل التصفية
menu-view-preview = معاينة
menu-view-status-bar = شريط الحالة
menu-view-thumbs-xl = صور مصغّرة كبيرة جدًا
menu-view-thumbs-l = صور مصغّرة كبيرة
menu-view-thumbs-m = صور مصغّرة متوسطة
menu-view-details = تفاصيل
menu-view-window-size = حجم النافذة
menu-view-window-size-hint = يحتوي على أوامر لضبط حجم النافذة.
menu-view-window-small = صغير
menu-view-window-medium = متوسط
menu-view-window-large = كبير
menu-view-window-auto = ملاءمة تلقائية
menu-view-zoom = تكبير
menu-view-zoom-hint = يحتوي على أوامر لضبط حجم الخط والأيقونات.
menu-view-zoom-in = تكبير
menu-view-zoom-out = تصغير
menu-view-zoom-reset = إعادة تعيين
menu-view-sort-by = الترتيب حسب
menu-view-sort-by-hint = يحتوي على أوامر لترتيب قائمة النتائج.
menu-view-sort-name = الاسم
menu-view-sort-path = المسار
menu-view-sort-size = الحجم
menu-view-sort-ext = الامتداد
menu-view-sort-type = النوع
menu-view-sort-modified = تاريخ التعديل
menu-view-sort-attributes = السمات
menu-view-sort-run-count = عدد مرات التشغيل
menu-view-sort-run-date = تاريخ التشغيل
menu-view-sort-length = المدة
menu-view-sort-similarity = درجة التشابه
menu-view-sort-asc = تصاعدي
menu-view-sort-desc = تنازلي
menu-view-go-to = الانتقال إلى
menu-view-refresh = تحديث
menu-view-theme = السمة
menu-view-theme-hint = التبديل بين سمات النظام أو الفاتحة أو الداكنة.
menu-view-lenses = العدسات
menu-view-lenses-hint = تبديل ظهور كل عدسة في قائمة النتائج.
menu-view-on-top = في المقدّمة
menu-view-on-top-hint = يحتوي على أوامر لإبقاء هذه النافذة فوق النوافذ الأخرى.
menu-view-on-top-never = أبدًا
menu-view-on-top-always = دائمًا
menu-view-on-top-while-searching = أثناء البحث

# Search menu.
menu-search-hint = يحتوي على مفاتيح تبديل البحث.
menu-search-match-case = مطابقة حالة الأحرف
menu-search-match-whole-word = مطابقة الكلمة بالكامل
menu-search-match-path = مطابقة المسار
menu-search-match-diacritics = مطابقة التشكيل
menu-search-enable-regex = تفعيل التعبير النمطي
menu-search-advanced = بحث متقدّم…
menu-search-add-to-filters = إضافة إلى عوامل التصفية…
menu-search-organize-filters = تنظيم عوامل التصفية…
menu-search-filter-everything = الكل
menu-search-filter-archive = مضغوط (أرشيف)
menu-search-filter-folder = مجلد
menu-search-filter-custom = عامل تصفية مخصّص…

# Bookmarks menu.
menu-bookmarks-hint = يحتوي على أوامر للعمل مع الإشارات المرجعية.
menu-bookmarks-add = إضافة إلى الإشارات المرجعية
menu-bookmarks-organize = تنظيم الإشارات المرجعية…

# Tools menu.
menu-tools-hint = يحتوي على أوامر الأدوات.
menu-tools-connect = الاتصال بـ Sourcerer آخر…
menu-tools-disconnect = قطع الاتصال بـ Sourcerer الآخر
menu-tools-file-list-editor = محرّر قائمة الملفات…
menu-tools-index-maintenance = صيانة الفهرس
menu-tools-index-maintenance-hint = أدوات صيانة الفهرس.
menu-tools-verify-index = التحقّق من الفهرس…
menu-tools-compact-index = ضغط الفهرس…
menu-tools-rebuild-index = فرض إعادة بناء الفهرس…
menu-tools-custom-extractor = مدير المُستخرِجات المخصّصة…
menu-tools-custom-extractor-hint = إدارة المُستخرِجات المخصّصة المعزولة في بيئة Wasm.
menu-tools-options = الخيارات…

# Help menu.
menu-help-hint = يحتوي على أوامر المساعدة.
menu-help-help = مساعدة Freally Sourcerer
menu-help-search-syntax = صيغة البحث
menu-help-regex-syntax = صيغة التعبير النمطي
menu-help-audio-ref = مرجع مُعدِّلات الصوت
menu-help-similarity-ref = مرجع مُعدِّلات التشابه
menu-help-cli-options = خيارات سطر الأوامر
menu-help-website = موقع Freally Sourcerer
menu-help-check-updates = التحقّق من التحديثات…
menu-help-sponsor = رعاية / تبرّع
menu-help-about = حول Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = الاسم
column-path = المسار
column-size = الحجم
column-modified = آخر تعديل
column-type = النوع
column-ext = الامتداد
column-sort-by = الترتيب حسب { $name }
column-resize = تغيير حجم عمود { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = السلوك
section-rendering = العرض المرئي
section-status-bar = شريط الحالة
section-display-format = تنسيق العرض
section-loading-priority = أولوية التحميل
section-compatibility = التوافق
section-storage = التخزين
section-index-fields = حقول الفهرس
section-maintenance = الصيانة
section-logging = التسجيل
section-tools = الأدوات
section-privacy = الخصوصية
section-auto-update = التحديث التلقائي (+)
section-bind = الخادم
section-lens = العدسة
section-budgets = الميزانيات
section-other = أخرى
section-per-format-mode = الوضع لكل تنسيق
section-loudness = مستوى الصوت
section-tuning = الضبط (+)
section-minhash-lsh = معاملات MinHash + LSH (+)
section-top-level = المستوى الأعلى
section-file-globs = أنماط الملفات
section-file-list-settings = إعدادات قائمة الملفات المحدّدة
section-editor-format = المحرّر + التنسيق (E + +)
section-api-server = الأجهزة المتصل بها
section-freally-extras = إضافات Freally Sourcerer (+)
section-freally-additions = إضافات Freally Sourcerer (+)
section-freally-extensions = امتدادات Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = استخدام آخر قيمة
opt-use-last-value-default = استخدام آخر قيمة (افتراضي)
opt-low = منخفض
opt-normal-default = عادي (افتراضي)
opt-high = مرتفع
opt-disabled = معطّل
opt-off = إيقاف
opt-on-battery = عند العمل على البطارية
opt-always = دائمًا
opt-clamp-default = تثبيت (افتراضي)
opt-wrap = التفاف
opt-none = بلا
opt-strict-refuse = صارم (رفض الاستعلامات عند التلف)
opt-lenient-warn = متساهل (تحذير مع متابعة الاستعلام)
opt-system-default = افتراضي النظام
opt-drag-select = التحديد بالسحب
opt-auto-binary = تلقائي (ثنائي)
opt-auto-decimal = تلقائي (عشري)

# Unit suffixes shown next to number inputs.
unit-days = أيام
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = فوري
opt-lazy-default = كسول (افتراضي)
opt-on = تشغيل
opt-on-default = تشغيل (افتراضي)
opt-all = الكل
opt-weekly = أسبوعيًا
opt-monthly = شهريًا
opt-name-asc = الاسم تصاعديًا
opt-name-desc = الاسم تنازليًا
opt-size-asc = الحجم تصاعديًا
opt-size-desc = الحجم تنازليًا
opt-modified-asc = تاريخ التعديل تصاعديًا
opt-modified-desc = تاريخ التعديل تنازليًا
opt-compact = مضغوط
opt-comfortable = مريح
opt-details = تفاصيل
opt-thumbnails = صور مصغّرة
opt-local-db-default = قاعدة بيانات محلية (افتراضي)
opt-file-list = قائمة ملفات
opt-https-endpoint = نقطة نهاية واجهة HTTPS API
opt-right-default = يمين (افتراضي)
opt-bottom = أسفل
opt-or-and-default = OR > AND (افتراضي)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (افتراضي)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = أفلام البث (-23)
opt-true-peak = الذروة الحقيقية (إفراط أخذ العينات 4×، افتراضي)
opt-sample-peak = ذروة العينة
opt-auto-per-doc = تلقائي (لكل مستند)
opt-log-error = خطأ
opt-log-warn = تحذير
opt-log-info-default = معلومات (افتراضي)
opt-log-debug = تصحيح
opt-log-trace = تتبّع


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } نسخ · { $bytes }
dupe-group-same-contents = المحتوى نفسه · { $size }
status-comparing-contents = جارٍ مقارنة المحتويات: { $done } من { $total } ملفات
status-file-list = قائمة الملفات: { $name }
status-file-list-truncated = يتم عرض أول 5000 إدخال
refine-label = داخل النتائج
refine-input-label = تضييق النتائج الحالية
refine-placeholder = اكتب للتضييق، Enter للإضافة
refine-count = { $shown } من { $total }
refine-remove-chip = إزالة المرشّح { $term }
refine-clear = مسح
refine-close = إغلاق شريط التضييق
menu-search-within-results = البحث داخل النتائج
ctx-menu-label = إجراءات النتيجة
ctx-open = فتح
ctx-reveal = إظهار في مدير الملفات
ctx-view-hits = عرض التطابقات في سياقها
ctx-open-with = فتح باستخدام
ctx-open-with-none = لا توجد تطبيقات مسجّلة
ctx-loading = جارٍ التحميل…
ctx-copy-contents = نسخ المحتوى
ctx-copy-as-file = نسخ كملف
ctx-copy-path-list = نسخ قائمة المسارات
ctx-quote-lines = واحد في كل سطر
ctx-quote-quoted = بين علامتي اقتباس
ctx-quote-space = مفصولة بمسافات
ctx-quote-escaped = مهيّأة للصدفة
ctx-terminal-here = فتح طرفية هنا
ctx-delete = حذف…
verb-failed = فشل { $verb }: { $error }
hitviewer-title = التطابقات في { $name }
hitviewer-no-matches = لا توجد تطابقات
hitviewer-match-position = التطابق { $current } من { $total }
hitviewer-prev = السابق
hitviewer-next = التالي
hitviewer-loading = جارٍ الاستخراج…
hitviewer-extractor = مستخرَج بواسطة { $id }
hitviewer-truncated = تم اقتطاع المستند للعرض
hitviewer-keys = F3 التالي · Shift+F3 السابق · Esc إغلاق
close = إغلاق
toast-dismiss = إخفاء
toast-file-list-opened = تم فتح { $name } — { $count } إدخالاً
toast-file-list-open-failed = تعذّر فتح قائمة الملفات: { $error }
toast-export-done = تم تصدير { $written } نتيجة بصيغة { $format }
toast-export-lossy = تم تصدير { $written } من { $total } نتيجة بصيغة { $format }
toast-export-failed = فشل التصدير: { $error }
toast-search-failed = فشل البحث: { $error }
toast-new-window-failed = تعذّر فتح نافذة بحث جديدة: { $error }
toast-settings-save-failed = تعذّر حفظ الإعدادات: { $error }
toast-settings-reset-failed = تعذّرت استعادة الإعدادات الافتراضية: { $error }
toast-index-root-failed = تعذّرت إضافة { $path } إلى الفهرس: { $error }
report-button = الإبلاغ
report-unavailable = تعذّر فتح صفحة الإبلاغ.
report-crashed = توقّف Freally Sourcerer بشكل غير متوقع في المرة السابقة.
report-dismiss = تجاهل
settings-privacy-reports = لا تُعرض تقارير الأخطاء إلا عندما يواجه Freally Sourcerer خطأً أو يتوقف عن العمل. يفتح زر «الإبلاغ» صفحة الإبلاغ على freallyproducts.com في متصفحك ويعرض بالضبط ما يحمله التقرير: موضع الخطأ في التطبيق، وإصدار التطبيق، ونظام التشغيل لديك، مع اختصار كل مسار ملف إلى اسم الملف وحده. لا يُرسل أي شيء ما لم ترسله بنفسك من تلك الصفحة.
logs-crash-drills = تدريبات تقارير التعطل
logs-simulate-crash = محاكاة تقرير تعطل
logs-force-crash = فرض تعطل تجريبي والخروج
updates-check-now = التحقق من التحديثات الآن
updates-checking = جارٍ التحقق…
updates-last-checked = آخر تحقق
updates-never-checked = أبدًا
updates-current = أنت تستخدم أحدث إصدار ({ $current }).
updates-available = الإصدار { $version } متاح. أنت تستخدم { $current }.
updates-confirm-title = تثبيت التحديث
updates-confirm-body = الإصدار { $version } من Freally Sourcerer متاح.\n\nأنت تستخدم { $current }. هل تريد إغلاق Freally Sourcerer وتثبيت الإصدار الجديد الآن؟
updates-confirm-yes = نعم، ثبّته
updates-confirm-no = ليس الآن
updates-installing = جارٍ تنزيل وتثبيت { $version }… سيُغلق Freally Sourcerer.
updates-failed = فشل التحديث: { $error }
updates-notes-heading = الجديد
toast-copied-paths = تم نسخ { $count } مسار
toast-copied-contents = تم نسخ محتوى { $name }
toast-copied-files = تم نسخ { $count } ملف
settings-node-custom-commands = أوامر مخصّصة
settings-custom-commands-hint = تظهر الأوامر التي تضيفها هنا في قائمة النقر بالزر الأيمن على النتائج. استخدم { "{" }path{ "}" } و{ "{" }dir{ "}" } و{ "{" }name{ "}" } و{ "{" }stem{ "}" } و{ "{" }ext{ "}" } في الوسائط.
settings-custom-commands-empty = لا توجد أوامر مخصّصة بعد.
settings-custom-commands-unnamed = أمر بلا اسم
settings-custom-commands-name = الاسم
settings-custom-commands-program = البرنامج
settings-custom-commands-args = الوسائط
settings-custom-commands-extensions = لهذه الامتدادات فقط
settings-custom-commands-add = إضافة أمر
did-you-mean-label = هل تقصد
menu-search-match-phonetic = مطابقة صوتيات CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = حالة الفهرس…
health-title = حالة الفهرس
health-loading = جارٍ قراءة حالة الفهرس…
health-all-good = كل المواقع المراقَبة محدَّثة.
health-no-watched-roots = لا تتم فهرسة أي مجلد بعد.
health-col-volume = الموقع
health-col-status = الحالة
health-col-lag = التأخر
health-col-last-event = آخر تغيير
health-col-applied = المطبَّق
health-col-dropped = المُهمَل
health-col-queue = الطابور
health-status-live = مباشر
health-status-scan-only = فحص فقط
health-lag-value = { $last } مللي ثانية (الذروة { $max } مللي ثانية)
health-no-events-yet = لا تغييرات بعد
health-never = أبدًا
health-ago = قبل { $secs } ثانية
health-legend = التأخر هو الزمن بين حدوث تغيير على القرص وظهوره في النتائج. «المطبَّق» يَعُدّ الأحداث المفهرسة، والأحداث المدمجة بين قوسين.
health-extraction-untracked = لا يجري بعد تتبع تراكم استخراج المحتوى.
health-extraction-backlog = تراكم استخراج المحتوى: { $count }
health-fix-rebuild = إعادة بناء الفهرس
health-advice-journal-stream-reset = تخلّص نظام التشغيل من تدفق التغييرات على { $root }. التغييرات التي حدثت في تلك الأثناء غير موجودة في الفهرس — وإعادة البناء تستعيدها.
health-advice-events-dropped = وصل { $count } تغييرًا على { $root } أسرع مما يمكن فهرسته فأُهمِلت. إعادة البناء تستعيدها.
health-advice-not-monitoring = لا يجري تتبع التغييرات على { $root }، لذا لا تتحدث النتائج إلا عند إعادة فحص المجلد.
health-advice-high-lag = تستغرق التغييرات على { $root } حتى { $count } مللي ثانية لتظهر في النتائج.
health-advice-queue-saturated = طابور التغييرات لـ { $root } شبه ممتلئ ({ $count } في الانتظار)؛ وقد تبدأ التغييرات في الإهمال.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = غير متصل — { $name }
results-similarity-score = التشابه { $score }
results-offline-badge-title = محرك الأقراص الذي يوجد به هذا الملف غير متصل. جاء هذا الإدخال من فهرس Freally Sourcerer المحفوظ لذلك الجهاز.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = تراجع
menu-edit-redo = إعادة
menu-edit-bulk-rename = إعادة تسمية…
rename-title = إعادة تسمية { $count } عنصرًا محددًا
rename-find = بحث
rename-replace = استبدال بـ
rename-use-regex = تعبير نمطي
rename-ignore-case = تجاهل حالة الأحرف
rename-part = تطبيق على
rename-part-stem = الاسم دون الامتداد
rename-part-full = اسم الملف كاملاً
rename-case = حالة الأحرف
rename-case-none = دون تغيير
rename-case-lower = أحرف صغيرة
rename-case-upper = أحرف كبيرة
rename-case-title = أول كل كلمة كبير
rename-counter-start = بدء العدّاد من
rename-hint = استخدم { "{" }n{ "}" } لعدّاد و{ "{" }n:03{ "}" } لملئه بالأصفار. مع التعابير النمطية يُدرج ‎$1‎ مجموعة التقاط.
rename-col-before = قبل
rename-col-after = بعد
rename-col-status = الحالة
rename-status-ok = ستتم إعادة التسمية
rename-status-unchanged = دون تغيير
rename-status-invalid = اسم غير صالح
rename-status-collision = سيحمل ملفان الاسم نفسه
rename-status-exists = يوجد ملف بهذا الاسم بالفعل
rename-invalid-empty = سيصبح الاسم فارغًا
rename-invalid-path-separator = لا يمكن أن يحتوي الاسم على فاصل مجلدات
rename-invalid-dot-name = لا يمكن أن يكون الاسم . أو ..
rename-invalid-forbidden-character = يحتوي الاسم على حرف غير مسموح به
rename-invalid-reserved-name = الاسم محجوز من نظام التشغيل
rename-invalid-bad-pattern = نمط البحث غير صالح
rename-summary = ستتم إعادة تسمية { $count } ملفًا.
rename-blocked = صحّح الصفوف المميّزة قبل إعادة التسمية. لن يتغيّر شيء حتى ذلك الحين.
rename-apply = إعادة تسمية
rename-toast-done = أُعيدت تسمية { $count } ملفًا
rename-nothing-selected = اختر بعض النتائج أولاً.
ops-toast-undone = تم التراجع — أُعيد { $count } ملفًا
ops-toast-redone = تمت الإعادة — أُعيدت تسمية { $count } ملفًا
about-portable-on = الوضع المحمول مُفعَّل
about-portable-hint = يبقى الفهرس والإعدادات والإشارات المرجعية في هذا المجلد. لا يُكتب أي شيء على هذا الحاسوب.
settings-results-natural-sort = ترتيب طبيعي (‏file2 قبل ‏file10)
menu-search-ignore-punctuation = تجاهل علامات الترقيم
menu-search-ignore-whitespace = تجاهل المسافات
regex-builder-title = منشئ التعبيرات النمطية
regex-builder-placeholder = اكتب نمطًا، مثل ‏^تقرير-\d+
regex-builder-match-count = يطابق { $matched } من { $total } من الأسماء المعروضة
regex-builder-no-results = ابحث أولًا — يختبر المنشئ نمطك على الأسماء الظاهرة على الشاشة.
regex-builder-cheatsheet = ورقة مرجعية
regex-builder-flavor-note = صياغة Rust. لا مراجع خلفية ولا نظر أمامي أو خلفي — محرك البحث لا يدعمها.
regex-builder-use = استخدم هذا النمط
regex-cheat-any = أي حرف واحد
regex-cheat-classes = رقم، حرف كلمة، مسافة
regex-cheat-set = واحد من المجموعة، أو لا شيء منها
regex-cheat-repeat = صفر أو أكثر، واحد أو أكثر، اختياري
regex-cheat-count = بالضبط، على الأقل، أو مدى
regex-cheat-anchor = بداية الاسم ونهايته
regex-cheat-alt = أحدهما أو الآخر
regex-cheat-inline-flag = تجاهل حالة الأحرف من هنا
regex-cheat-noncapturing = تجميع دون التقاط
regex-cheat-escape = تخليص حرف خاص
quicklook-title = المعاينة الكبيرة
quicklook-position = { $at } من { $total }
quicklook-hint = مفاتيح الأسهم تتنقل بين النتائج · المسافة أو Esc للإغلاق
quicklook-open-native = افتح في نظرة سريعة من macOS
menu-view-sidebar = الشريط الجانبي
sidebar-title = الشريط الجانبي
sidebar-bookmarks = الإشارات المرجعية
sidebar-filters = عوامل التصفية
sidebar-volumes = وحدات التخزين
sidebar-recent = عمليات البحث الأخيرة
sidebar-no-bookmarks = لا توجد إشارات مرجعية بعد
sidebar-no-volumes = لا توجد وحدات تخزين مفهرسة
sidebar-no-recent = لا شيء بعد
sidebar-clear-recent = مسح
menu-tools-permission-health = حالة الأذونات…
permissions-title = حالة الأذونات
permissions-all-clear = كل ما طلبت من Freally Sourcerer فهرسته كان قابلًا للقراءة.
permissions-summary = تعذّرت قراءة { $denied } مجلدًا بسبب رفض الوصول، وأخفق { $other } لأسباب أخرى. الملفات داخلها ليست في الفهرس ولن تظهر في النتائج.
permissions-truncated = وجرى إحصاء { $dropped } أخرى دون إدراجها.
permissions-how-to-fix = كيفية الإصلاح
permissions-by-volume = أين
permissions-group-counts = { $denied } مرفوض · { $other } غير ذلك
permissions-macos-granted = لدى Freally Sourcerer بالفعل وصول كامل إلى القرص. المجلدات أدناه محمية بشيء آخر — تحقّق من مالكها وأذوناتها.
permissions-macos-steps = يحمي macOS هذه المجلدات حتى تمنح الوصول الكامل إلى القرص. افتح الخصوصية والأمان ← الوصول الكامل إلى القرص، فعّل Freally Sourcerer، ثم أغلق Freally Sourcerer وأعد فتحه وأعد الفحص.
permissions-macos-open-settings = افتح إعدادات الوصول الكامل إلى القرص
permissions-macos-undetermined = لم يستطع Freally Sourcerer تحديد ما إذا كان الوصول الكامل إلى القرص ممنوحًا بالفعل، لذا قد لا تكون هذه هي المشكلة.
permissions-linux-steps = لا يستطيع مستخدمك قراءة هذه المسارات. تحقّق من مالك المجلد ووضعه، أو ركّب نظام الملفات بأذونات يستطيع حسابك اجتيازها. قد تتطلب فهرسة مسارات النظام تشغيل الخدمة بامتيازات مرتفعة.
permissions-windows-steps = قاعدة وصول في Windows ترفض حسابك. افتح خصائص المجلد ← الأمان لمعرفة القاعدة المطبَّقة، أو شغّل خدمة الفهرسة بمستخدم يستطيع قراءتها.
permissions-generic-steps = رفض نظام التشغيل قراءة هذه المسارات. تحقّق من أذوناتها.
status-paths-skipped = تم تخطي { $count } مجلدًا
media-open-externally = افتح في مشغل النظام
media-play-pause = تشغيل أو إيقاف مؤقت
media-seek = تقديم
media-loop = تكرار
media-volume = مستوى الصوت

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — عدسة الخصائص. أسماء الخصائص نفسها مشتقة من مفتاح السجل ولا تُترجم.
lens-property = الخصائص
settings-lp-blurb = يقرأ ترويسات الملفات — أبعاد الصور وبيانات EXIF ومؤلفي المستندات ومعمارية البرامج — عند أول استعلام يسأل عن الملف، ثم يخزّن النتيجة حتى يتغيّر الملف.
settings-lp-enable = تفعيل عدسة الخصائص
settings-lp-budget = حدّ زمني لاستخراج كل ملف
section-lp-groups = مجموعات الخصائص
section-lp-columns = الأعمدة
settings-lp-auto-layouts = تبديل الأعمدة تلقائيًا عند اختيار نوع واحد
section-lp-sqlite = قواعد بيانات SQLite
settings-lp-sqlite-blurb = تُفهرس أسماء الجداول والأعمدة دائمًا. أما محتويات الصفوف فلا تُفهرس إلا إذا فعّلت هذا الخيار — فقاعدة البيانات في مجلد التنزيلات هي بيانات تطبيق يخصّ أحدهم.
settings-lp-sqlite-rows = فهرسة أوائل صفوف الأعمدة النصية
column-add = إضافة عمود
column-remove = إزالة عمود { $name }
stats-title = إحصاءات النتائج
stats-open-hint = عرض إحصاءات هذه النتائج
stats-loading = جارٍ التلخيص…
stats-failed = تعذّر تلخيص هذه النتائج: { $error }
stats-truncated = جرى عدّ أول 200000 نتيجة؛ كل رقم أدناه هو حدّ أدنى.
stats-files = الملفات
stats-folders = المجلدات
stats-total-bytes = الحجم الإجمالي
stats-dupe-groups = مجموعات النسخ المكررة
stats-dupe-freed = المساحة المحررة بالإبقاء على واحد من كل مجموعة
stats-extremes = القيم القصوى
stats-largest = الأكبر
stats-oldest = الأقدم
stats-newest = الأحدث
stats-by-kind = حسب النوع
stats-by-extension = حسب الامتداد
yes = نعم
no = لا

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = العرض
property-height = الارتفاع
property-dimensions = الأبعاد
property-aspect-ratio = نسبة العرض إلى الارتفاع
property-orientation = الاتجاه
property-megapixels = ميغابكسل
property-bit-depth = عمق البت
property-color-space = فضاء الألوان
property-has-alpha = بشفافية
property-animated = متحركة
property-frame-count = عدد الإطارات
property-progressive = تدريجية
property-icc-profile = ملف تعريف ICC
property-date-taken = تاريخ الالتقاط
property-camera-make = الشركة المصنّعة للكاميرا
property-camera-model = طراز الكاميرا
property-iso = ISO
property-aperture = فتحة العدسة
property-focal-length = البعد البؤري
property-flash = الفلاش
property-has-gps = بموقع GPS
property-video-codec = ترميز الفيديو
property-container = الحاوية
property-duration = المدة
property-resolution = الدقة
property-framerate = معدل الإطارات
property-video-bitrate = معدل بت الفيديو
property-audio-tracks = المسارات الصوتية
property-subtitle-tracks = مسارات الترجمة
property-author = المؤلف
property-title = العنوان
property-subject = الموضوع
property-keywords = الكلمات المفتاحية
property-page-count = عدد الصفحات
property-word-count = عدد الكلمات
property-created-with = أُنشئ باستخدام
property-binary-type = نوع الملف التنفيذي
property-product-name = اسم المنتج
property-company = الشركة
property-file-version = إصدار الملف
property-product-version = إصدار المنتج
property-signature = التوقيع
property-publisher = الناشر
property-package-name = اسم الحزمة
property-package-version = إصدار الحزمة
property-package-arch = معمارية الحزمة
property-package-vendor = مورّد الحزمة
property-package-format = تنسيق الحزمة
property-bundle-id = معرّف الحزمة
property-link-target = هدف الاختصار
property-link-args = وسائط الاختصار
property-link-type = نوع الاختصار
property-broken-link = اختصار معطوب
property-entry-count = عدد العناصر
property-compression-ratio = نسبة الضغط
property-encrypted-archive = أرشيف مشفّر
property-multi-volume = متعدد الأجزاء
property-uncompressed-size = الحجم غير المضغوط
property-font-family = عائلة الخط
property-font-style = نمط الخط
property-font-weight = سماكة الخط
property-glyph-count = عدد الحروف
property-font-scripts = أنظمة الكتابة
property-font-embedding = التضمين
property-from = من
property-mail-to = إلى
property-mail-date = تاريخ الإرسال
property-attachment-count = عدد المرفقات
property-message-count = عدد الرسائل
property-table-count = عدد الجداول
property-table-names = أسماء الجداول
property-column-names = أسماء الأعمدة
property-row-count = عدد الصفوف
property-artist = الفنان
property-album-artist = فنان الألبوم
property-album = الألبوم
property-genre = النوع
property-year = السنة
property-track = رقم المقطع
property-composer = الملحّن
property-loop = حلقة
property-root-note = النغمة الأساسية
property-tempo = الإيقاع
property-beats = النبضات

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = اتفاقية ترخيص المستخدم النهائي
eula-version = الإصدار { $version }
eula-intro = يرجى مراجعة الاتفاقية أدناه. يجب قبولها قبل استخدام Freally Sourcerer.
eula-scroll-hint = مرّر إلى النهاية لتفعيل "أوافق".
eula-thanks = شكرًا لقراءتك.
eula-agree = أوافق
eula-decline = الرفض والخروج
eula-error = تعذّر تسجيل القبول: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = تصغير
titlebar-maximize = تكبير
titlebar-restore = استعادة للأسفل
titlebar-close = إغلاق

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = معاينة { $name }
peek-play = تشغيل

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = الوسوم…
ctx-note = ملاحظة…
ctx-add-to-collection = إضافة إلى مجموعة
ctx-new-collection = مجموعة جديدة…
ctx-remove-from-collection = إزالة من المجموعة
tags-title-one = وسوم { $name }
tags-title-many = وسوم { $count } ملفات
tags-none = لا وسوم بعد.
tags-remove = إزالة { $tag }
tags-keep = إبقاء { $tag }
tags-add-label = إضافة وسوم
tags-add-placeholder = عمل، عاجل
tags-hint = افصل الوسوم بفواصل. تُحفظ الوسوم بجانب الفهرس، وليس في الملف أبدًا.
note-title = ملاحظة على { $name }
note-label = ملاحظة
note-hint = الملاحظة الفارغة تزيل الملاحظة.
collection-new-title = مجموعة جديدة
collection-rename-title = إعادة تسمية { $name }
collection-name-label = الاسم
collection-name-quote = لا يمكن أن يحتوي الاسم على علامة اقتباس مزدوجة.
collection-delete-confirm = حذف المجموعة { $name }؟ تبقى ملفاتها في أماكنها.
sidebar-collections = المجموعات
sidebar-no-collections = لا شيء بعد: انقر نقرًا يمينيًا على نتيجة، ثم إضافة إلى مجموعة.
sidebar-collection-rename = إعادة تسمية { $name }
sidebar-collection-delete = حذف { $name }
annotation-failed = لم يُحفظ: { $error }
toast-tags-saved-one = حُفظت الوسوم
toast-tags-saved-many = حُفظت الوسوم على { $count } ملفات
toast-note-saved = حُفظت الملاحظة
toast-note-removed = أُزيلت الملاحظة
toast-added-to-collection = أُضيف { $count } إلى { $name }
toast-removed-from-collection = أُزيل { $count } من { $name }
toast-collection-renamed = الاسم الجديد: { $name }
toast-collection-deleted = حُذفت { $name }

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = تنظيم وحدات الماكرو…
macros-title = وحدات الماكرو
macros-hint = يحلّ الماكرو محلّ بحث: سمّه هنا، ثم اكتب اسمه متبوعًا بنقطتين في أي بحث، مثل work:. اكتب $1$ في بحثه ليأخذ قيمة واحدة، مثل by:lovelace.
macros-empty = لا توجد وحدات ماكرو بعد.
macros-name = الاسم
macros-add = إضافة
macros-save = حفظ
macros-edit = تعديل
macros-refused = لم تُحفظ: { $reason }
macros-query = بحث

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = حفظ لقطة…
menu-search-snapshots = اللقطات…
snapshots-title = اللقطات
snapshots-save-label = احفظ البحث المعروض باسم
snapshots-save = حفظ اللقطة
snapshots-empty = لا توجد لقطات بعد.
snapshots-meta = الملفات: { $count } · التُقطت { $date }
snapshots-compare = قارن بالآن
snapshots-since = منذ «{ $name }»
snapshots-added = أُضيفت: { $count }
snapshots-gone = اختفت: { $count }
snapshots-changed = تغيّرت: { $count }
snapshots-unchanged = لم يتغيّر شيء منذ ذلك الحين.
snapshots-refused = لم يتم: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = مراقبة هذا البحث…
monitors-title = المراقبات
monitors-add-label = راقب البحث المعروض باسم
monitors-add = مراقبة
monitors-empty = لا توجد مراقبات بعد.
monitors-new-count = الجديدة: { $count }
monitors-paused = متوقفة مؤقتًا ما دام وضع الخصوصية مفعّلًا
monitors-open = فتح
monitors-opened = الجديدة منذ آخر نظرة: { $count }
monitors-none-new = لا جديد منذ آخر نظرة.
monitors-refused = لم يتم: { $reason }
monitors-toast = { $name }: { $count } جديدة
sidebar-monitors = المراقبات
sidebar-no-monitors = لا مراقبات

## Build 9 (TASK-053): file hashes
checksum-ask = يتطلّب العثور على هذا المجموع الاختباري قراءة { $files } ملفًا ({ $size }). هل تُقرأ الآن؟

# The terminal interface (`freally tui`, Build 12).
tui-prompt = بحث
tui-hint = ↑↓ تنقّل · Tab العدسة التالية · Enter اطبع المسار · Esc خروج
tui-type-to-search = اكتب للبحث
tui-searching = جارٍ البحث…
tui-no-matches = لا توجد نتائج
tui-error = لم يُجب المفهرس: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = الفهارس
catalogues-hint = كل قرص فهرسه Sourcerer، موصولًا كان أم لا. تبقى ملفات القرص المفصول قابلة للعثور عليها؛ أعد تسمية فهرس لتمييز الأقراص، أو انسَ قرصًا لن تصله مجددًا.
catalogues-empty = لم يُفهرس أي قرص بعد.
catalogues-online = موصول
catalogues-offline = غير موصول
catalogues-name = الاسم
catalogues-rename = إعادة التسمية
catalogues-mount = نقطة التركيب
catalogues-last-seen = آخر ظهور
catalogues-holds = يحتوي
catalogues-totals = الملفات: { $files } · { $size }
catalogues-forget = نسيان…
catalogues-forget-plugged-in = لا يمكن نسيان قرص موصول.
catalogues-forget-confirm = نسيان «{ $name }»؟ تخرج ملفاته من فهرس Sourcerer (الملفات: { $files }، { $size })؛ ولا تُمسّ الملفات على القرص. وإن وُصل مجددًا فُهرس من جديد.
catalogues-forgotten = نُسي «{ $name }» (الملفات: { $files }).
catalogues-failed = تعذّر تغيير الفهارس: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = إمكانية الوصول
a11y-hint = يُعاد تلوين الألوان ذات المعنى وفق الوضع الذي تختاره؛ ولكل معنى كلمة أو علامة أيضًا.
a11y-color-vision = رؤية الألوان
a11y-color-vision-none = قياسي
a11y-color-vision-red-green = أحمر-أخضر
a11y-color-vision-blue-yellow = أزرق-أصفر
a11y-color-vision-mono = أحادي اللون
a11y-contrast = التباين
a11y-contrast-system = اتّباع النظام
a11y-contrast-normal = عادي
a11y-contrast-high = عالٍ
a11y-motion = الحركة
a11y-motion-system = اتّباع النظام
a11y-motion-on = مخفّضة
a11y-motion-off = كاملة
a11y-text-size = حجم النص

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = اسمح لأجهزتك الأخرى على شبكة المنزل نفسها بالبحث في فهرس هذا الجهاز. ترى أسماء الملفات والمجلدات ومواضعها وأحجامها وتواريخها، ولا ترى أبدًا ما بداخل الملف. لا يدخل إلا جهاز على عنوان شبكة خاصة يملك الرمز. لا شيء يستمع حتى تشغّله، ولا يُعلَن عن شيء على الشبكة.
lan-enable = السماح لأجهزة أخرى بالبحث في هذا الجهاز
lan-listening = يستمع على { $address }.
lan-not-listening = لا يستمع: { $error }
lan-off = متوقف: لا شيء يستمع.
lan-started = يمكن الآن لأجهزة أخرى البحث في هذا الجهاز.
lan-fingerprint = شهادة هذا الجهاز (يعرض الجهاز الآخر الشهادة نفسها عند أول اتصال):
lan-token-section = الرمز
lan-token-once = الرمز، معروض هذه المرة فقط. انسخه إلى الجهاز الآخر:
lan-token-copy = نسخ الرمز
lan-token-copied = تم نسخ الرمز.
lan-token-kept = تم تعيين رمز. لا يُعرض إلا عند إنشائه: أنشئ رمزًا جديدًا إذا احتجت إليه مرة أخرى (ويتوقف القديم عندها عن العمل).
lan-token-none = يُنشأ رمز عند أول تشغيل.
lan-token-made = تم إنشاء رمز جديد؛ لم يعد القديم يعمل.
lan-failed = فشل: { $error }
lan-remotes-intro = الأجهزة التي اتصل بها هذا الجهاز، والشهادة التي عرضها كل منها أول مرة. انسَ جهازًا لتتصل به من جديد بعد أن ينشئ شهادة جديدة.
lan-remotes-none = لا يوجد بعد. أدوات › الاتصال بـ Sourcerer آخر… يتصل بأحدها.
lan-remotes-forget = نسيان
lan-remotes-forget-named = نسيان { $name }
lan-remotes-searched = قيد البحث الآن
connect-title = الاتصال بـ Sourcerer آخر
connect-address = العنوان:
connect-token = الرمز:
connect-hint = عنوان الجهاز الآخر على شبكة منزلك، مثل 192.168.1.20 (أضف :المنفذ إن لم يكن 7437)، والرمز المعروض في الخيارات › البحث من جهاز آخر عليه. اترك الرمز فارغًا لجهاز اتصلت به من قبل.
connect-go = اتصال
connect-trust-question = أجابت هذه الشهادة. قارنها بالشهادة في الخيارات › البحث من جهاز آخر على ذلك الجهاز، ولا تتصل إلا إذا تطابقتا:
connect-trust = متطابقتان: اتصال
connect-connected = يجري الآن البحث في { $name }.
connect-error-address = هذا ليس عنوانًا.
connect-error-unreachable = تعذّر الوصول إليه: { $error }
connect-error-changed = تغيّرت شهادته منذ آخر اتصال. إن أنشأ ذلك الجهاز شهادة جديدة، فانسَه في الخيارات › أجهزة أخرى ثم اتصل مجددًا.
connect-error-token = رُفض الرمز.
connect-error-tries = رموز خاطئة كثيرة جدًا: حاول مجددًا بعد دقيقة.
connect-error-not-connected = غير متصل بجهاز آخر.
connect-error-refused = رفض: { $error }
results-remote-badge = على { $name }
results-remote-badge-title = وُجد على جهاز آخر: يُفتح على ذلك الجهاز، لا هنا
remote-open-there = { $name } على { $pc }: افتحه على ذلك الجهاز.
