# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = 一次搜索，搜遍所有来源，畅行所有系统。
window-title = Freally Sourcerer
search-placeholder = 搜索…
about-version = 版本 { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = 就绪
status-indexed = 已建立索引（{ $count } 个文件）
status-indexing = 正在建立索引… { $done }/{ $total }
status-paused = 已暂停
status-error = 错误
status-result-count-one = { $count } 个结果
status-result-count-many = { $count } 个结果
status-selection = · 已选择 { $count } 项
status-selection-size = 已选择：{ $size }
status-query-timing = 查询：{ $ms } 毫秒
status-endpoint-local = 本地数据库
status-endpoint-remote = 正在搜索 { $name }

menu-file = 文件
menu-edit = 编辑
menu-view = 视图
menu-search = 搜索
menu-bookmarks = 书签
menu-tools = 工具
menu-help = 帮助

theme-system = 跟随系统
theme-light = 浅色
theme-dark = 深色

lens-filename = 文件名
lens-content = 内容
lens-audio = 音频
lens-similarity = 相似度
lens-similarity-section = 您可能要找

parse-error-empty = 输入查询内容以开始。
parse-error-unknown = 此处附近存在无法识别的语法。

action-open = 打开
action-reveal = 在文件夹中显示
action-copy-path = 复制路径
action-copy-name = 复制名称
action-delete = 删除

quick-filter-audio = 音频
quick-filter-video = 视频
quick-filter-image = 图像
quick-filter-document = 文档
quick-filter-executable = 可执行文件
quick-filter-archive = 压缩包

wizard-title = 欢迎使用 Freally Sourcerer
wizard-step-roots = 选择要建立索引的内容
wizard-step-hotkey = 设置全局热键
wizard-step-locale = 选择语言
wizard-step-theme = 选择主题
wizard-finish = 完成

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = 选项
settings-search-placeholder = 搜索选项…
settings-restore-defaults = 恢复默认值
settings-ok = 确定
settings-cancel = 取消
settings-apply = 应用

# Tree nav groups (PRD §8.1.1).
settings-group-general = 常规
settings-group-indexes = 索引
settings-group-lenses = 透镜
settings-group-network = 网络

# Tree nav leaves.
settings-node-ui = 界面
settings-node-home = 主页
settings-node-search = 搜索
settings-node-results = 结果
settings-node-view = 视图
settings-node-context-menu = 右键菜单
settings-node-fonts-colors = 字体与颜色
settings-node-keyboard = 键盘
settings-node-history = 历史记录
settings-node-indexes-top = （顶层）
settings-node-volumes = 卷
settings-node-folders = 文件夹
settings-node-file-lists = 文件列表
settings-node-exclude = 排除
settings-node-https-server = 从另一台电脑搜索
settings-node-etp-api = 其他电脑
settings-node-privacy = 隐私与更新
settings-node-logs = 日志与调试
settings-node-backup = 备份、导出与重置
settings-node-locale = 区域设置
settings-node-about = 关于

# §8.2 General → UI.
settings-ui-theme = 主题
settings-ui-run-bg = 在后台运行
settings-ui-run-bg-hint = 关闭窗口后，Sourcerer 会在托盘中继续运行（需要托盘图标才能回来）；文件 › 退出 可将其关闭。
settings-ui-show-tray = 显示托盘 / 菜单栏图标
settings-ui-single-click-tray = 单击托盘 / 菜单栏
settings-ui-new-window-from-tray = 从托盘图标打开新窗口
tray-show = 显示 Freally Sourcerer
settings-ui-new-window-on-launch = 启动 Freally Sourcerer 时打开新窗口
settings-ui-search-as-you-type = 边输入边搜索
settings-ui-select-on-mouse-click = 鼠标单击时选择搜索内容
settings-ui-focus-on-activate = 激活时聚焦搜索框
settings-ui-full-row-select = 整行选择
settings-ui-single-click-open = 单击打开
settings-ui-underline-titles = 为图标标题添加下划线
settings-ui-row-density = 结果密度
settings-ui-row-density-compact = 紧凑（32 px）
settings-ui-row-density-comfortable = 舒适（44 px）
settings-ui-show-timing-badges = 显示各透镜的耗时标记
settings-ui-anim-crossfade = 主题切换淡入淡出动画

# §8.3 General → Home.
settings-home-match-case = 区分大小写
settings-home-match-whole-word = 全字匹配
settings-home-match-path = 匹配路径
settings-home-match-diacritics = 匹配变音符号
settings-home-match-regex = 匹配正则表达式
settings-home-search = 搜索（自定义默认查询）
settings-home-filter = 筛选
settings-home-sort = 排序
settings-home-view = 视图
settings-home-index = 索引
settings-home-default-lens-visibility = 默认透镜可见性
settings-home-default-lens-result-limits = 默认透镜结果上限

# §8.4 General → Search.
settings-search-fast-ascii = 快速 ASCII 搜索
settings-search-mp-sep = 当搜索词包含路径分隔符时匹配路径
settings-search-mw-fn = 使用通配符时匹配完整文件名
settings-search-lit-ops = 允许字面运算符
settings-search-paren = 允许圆括号分组
settings-search-env = 展开环境变量
settings-search-fwd-slash = 将正斜杠替换为反斜杠
settings-search-precedence = 运算符优先级
settings-search-strict-everything = 严格 Everything 语法模式
settings-search-auto-regex = 自动检测正则表达式
settings-search-mod-comp = 修饰符自动补全
settings-search-parse-tree = 悬停时显示语法分析树

# §8.5 General → Results.
settings-results-hide-empty = 搜索为空时隐藏结果
settings-results-clear-on-search = 搜索时清除选择
settings-results-close-on-execute = 执行后关闭窗口
settings-results-dbl-path = 在路径列中双击打开路径
settings-results-auto-scroll = 自动滚动视图
settings-results-dquote-copy = 复制时为路径加双引号
settings-results-no-ext-rename = 重命名时不选中扩展名
settings-results-sort-date-desc = 按日期排序时默认降序
settings-results-sort-size-desc = 按大小排序时默认降序
settings-results-list-focus = 结果列表焦点
settings-results-icon-prio = 图标加载优先级
settings-results-thumb-prio = 缩略图加载优先级
settings-results-ext-prio = 扩展信息加载优先级
settings-results-group-by-lens = 按透镜分组结果
settings-results-snippet-inline = 内联显示片段预览

# §8.6 General → View.
settings-view-double-buffer = 双重缓冲
settings-view-alt-rows = 隔行换色
settings-view-row-mouseover = 显示鼠标悬停行
settings-view-highlight-terms = 高亮显示搜索词
settings-view-status-show-selected = 在状态栏中显示选中项
settings-view-rc-with-sel = 同时显示结果数与选中数
settings-view-status-show-size = 在状态栏中显示大小
settings-view-tooltips = 显示工具提示
settings-view-update-on-scroll = 滚动后立即更新显示
settings-view-size-format = 大小格式
settings-view-selection-rect = 框选矩形
settings-view-audio-badges = 在音频行显示 LUFS / 编解码器 / 时长标记
settings-view-similarity-score = 在相似度行显示相似度得分
settings-view-preview-pane = 预览窗格
settings-view-hover-preview = 悬停时显示预览
settings-view-hover-delay = 悬停预览打开前等待
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } 秒
settings-view-hover-sound = 悬停预览播放声音

# §8.7 General → Context Menu.
settings-context-menu-visibility = 可见性
settings-context-menu-show = 显示
settings-context-menu-shift = 仅在按住 Shift 时显示
settings-context-menu-hide = 隐藏
settings-context-menu-command = 命令宏
settings-context-menu-open-folders = 打开（文件夹）
settings-context-menu-open-files = 打开（文件）
settings-context-menu-open-path = 打开路径
settings-context-menu-explore = 浏览
settings-context-menu-explore-path = 浏览路径
settings-context-menu-copy-name = 将名称复制到剪贴板
settings-context-menu-copy-path = 将路径复制到剪贴板
settings-context-menu-copy-full-name = 将完整名称复制到剪贴板
settings-context-menu-reveal = 在 Freally Sourcerer 中显示
settings-context-menu-send-to = 发送到 Freally Sourcerer（路径）

# §8.8 General → Fonts & Colors.
settings-fc-font = 字体
settings-fc-size = 大小
settings-fc-state-normal = 正常
settings-fc-state-highlighted = 高亮
settings-fc-state-current-sort = 当前排序
settings-fc-state-current-sort-h = 当前排序（高亮）
settings-fc-state-selected = 已选中
settings-fc-state-selected-h = 已选中（高亮）
settings-fc-state-inactive-selected = 非活动已选中
settings-fc-state-inactive-selected-h = 非活动已选中（高亮）
settings-fc-foreground = 前景色
settings-fc-background = 背景色
settings-fc-bold = 粗体
settings-fc-italic = 斜体
settings-fc-default = 默认
settings-fc-per-lens-accent = 各透镜强调色
settings-fc-theme-inherit = 切换主题时自动翻转自定义颜色

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = 全局热键
settings-keyboard-hotkey-unavailable = 无法使用 { $chord }：其他程序或系统已占用该组合键。
settings-keyboard-new-window = 新建窗口热键
settings-keyboard-show-window = 显示窗口热键
settings-keyboard-toggle-window = 切换窗口热键
settings-keyboard-show-commands = 显示包含以下内容的命令
settings-keyboard-add-chord = + 添加组合键
settings-keyboard-remove-chord = 移除

# §8.10 History.
settings-history-search-enable = 启用搜索历史记录
settings-history-search-keep = 保留搜索历史记录 { $days } 天
settings-history-run-enable = 启用运行历史记录
settings-history-run-keep = 保留运行历史记录 { $days } 天
settings-history-clear-now = 立即清除
settings-history-privacy-mode = 隐私模式
settings-history-per-lens = 各透镜历史记录

# §8.11 Indexes (top-level).
settings-ix-database-location = 数据库位置
settings-ix-multiuser = 多用户数据库文件名
settings-ix-compress = 压缩数据库
settings-ix-recent-changes = 为最近的更改建立索引
settings-ix-file-size = 为文件大小建立索引
settings-ix-fast-size-sort = 快速按大小排序
settings-ix-folder-size = 为文件夹大小建立索引
settings-ix-fast-folder-size-sort = 快速按文件夹大小排序
settings-ix-date-created = 为创建日期建立索引
settings-ix-fast-date-created = 快速按创建日期排序
settings-ix-date-modified = 为修改日期建立索引
settings-ix-fast-date-modified = 快速按修改日期排序
settings-ix-date-accessed = 为访问日期建立索引
settings-ix-fast-date-accessed = 快速按访问日期排序
settings-ix-attributes = 为属性建立索引
settings-ix-fast-attributes = 快速按属性排序
settings-ix-fast-path-sort = 快速按路径排序
settings-ix-fast-extension-sort = 快速按扩展名排序
settings-ix-force-rebuild = 强制重建
settings-ix-compact = 压实索引
settings-ix-verify = 校验索引
settings-ix-integrity-policy = 索引完整性策略
settings-ix-memory-budget = 索引器内存预算
settings-ix-throttle = 后台索引节流

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = 自动包含新的固定卷
settings-vol-auto-removable = 自动包含新的可移动卷
settings-vol-detected = 检测到的卷
settings-vol-include = 包含在索引中
settings-vol-include-only = 仅包含（glob/正则）
settings-vol-enable-usn = 启用 USN 日志
settings-vol-enable-fsevents = 启用 FSEvents 流
settings-vol-enable-inotify = 启用 inotify（提权后则用 fanotify）
settings-vol-buffer = 日志缓冲区大小（KB）
settings-vol-allocation-delta = 分配增量（KB）
settings-vol-load-recent = 启动时从日志加载最近的更改
settings-vol-monitor = 监视更改
settings-vol-recreate-journal = 重新创建日志
settings-vol-reset-stream = 重置 FSEvents 流
settings-vol-upgrade-fanotify = 升级到 fanotify（polkit）
settings-vol-remove = 移除

# §8.13 Indexes → Folders.
settings-folders-watched = 监视的文件夹
settings-folders-add = 添加…
settings-folders-rescan-now = 立即重新扫描
settings-folders-rescan-all = 立即重新扫描全部
settings-folders-monitor = 尝试监视更改
settings-folders-buffer = 缓冲区大小
settings-folders-rescan-on-full = 缓冲区满时重新扫描

# §8.14 Indexes → File Lists.
settings-flists-add = 添加…
settings-flists-monitor = 监视更改
settings-flists-editor = 文件列表编辑器…
settings-flists-format = 文件列表格式
settings-flists-format-text = 文本（每行一个路径）
settings-flists-format-json = JSON（含元数据）
settings-flists-format-srcb = Freally 捆绑包（.srcb）

# §8.15 Indexes → Exclude.
settings-exclude-hidden = 排除隐藏的文件和文件夹
settings-exclude-system = 排除系统文件和文件夹
settings-exclude-list-en = 启用排除列表
settings-exclude-folders = 排除文件夹
settings-exclude-include-only-files = 仅包含文件（glob）
settings-exclude-files = 排除文件（glob）
settings-exclude-os-recommended = 应用操作系统推荐的排除项
settings-exclude-by-class = 按扩展名类别排除

# §8.16 Lenses → Filename.
settings-lf-trigram = 三元组预筛选强度
settings-lf-suffix-mem = 后缀数组内存预算
settings-lf-wildcard-limit = 通配符展开上限
settings-lf-regex-timeout = 正则表达式超时

# §8.17 Lenses → Content.
settings-lc-enable = 启用内容透镜
settings-lc-time-budget = 每个文档的时间预算
settings-lc-mem-ceiling = 每个文档的内存上限
settings-lc-snippet-len = 片段长度
settings-lc-stop-words = 停用词语言
settings-lc-re-extract = 设置更改时重新提取
settings-lc-verify-blobs = 读取时校验已提取文本块的校验和

# §8.18 Lenses → Audio.
settings-la-enable = 启用音频透镜
settings-la-lufs-ref = LUFS 参考标准
settings-la-peak-compute = 峰值计算方式
settings-la-silence-thresh = 静音阈值
settings-la-re-extract-modify = 发生修改事件时重新提取

# §8.19 Lenses → Similarity.
settings-ls-enable = 启用相似度透镜
settings-ls-sig-size = MinHash 签名大小（k）
settings-ls-bands = LSH 频带数
settings-ls-recall = 召回阈值
settings-ls-result-cap = 结果上限

# §8.20 Lenses → Custom.
settings-custom-registry = 注册表
settings-custom-trust = 信任
settings-custom-refresh-hashes = 刷新哈希值

# §8.21-§8.22 Network.
settings-net-bind = 监听地址
settings-net-port = 监听端口
settings-net-token-regen = 生成新令牌

# §8.23 Privacy & Updates.
settings-privacy-auto-update = 自动更新
settings-privacy-prerelease = 预发布通道
settings-privacy-network-policy = 网络调用策略

# §8.24 Logs & Debug.
settings-logs-level = 日志级别
settings-logs-location = 日志文件位置
settings-logs-retention = 日志保留时长
settings-logs-debug-overlay = 显示调试浮层
settings-logs-open-folder = 打开日志文件夹
settings-logs-export-bundle = 导出诊断捆绑包

# §8.25 Backup, Export, Reset.
settings-backup-export = 导出设置
settings-backup-import = 导入设置
settings-backup-export-bookmarks = 导出书签捆绑包
settings-backup-import-bookmarks = 导入书签捆绑包
settings-backup-reset-all = 将所有设置重置为默认值

# §8.26 Locale.
settings-locale-current = 当前区域设置
settings-locale-rtl-preview = 从右至左预览
settings-locale-date-format = 日期格式
settings-locale-number-format = 数字格式

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = 许可证
settings-about-credits = 鸣谢
settings-about-notices = 开源声明

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = 首次运行向导
wizard-step-of-total = 第 { $step } 步，共 { $total } 步
wizard-roots-hint = 添加你希望 Freally Sourcerer 监视的文件夹或卷。稍后可在“索引”设置中更改。
wizard-browse = 浏览…
wizard-roots-placeholder = …或粘贴路径
wizard-roots-add = 添加
wizard-roots-remove = 移除
wizard-roots-empty = 尚未配置任何根目录。
wizard-locale-hint = Freally Sourcerer 提供 18 种语言。稍后可随时切换。
wizard-theme-hint = “跟随系统”将采用操作系统的外观设置。
wizard-back = 上一步
wizard-next = 下一步

# Status bar polish.
statusbar-hotkey-hint = 热键：{ $hotkey }
statusbar-cycle-theme = 切换主题
statusbar-indexed-suffix = 已建立索引

# Results / lenses.
lens-expand = 展开透镜
lens-collapse = 折叠透镜
lens-no-matches = 此透镜中无匹配项。

# Preview pane.
preview-header = 预览
preview-loading = 正在加载…
preview-select-file = 选择一个文件以预览。
preview-unavailable = 无可用预览

# Bookmarks.
bookmarks-label = ★ 书签
bookmarks-empty-hint = 尚无书签。按 Ctrl+D 保存当前查询。
bookmarks-organize-title = 整理书签
bookmarks-organize-empty = 尚无书签。
bookmarks-rename = 重命名
bookmarks-close = 关闭

# Settings tree extras.
settings-group-history = 历史记录
settings-group-privacy = 隐私与更新
settings-group-logs = 日志与调试
settings-group-backup = 备份、导出与重置
settings-tree-custom-lens = 自定义
settings-unsaved-changes = 未保存的更改

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = 版权所有 © 2026 Mike Weaver。
about-close = 关闭
about-notices = 第三方声明

# Connect endpoint dialog.

# UI panel.
ui-hint = 主题、托盘 / 菜单栏集成、边输入边搜索、行密度。与 voidtools-Everything 直接对等，并附带标有 (+) 的 Freally Sourcerer 新增功能。
ui-section-theme = 主题
ui-theme-system-default = 跟随系统（默认）
ui-section-tray = 托盘 / 菜单栏
ui-section-search-behavior = 搜索行为
ui-section-result-rows = 结果行
ui-single-click-system-default = 系统设置（默认）
ui-single-click-always = 始终单击
ui-single-click-always-double = 始终双击
ui-underline-always = 始终
ui-underline-on-hover = 悬停时
ui-underline-never = 从不

# Home panel.
home-hint = 应用启动时加载的默认值——每个下拉菜单都可固定为“使用上次的值”或固定的某个值。透镜可见性 / 结果上限为 Freally Sourcerer 新增功能 (+)。
home-section-match = 匹配默认值
home-section-search-sort = 搜索与排序默认值
home-search-placeholder = 默认为空
home-section-index = 索引来源
home-file-list-path = 文件列表路径
home-https-endpoint = HTTPS API 端点 URL
home-endpoint-token = 令牌（显示指纹）

# Backup panel.
backup-section-settings = 设置 (+)
backup-section-bookmarks = 书签 + 自定义提取器 (+)
backup-section-reset = 重置
backup-toast-exported = 已将设置导出到 { $path }
backup-toast-export-failed = 导出失败：{ $error }
backup-toast-imported = 已导入设置
backup-toast-import-failed = 导入失败：{ $error }
backup-toast-bookmarks-exported = 已导出书签
backup-toast-bookmarks-export-failed = 书签导出失败：{ $error }
backup-toast-bookmarks-imported = 已导入书签
backup-toast-bookmarks-import-failed = 书签导入失败：{ $error }
backup-confirm-reset = 将所有设置重置为默认值？此操作无法撤销（对话框将保持打开）。
backup-confirm-import-commands = 此设置文件包含可在您的计算机上运行程序的自定义命令：{ $programs }。要导入吗？
backup-toast-reset = 已重置所有设置

# Keyboard panel.
keyboard-section-global = 全局热键
keyboard-placeholder-example = Super+Space
keyboard-section-commands = 命令
keyboard-placeholder-command = 命令 id（例如 file.export_results）
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = 搜索历史记录
history-section-run = 运行历史记录
history-section-privacy = 隐私 (+)
history-record-filename = 记录文件名透镜历史记录
history-record-content = 记录内容透镜历史记录
history-record-audio = 记录音频透镜历史记录
history-record-similarity = 记录相似度透镜历史记录

# Locale panel.
locale-section-language = 语言 (+)
locale-section-time-date = 时间 / 日期 (+)
locale-date-os = 操作系统默认
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = 自定义
locale-date-custom-format = 自定义格式
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = 数字 (+)
locale-number-os = 操作系统默认
locale-number-custom = 自定义
locale-thousands-sep = 千位分隔符
locale-decimal-sep = 小数点分隔符

# Folders panel.
folders-hint = 默认卷之外的其他监视文件夹。
folders-list-title = 监视的文件夹
folders-empty = 尚未添加任何文件夹。
folders-remove = 移除
folders-section-title-dynamic = { $path } 的设置
folders-section-schedule = 重新扫描计划
folders-schedule-daily = 每天 HH:MM
folders-schedule-hours = 每 N 小时
folders-schedule-minutes = 每 N 分钟
folders-minutes = 分钟
folders-network-note = 位于另一台机器上的文件夹：它没有这台电脑能读取的更改日志，因此不会被监视，而是按计划重新扫描（除非你更改，否则每 30 分钟一次）。
folders-schedule-never = 从不
folders-hour = 小时
folders-minute = 分钟
folders-hours = 小时
folders-id-label = 文件夹 ID（只读）
folders-select-prompt = 选择一个文件夹以进行配置。
folders-section-extras = Freally Sourcerer 附加功能 (+)
folders-extras-note = 在此版本中，从睡眠恢复时重新扫描默认已启用；该开关将在 Phase 13 的完善阶段并入文件夹级控件。

# Volumes panel.
volumes-hint = voidtools-Everything 的 NTFS / ReFS 面板的跨平台对应功能。自动检测 NTFS / ReFS / exFAT / FAT32（Win）、APFS / HFS+（macOS）、ext4 / Btrfs / ZFS / XFS / F2FS（Linux）。
volumes-section-auto-include = 自动包含
volumes-list-title = 检测到的卷
volumes-detecting = 正在检测…
volumes-empty = 未检测到任何卷。
volumes-select-prompt = 选择一个卷以进行配置。

# About panel polish.
about-section-version = 版本 (+)
about-section-license = 许可证 (+)
about-license-text = 基于 GNU AGPL 第 3 版的自由软件。可应要求提供商业许可证。
about-license-spdx = SPDX：{ $spdx }
about-section-credits = 鸣谢 (+)
about-credits-inspired = 灵感源自 voidtools 的 Everything。
about-credits-voidtools = voidtools.com
about-credits-repo = 项目仓库

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = 包含用于操作 Freally Sourcerer 的命令。
menu-file-new-window = 新建搜索窗口
menu-file-open-list = 打开文件列表…
menu-file-close-list = 关闭文件列表
menu-file-close = 关闭
menu-file-export-results = 导出结果…
menu-file-exit = 退出

# Edit menu.
menu-edit-hint = 包含用于编辑搜索结果的命令。
menu-edit-cut = 剪切
menu-edit-copy = 复制
menu-edit-paste = 粘贴
menu-edit-copy-to-folder = 复制到文件夹…
menu-edit-move-to-folder = 移动到文件夹…
menu-edit-select-all = 全选
menu-edit-invert-selection = 反向选择
menu-edit-delete = 删除…
menu-edit-select-dupes = 选择重复项
menu-edit-keep-oldest = 保留最旧的
menu-edit-keep-newest = 保留最新的
menu-edit-keep-shortest = 保留路径最短的
delete-confirm-bin-one = 将此文件移到回收站？
delete-confirm-bin-many = 将这 { $count } 个文件移到回收站？
delete-confirm-trash-one = 将此文件移到废纸篓？
delete-confirm-trash-many = 将这 { $count } 个文件移到废纸篓？
menu-edit-advanced = 高级
menu-edit-copy-full-name = 复制完整名称
menu-edit-copy-path = 复制路径
menu-edit-copy-filename = 复制文件名
menu-edit-copy-as-json = 复制为 JSON
menu-edit-copy-with-metadata = 连同元数据一起复制

# View menu.
menu-view-hint = 包含用于操控视图的命令。
menu-view-filters = 筛选器
menu-view-preview = 预览
menu-view-status-bar = 状态栏
menu-view-thumbs-xl = 超大缩略图
menu-view-thumbs-l = 大缩略图
menu-view-thumbs-m = 中等缩略图
menu-view-details = 详细信息
menu-view-window-size = 窗口大小
menu-view-window-size-hint = 包含用于调整窗口大小的命令。
menu-view-window-small = 小
menu-view-window-medium = 中
menu-view-window-large = 大
menu-view-window-auto = 自动适应
menu-view-zoom = 缩放
menu-view-zoom-hint = 包含用于调整字体和图标大小的命令。
menu-view-zoom-in = 放大
menu-view-zoom-out = 缩小
menu-view-zoom-reset = 重置
menu-view-sort-by = 排序方式
menu-view-sort-by-hint = 包含用于对结果列表进行排序的命令。
menu-view-sort-name = 名称
menu-view-sort-path = 路径
menu-view-sort-size = 大小
menu-view-sort-ext = 扩展名
menu-view-sort-type = 类型
menu-view-sort-modified = 修改日期
menu-view-sort-attributes = 属性
menu-view-sort-run-count = 运行次数
menu-view-sort-run-date = 运行日期
menu-view-sort-length = 时长
menu-view-sort-similarity = 相似度得分
menu-view-sort-asc = 升序
menu-view-sort-desc = 降序
menu-view-go-to = 转到
menu-view-refresh = 刷新
menu-view-theme = 主题
menu-view-theme-hint = 在跟随系统、浅色或深色主题之间切换。
menu-view-lenses = 透镜
menu-view-lenses-hint = 切换结果列表中各透镜的可见性。
menu-view-on-top = 置顶
menu-view-on-top-hint = 包含用于使此窗口保持在其他窗口之上的命令。
menu-view-on-top-never = 从不
menu-view-on-top-always = 始终
menu-view-on-top-while-searching = 搜索时

# Search menu.
menu-search-hint = 包含搜索开关。
menu-search-match-case = 区分大小写
menu-search-match-whole-word = 全字匹配
menu-search-match-path = 匹配路径
menu-search-match-diacritics = 匹配变音符号
menu-search-enable-regex = 启用正则表达式
menu-search-advanced = 高级搜索…
menu-search-add-to-filters = 添加到筛选器…
menu-search-organize-filters = 整理筛选器…
menu-search-filter-everything = 全部
menu-search-filter-archive = 已压缩（压缩包）
menu-search-filter-folder = 文件夹
menu-search-filter-custom = 自定义筛选器…

# Bookmarks menu.
menu-bookmarks-hint = 包含用于操作书签的命令。
menu-bookmarks-add = 添加到书签
menu-bookmarks-organize = 整理书签…

# Tools menu.
menu-tools-hint = 包含工具命令。
menu-tools-connect = 连接到另一台 Sourcerer…
menu-tools-disconnect = 断开与另一台 Sourcerer 的连接
menu-tools-file-list-editor = 文件列表编辑器…
menu-tools-index-maintenance = 索引维护
menu-tools-index-maintenance-hint = 索引维护工具。
menu-tools-verify-index = 校验索引…
menu-tools-compact-index = 压实索引…
menu-tools-rebuild-index = 强制重建索引…
menu-tools-custom-extractor = 自定义提取器管理器…
menu-tools-custom-extractor-hint = 管理 Wasm 沙箱化的自定义提取器。
menu-tools-options = 选项…

# Help menu.
menu-help-hint = 包含帮助命令。
menu-help-help = Freally Sourcerer 帮助
menu-help-search-syntax = 搜索语法
menu-help-regex-syntax = 正则表达式语法
menu-help-audio-ref = 音频修饰符参考
menu-help-similarity-ref = 相似度修饰符参考
menu-help-cli-options = 命令行选项
menu-help-website = Freally Sourcerer 网站
menu-help-check-updates = 检查更新…
menu-help-sponsor = 赞助 / 捐赠
menu-help-about = 关于 Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = 名称
column-path = 路径
column-size = 大小
column-modified = 修改日期
column-type = 类型
column-ext = 扩展名
column-sort-by = 按{ $name }排序
column-resize = 调整{ $name }列宽

# Section subtitle bars used inside multiple settings panels.
section-behavior = 行为
section-rendering = 渲染
section-status-bar = 状态栏
section-display-format = 显示格式
section-loading-priority = 加载优先级
section-compatibility = 兼容性
section-storage = 存储
section-index-fields = 索引字段
section-maintenance = 维护
section-logging = 日志记录
section-tools = 工具
section-privacy = 隐私
section-auto-update = 自动更新 (+)
section-bind = 服务器
section-lens = 透镜
section-budgets = 预算
section-other = 其他
section-per-format-mode = 各格式模式
section-loudness = 响度
section-tuning = 调优 (+)
section-minhash-lsh = MinHash + LSH 参数 (+)
section-top-level = 顶层
section-file-globs = 文件 glob
section-file-list-settings = 选定文件列表的设置
section-editor-format = 编辑器 + 格式（E + +）
section-api-server = 已连接的电脑
section-freally-extras = Freally Sourcerer 附加功能 (+)
section-freally-additions = Freally Sourcerer 新增功能 (+)
section-freally-extensions = Freally Sourcerer 扩展功能 (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = 使用上次的值
opt-use-last-value-default = 使用上次的值（默认）
opt-low = 低
opt-normal-default = 正常（默认）
opt-high = 高
opt-disabled = 已禁用
opt-off = 关闭
opt-on-battery = 使用电池时
opt-always = 始终
opt-clamp-default = 钳制（默认）
opt-wrap = 环绕
opt-none = 无
opt-strict-refuse = 严格（损坏时拒绝查询）
opt-lenient-warn = 宽松（警告但仍查询）
opt-system-default = 系统默认
opt-drag-select = 拖动选择
opt-auto-binary = 自动（二进制）
opt-auto-decimal = 自动（十进制）

# Unit suffixes shown next to number inputs.
unit-days = 天
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = 急切
opt-lazy-default = 延迟（默认）
opt-on = 开启
opt-on-default = 开启（默认）
opt-all = 全部
opt-weekly = 每周
opt-monthly = 每月
opt-name-asc = 名称升序
opt-name-desc = 名称降序
opt-size-asc = 大小升序
opt-size-desc = 大小降序
opt-modified-asc = 修改日期升序
opt-modified-desc = 修改日期降序
opt-compact = 紧凑
opt-comfortable = 舒适
opt-details = 详细信息
opt-thumbnails = 缩略图
opt-local-db-default = 本地数据库（默认）
opt-file-list = 文件列表
opt-https-endpoint = HTTPS API 端点
opt-right-default = 右侧（默认）
opt-bottom = 底部
opt-or-and-default = OR > AND（默认）
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128（默认）
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = 广播影片 (-23)
opt-true-peak = 真峰值（4× 过采样，默认）
opt-sample-peak = 采样峰值
opt-auto-per-doc = 自动（按文档）
opt-log-error = 错误
opt-log-warn = 警告
opt-log-info-default = 信息（默认）
opt-log-debug = 调试
opt-log-trace = 跟踪


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } 个副本 · { $bytes }
dupe-group-same-contents = 内容相同 · { $size }
status-comparing-contents = 正在比较内容：{ $done } / { $total } 个文件
status-file-list = 文件列表：{ $name }
status-file-list-truncated = 仅显示前 5000 条
refine-label = 在结果中
refine-input-label = 缩小当前结果
refine-placeholder = 输入以缩小范围，回车添加
refine-count = { $total } 中的 { $shown }
refine-remove-chip = 移除筛选 { $term }
refine-clear = 清除
refine-close = 关闭筛选栏
menu-search-within-results = 在结果中搜索
ctx-menu-label = 结果操作
ctx-open = 打开
ctx-reveal = 在文件管理器中显示
ctx-view-hits = 查看上下文中的匹配
ctx-open-with = 打开方式
ctx-open-with-none = 没有已注册的应用
ctx-loading = 加载中…
ctx-copy-contents = 复制内容
ctx-copy-as-file = 作为文件复制
ctx-copy-path-list = 复制路径列表
ctx-quote-lines = 每行一个
ctx-quote-quoted = 带引号
ctx-quote-space = 空格分隔
ctx-quote-escaped = Shell 转义
ctx-terminal-here = 在此打开终端
ctx-delete = 删除…
verb-failed = { $verb } 失败：{ $error }
hitviewer-title = { $name } 中的匹配
hitviewer-no-matches = 没有匹配
hitviewer-match-position = 第 { $current } / { $total } 个匹配
hitviewer-prev = 上一个
hitviewer-next = 下一个
hitviewer-loading = 正在提取…
hitviewer-extractor = 由 { $id } 提取
hitviewer-truncated = 文档已截断以便显示
hitviewer-keys = F3 下一个 · Shift+F3 上一个 · Esc 关闭
close = 关闭
toast-dismiss = 关闭
toast-file-list-opened = 已打开 { $name } — { $count } 条
toast-file-list-open-failed = 无法打开文件列表：{ $error }
toast-export-done = 已将 { $written } 条结果导出为 { $format }
toast-export-lossy = 已将 { $total } 条结果中的 { $written } 条导出为 { $format }
toast-export-failed = 导出失败：{ $error }
toast-search-failed = 搜索失败：{ $error }
toast-new-window-failed = 无法打开新的搜索窗口：{ $error }
toast-settings-save-failed = 无法保存设置：{ $error }
toast-settings-reset-failed = 无法恢复默认设置：{ $error }
toast-index-root-failed = 无法将 { $path } 添加到索引：{ $error }
report-button = 报告
report-unavailable = 无法打开报告页面。
report-crashed = Freally Sourcerer 上次意外停止运行。
report-dismiss = 忽略
settings-privacy-reports = 只有在 Freally Sourcerer 出错或崩溃时才会提供错误报告。“报告”会在你的浏览器中打开 freallyproducts.com 上的报告页面，并准确显示报告包含的内容：应用中出错的位置、应用版本和你的操作系统，每个文件路径只保留文件名。除非你在该页面上亲自发送，否则不会发送任何内容。
logs-crash-drills = 崩溃报告演练
logs-simulate-crash = 模拟一份崩溃报告
logs-force-crash = 强制触发测试崩溃并退出
updates-check-now = 立即检查更新
updates-checking = 正在检查…
updates-last-checked = 上次检查
updates-never-checked = 从未
updates-current = 你正在运行最新版本（{ $current }）。
updates-available = 版本 { $version } 可用。你正在运行 { $current }。
updates-confirm-title = 安装更新
updates-confirm-body = Freally Sourcerer { $version } 可用。\n\n你正在运行 { $current }。要关闭 Freally Sourcerer 并立即安装新版本吗？
updates-confirm-yes = 是，立即安装
updates-confirm-no = 暂不
updates-installing = 正在下载并安装 { $version }……Freally Sourcerer 将会关闭。
updates-failed = 更新失败：{ $error }
updates-notes-heading = 更新内容
toast-copied-paths = 已复制 { $count } 个路径
toast-copied-contents = 已复制 { $name } 的内容
toast-copied-files = 已复制 { $count } 个文件
settings-node-custom-commands = 自定义命令
settings-custom-commands-hint = 在这里添加的命令会出现在结果的右键菜单中。参数中可使用 { "{" }path{ "}" }、{ "{" }dir{ "}" }、{ "{" }name{ "}" }、{ "{" }stem{ "}" } 和 { "{" }ext{ "}" }。
settings-custom-commands-empty = 还没有自定义命令。
settings-custom-commands-unnamed = 未命名命令
settings-custom-commands-name = 名称
settings-custom-commands-program = 程序
settings-custom-commands-args = 参数
settings-custom-commands-extensions = 仅用于扩展名
settings-custom-commands-add = 添加命令
did-you-mean-label = 您是否要找
menu-search-match-phonetic = 匹配中日韩拼音

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = 索引健康状况…
health-title = 索引健康状况
health-loading = 正在读取索引健康状况…
health-all-good = 所有受监视的位置均为最新。
health-no-watched-roots = 尚未索引任何文件夹。
health-col-volume = 位置
health-col-status = 状态
health-col-lag = 延迟
health-col-last-event = 最近变更
health-col-applied = 已应用
health-col-dropped = 已丢弃
health-col-queue = 队列
health-status-live = 实时
health-status-scan-only = 仅扫描
health-lag-value = { $last } 毫秒（峰值 { $max } 毫秒）
health-no-events-yet = 暂无变更
health-never = 从未
health-ago = { $secs } 秒前
health-legend = 延迟是磁盘上的变更到出现在结果中所需的时间。“已应用”统计已索引的事件，括号内为已合并的事件。
health-extraction-untracked = 内容提取积压尚未跟踪。
health-extraction-backlog = 内容提取积压：{ $count }
health-fix-rebuild = 重建索引
health-advice-journal-stream-reset = 操作系统丢弃了 { $root } 上的变更流。其间发生的变更不在索引中——重建可将其恢复。
health-advice-events-dropped = { $root } 上有 { $count } 个变更到达速度超过索引速度而被丢弃。重建可将其恢复。
health-advice-not-monitoring = { $root } 上的变更未被跟踪，结果仅在重新扫描该文件夹时更新。
health-advice-high-lag = { $root } 上的变更最多需要 { $count } 毫秒才会出现在结果中。
health-advice-queue-saturated = { $root } 的变更队列接近占满（{ $count } 个等待），变更可能开始被丢弃。

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = 离线 — { $name }
results-similarity-score = 相似度 { $score }
results-offline-badge-title = 该文件所在的驱动器未连接。此条目来自 Freally Sourcerer 保存的该设备目录。

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = 撤销
menu-edit-redo = 重做
menu-edit-bulk-rename = 重命名…
rename-title = 重命名选中的 { $count } 项
rename-find = 查找
rename-replace = 替换为
rename-use-regex = 正则表达式
rename-ignore-case = 忽略大小写
rename-part = 应用于
rename-part-stem = 不含扩展名的名称
rename-part-full = 整个文件名
rename-case = 大小写
rename-case-none = 不更改
rename-case-lower = 小写
rename-case-upper = 大写
rename-case-title = 每个单词首字母大写
rename-counter-start = 计数起始
rename-hint = 使用 { "{" }n{ "}" } 插入序号，{ "{" }n:03{ "}" } 补零。启用正则表达式时，$1 可插入捕获组。
rename-col-before = 之前
rename-col-after = 之后
rename-col-status = 状态
rename-status-ok = 将被重命名
rename-status-unchanged = 未更改
rename-status-invalid = 名称无效
rename-status-collision = 两个文件会同名
rename-status-exists = 已存在同名文件
rename-invalid-empty = 名称将为空
rename-invalid-path-separator = 名称不能包含文件夹分隔符
rename-invalid-dot-name = 名称不能为 . 或 ..
rename-invalid-forbidden-character = 名称包含不允许的字符
rename-invalid-reserved-name = 该名称被操作系统保留
rename-invalid-bad-pattern = 搜索模式无效
rename-summary = 将重命名 { $count } 个文件。
rename-blocked = 请先修正高亮的行。在此之前不会更改任何内容。
rename-apply = 重命名
rename-toast-done = 已重命名 { $count } 个文件
rename-nothing-selected = 请先选择一些结果。
ops-toast-undone = 已撤销 — 恢复了 { $count } 个文件
ops-toast-redone = 已重做 — 重新重命名了 { $count } 个文件
about-portable-on = 便携模式已开启
about-portable-hint = 索引、设置和书签都保留在此文件夹中。不会向这台电脑写入任何内容。
settings-results-natural-sort = 自然排序（file2 排在 file10 之前）
menu-search-ignore-punctuation = 忽略标点符号
menu-search-ignore-whitespace = 忽略空格
regex-builder-title = 正则表达式构建器
regex-builder-placeholder = 输入一个模式，例如 ^report-\d+
regex-builder-match-count = 显示的 { $total } 个名称中有 { $matched } 个匹配
regex-builder-no-results = 请先搜索——构建器会用屏幕上的名称测试你的模式。
regex-builder-cheatsheet = 速查表
regex-builder-flavor-note = Rust 语法。不支持反向引用和环视——搜索引擎不支持它们。
regex-builder-use = 使用此模式
regex-cheat-any = 任意单个字符
regex-cheat-classes = 数字、单词字符、空白
regex-cheat-set = 集合中的一个，或不在集合中
regex-cheat-repeat = 零个或多个、一个或多个、可选
regex-cheat-count = 恰好、至少，或一个范围
regex-cheat-anchor = 名称的开头和结尾
regex-cheat-alt = 二者之一
regex-cheat-inline-flag = 从这里开始忽略大小写
regex-cheat-noncapturing = 分组但不捕获
regex-cheat-escape = 转义特殊字符
quicklook-title = 快速查看
quicklook-position = 第 { $at } 项，共 { $total } 项
quicklook-hint = 方向键浏览结果 · 空格或 Esc 关闭
quicklook-open-native = 用 macOS 快速查看打开
menu-view-sidebar = 侧边栏
sidebar-title = 侧边栏
sidebar-bookmarks = 书签
sidebar-filters = 筛选
sidebar-volumes = 卷
sidebar-recent = 最近搜索
sidebar-no-bookmarks = 还没有书签
sidebar-no-volumes = 没有已索引的卷
sidebar-no-recent = 暂无
sidebar-clear-recent = 清除
menu-tools-permission-health = 权限状况…
permissions-title = 权限状况
permissions-all-clear = 你要求 Freally Sourcerer 索引的内容都能读取。
permissions-summary = 有 { $denied } 个文件夹因访问被拒绝而无法读取，另有 { $other } 个因其他原因失败。其中的文件不在索引中，也不会出现在结果里。
permissions-truncated = 另有 { $dropped } 项被统计但未列出。
permissions-how-to-fix = 如何解决
permissions-by-volume = 位置
permissions-group-counts = 拒绝 { $denied } · 其他 { $other }
permissions-macos-granted = Freally Sourcerer 已获得完全磁盘访问权限。下面的文件夹受其他机制保护——请检查它们的所有者和权限。
permissions-macos-steps = 在你授予完全磁盘访问权限之前，macOS 会保护这些文件夹。打开“隐私与安全性”→“完全磁盘访问权限”，开启 Freally Sourcerer，然后退出并重新打开 Freally Sourcerer 并重新扫描。
permissions-macos-open-settings = 打开完全磁盘访问权限设置
permissions-macos-undetermined = Freally Sourcerer 无法判断是否已授予完全磁盘访问权限，所以问题可能不在这里。
permissions-linux-steps = 当前用户无法读取这些路径。请检查文件夹的所有者和模式，或以你的账户能够穿越的权限挂载该文件系统。索引系统级路径可能需要后台服务以更高权限运行。
permissions-windows-steps = 某条 Windows 访问规则拒绝了你的账户。打开文件夹的“属性”→“安全”查看适用的规则，或以有读取权限的用户运行索引服务。
permissions-generic-steps = 操作系统拒绝读取这些路径。请检查它们的权限。
status-paths-skipped = 已跳过 { $count } 个文件夹
media-open-externally = 用系统播放器打开
media-play-pause = 播放或暂停
media-seek = 跳转
media-loop = 循环
media-volume = 音量

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — 属性透镜。属性名称由注册表键派生，不做翻译。
lens-property = 属性
settings-lp-blurb = 在查询首次问到某个文件时读取其容器头部 — 图像尺寸、EXIF、文档作者、二进制架构 — 并缓存结果，直到文件发生变化。
settings-lp-enable = 启用属性透镜
settings-lp-budget = 每个文件的提取时间上限
section-lp-groups = 属性分组
section-lp-columns = 列
settings-lp-auto-layouts = 仅选择一种类型时自动切换列
section-lp-sqlite = SQLite 数据库
settings-lp-sqlite-blurb = 表名和列名始终会被索引。行内容不会，除非你打开此项 — 下载文件夹里的数据库是别人应用的数据。
settings-lp-sqlite-rows = 索引文本列的前若干行
column-add = 添加列
column-remove = 移除“{ $name }”列
stats-title = 结果统计
stats-open-hint = 显示这些结果的统计
stats-loading = 正在汇总…
stats-failed = 无法汇总这些结果：{ $error }
stats-truncated = 已统计前 200,000 个匹配项；下面的每个数字都是下限。
stats-files = 文件
stats-folders = 文件夹
stats-total-bytes = 总大小
stats-dupe-groups = 重复组
stats-dupe-freed = 每组保留一个可释放
stats-extremes = 极值
stats-largest = 最大
stats-oldest = 最旧
stats-newest = 最新
stats-by-kind = 按种类
stats-by-extension = 按扩展名
yes = 是
no = 否

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = 宽度
property-height = 高度
property-dimensions = 尺寸
property-aspect-ratio = 宽高比
property-orientation = 方向
property-megapixels = 百万像素
property-bit-depth = 位深度
property-color-space = 颜色空间
property-has-alpha = 含透明度
property-animated = 动画
property-frame-count = 帧数
property-progressive = 渐进式
property-icc-profile = ICC 配置文件
property-date-taken = 拍摄日期
property-camera-make = 相机制造商
property-camera-model = 相机型号
property-iso = ISO
property-aperture = 光圈
property-focal-length = 焦距
property-flash = 闪光灯
property-has-gps = 含 GPS
property-video-codec = 视频编解码器
property-container = 容器格式
property-duration = 时长
property-resolution = 分辨率
property-framerate = 帧率
property-video-bitrate = 视频比特率
property-audio-tracks = 音轨
property-subtitle-tracks = 字幕轨
property-author = 作者
property-title = 标题
property-subject = 主题
property-keywords = 关键词
property-page-count = 页数
property-word-count = 字数
property-created-with = 创建程序
property-binary-type = 二进制类型
property-product-name = 产品名称
property-company = 公司
property-file-version = 文件版本
property-product-version = 产品版本
property-signature = 签名
property-publisher = 发布者
property-package-name = 包名称
property-package-version = 包版本
property-package-arch = 包架构
property-package-vendor = 包供应商
property-package-format = 包格式
property-bundle-id = 包标识符
property-link-target = 快捷方式目标
property-link-args = 快捷方式参数
property-link-type = 快捷方式类型
property-broken-link = 损坏的快捷方式
property-entry-count = 条目数
property-compression-ratio = 压缩比
property-encrypted-archive = 加密压缩包
property-multi-volume = 分卷
property-uncompressed-size = 未压缩大小
property-font-family = 字体系列
property-font-style = 字体样式
property-font-weight = 字重
property-glyph-count = 字形数
property-font-scripts = 书写系统
property-font-embedding = 嵌入
property-from = 发件人
property-mail-to = 收件人
property-mail-date = 发送日期
property-attachment-count = 附件数
property-message-count = 邮件数
property-table-count = 表数
property-table-names = 表名
property-column-names = 列名
property-row-count = 行数
property-artist = 艺术家
property-album-artist = 专辑艺术家
property-album = 专辑
property-genre = 流派
property-year = 年份
property-track = 音轨号
property-composer = 作曲者
property-loop = 循环
property-root-note = 根音
property-tempo = 速度
property-beats = 拍数

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = 最终用户许可协议
eula-version = 版本 { $version }
eula-intro = 请阅读以下协议。使用 Freally Sourcerer 前必须先接受。
eula-scroll-hint = 滚动到底部以启用"我同意"。
eula-thanks = 感谢阅读。
eula-agree = 我同意
eula-decline = 拒绝并退出
eula-error = 无法保存接受记录：{ $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = 最小化
titlebar-maximize = 最大化
titlebar-restore = 向下还原
titlebar-close = 关闭

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = { $name } 的预览
peek-play = 播放

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = 标签…
ctx-note = 备注…
ctx-add-to-collection = 添加到收藏集
ctx-new-collection = 新建收藏集…
ctx-remove-from-collection = 从收藏集移除
tags-title-one = { $name } 的标签
tags-title-many = { $count } 个文件的标签
tags-none = 还没有标签。
tags-remove = 去掉 { $tag }
tags-keep = 保留 { $tag }
tags-add-label = 添加标签
tags-add-placeholder = 工作, 紧急
tags-hint = 用逗号分隔标签。标签保存在索引旁边，绝不写入文件。
note-title = { $name } 的备注
note-label = 备注
note-hint = 清空备注即删除备注。
collection-new-title = 新建收藏集
collection-rename-title = 重命名 { $name }
collection-name-label = 名称
collection-name-quote = 名称不能包含双引号。
collection-delete-confirm = 删除收藏集 { $name }？其中的文件保持原位。
sidebar-collections = 收藏集
sidebar-no-collections = 还没有：右键单击一个结果，然后选择“添加到收藏集”。
sidebar-collection-rename = 重命名 { $name }
sidebar-collection-delete = 删除 { $name }
annotation-failed = 未保存：{ $error }
toast-tags-saved-one = 已保存标签
toast-tags-saved-many = 已为 { $count } 个文件保存标签
toast-note-saved = 已保存备注
toast-note-removed = 已删除备注
toast-added-to-collection = 已将 { $count } 个添加到 { $name }
toast-removed-from-collection = 已从 { $name } 移除 { $count } 个
toast-collection-renamed = 新名称：{ $name }
toast-collection-deleted = 已删除 { $name }

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = 整理宏…
macros-title = 宏
macros-hint = 宏代表一个搜索：在这里为它命名，然后在搜索中输入它的名称加冒号，例如 work:。在它的搜索中写 $1$ 即可接受一个值，例如 by:lovelace。
macros-empty = 尚无宏。
macros-name = 名称
macros-add = 添加
macros-save = 保存
macros-edit = 编辑
macros-refused = 未保存：{ $reason }
macros-query = 搜索

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = 保存快照…
menu-search-snapshots = 快照…
snapshots-title = 快照
snapshots-save-label = 将屏幕上的搜索保存为
snapshots-save = 保存快照
snapshots-empty = 尚无快照。
snapshots-meta = 文件：{ $count } · 拍摄于 { $date }
snapshots-compare = 与现在比较
snapshots-since = 自“{ $name }”以来
snapshots-added = 新增：{ $count }
snapshots-gone = 消失：{ $count }
snapshots-changed = 已更改：{ $count }
snapshots-unchanged = 此后没有任何变化。
snapshots-refused = 未完成：{ $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = 监视此搜索…
monitors-title = 监视
monitors-add-label = 将屏幕上的搜索监视为
monitors-add = 监视
monitors-empty = 尚无监视。
monitors-new-count = 新增：{ $count }
monitors-paused = 隐私模式开启期间已暂停
monitors-open = 打开
monitors-opened = 自上次查看以来新增：{ $count }
monitors-none-new = 自上次查看以来没有新内容。
monitors-refused = 未完成：{ $reason }
monitors-toast = { $name }：新增 { $count }
sidebar-monitors = 监视
sidebar-no-monitors = 无监视

## Build 9 (TASK-053): file hashes
checksum-ask = 查找此校验和需要读取 { $files } 个文件（{ $size }）。现在读取吗？

# The terminal interface (`freally tui`, Build 12).
tui-prompt = 搜索
tui-hint = ↑↓ 移动 · Tab 下一个透镜 · Enter 输出路径 · Esc 退出
tui-type-to-search = 输入以搜索
tui-searching = 正在搜索…
tui-no-matches = 无匹配项
tui-error = 索引器没有响应：{ $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = 目录
catalogues-hint = Sourcerer 索引过的每个驱动器，无论是否接入。拔下的驱动器上的文件仍能找到；给目录改名以区分驱动器，或忘掉不会再接入的那个。
catalogues-empty = 还没有索引任何驱动器。
catalogues-online = 已接入
catalogues-offline = 未接入
catalogues-name = 名称
catalogues-rename = 重命名
catalogues-mount = 挂载于
catalogues-last-seen = 上次见到
catalogues-holds = 包含
catalogues-totals = 文件：{ $files } · { $size }
catalogues-forget = 忘掉…
catalogues-forget-plugged-in = 已接入的驱动器不能忘掉。
catalogues-forget-confirm = 忘掉“{ $name }”？它的文件会离开 Sourcerer 的索引（文件：{ $files }，{ $size }）；驱动器上的文件不受影响。再次接入时会重新索引。
catalogues-forgotten = 已忘掉“{ $name }”（文件：{ $files }）。
catalogues-failed = 无法更改目录：{ $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = 无障碍
a11y-hint = 带有含义的颜色会按你选择的模式重新着色；每种含义也都配有文字或标记。
a11y-color-vision = 色觉
a11y-color-vision-none = 标准
a11y-color-vision-red-green = 红绿
a11y-color-vision-blue-yellow = 蓝黄
a11y-color-vision-mono = 单色
a11y-contrast = 对比度
a11y-contrast-system = 跟随系统
a11y-contrast-normal = 正常
a11y-contrast-high = 高
a11y-motion = 动效
a11y-motion-system = 跟随系统
a11y-motion-on = 减少
a11y-motion-off = 完整
a11y-text-size = 文字大小

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = 让同一家庭网络中的其他电脑搜索这台电脑的索引。它们能看到文件和文件夹的名称、位置、大小和日期，绝不会看到文件里的内容。只有处于私有网络地址且持有令牌的电脑才能进入。在你打开之前没有任何监听，也不会在网络上广播任何信息。
lan-enable = 允许其他电脑搜索这台电脑
lan-listening = 正在监听 { $address }。
lan-not-listening = 未在监听：{ $error }
lan-off = 已关闭：没有任何监听。
lan-started = 现在其他电脑可以搜索这台电脑了。
lan-fingerprint = 这台电脑的证书（另一台电脑首次连接时会显示同一个）：
lan-token-section = 令牌
lan-token-once = 令牌只显示这一次。请把它复制到另一台电脑：
lan-token-copy = 复制令牌
lan-token-copied = 已复制令牌。
lan-token-kept = 已设置令牌。令牌只在生成时显示：如需再次使用，请生成新令牌（旧令牌随即失效）。
lan-token-none = 首次打开时会生成令牌。
lan-token-made = 已生成新令牌，旧令牌不再有效。
lan-failed = 失败：{ $error }
lan-remotes-intro = 这台电脑连接过的电脑，以及每台电脑第一次出示的证书。对方生成新证书后，先忘记它再重新连接。
lan-remotes-none = 还没有。工具 › 连接到另一台 Sourcerer… 可连接一台。
lan-remotes-forget = 忘记
lan-remotes-forget-named = 忘记 { $name }
lan-remotes-searched = 正在搜索
connect-title = 连接到另一台 Sourcerer
connect-address = 地址：
connect-token = 令牌：
connect-hint = 另一台电脑在家庭网络中的地址，例如 192.168.1.20（如果端口不是 7437，请加上 :端口），以及它在 选项 › 从另一台电脑搜索 中显示的令牌。对于以前连接过的电脑，令牌可以留空。
connect-go = 连接
connect-trust-question = 应答的是这个证书。请与那台电脑 选项 › 从另一台电脑搜索 中的证书对比，只有一致时才连接：
connect-trust = 一致：连接
connect-connected = 正在搜索 { $name }。
connect-error-address = 这不是一个地址。
connect-error-unreachable = 无法连接：{ $error }
connect-error-changed = 自上次连接以来，它的证书已更改。如果那台电脑生成了新证书，请在 选项 › 其他电脑 中忘记它，然后重新连接。
connect-error-token = 令牌被拒绝。
connect-error-tries = 错误令牌过多：请一分钟后再试。
connect-error-not-connected = 未连接到其他电脑。
connect-error-refused = 被拒绝：{ $error }
results-remote-badge = 在 { $name } 上
results-remote-badge-title = 在另一台电脑上找到：它在那台电脑上打开，而不是这里
remote-open-there = { $name } 在 { $pc } 上：请在那台电脑上打开。
