# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Một lần tìm. Mọi nguồn. Mọi hệ điều hành.
window-title = Freally Sourcerer
search-placeholder = Tìm kiếm…
about-version = Phiên bản { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Sẵn sàng
status-indexed = Đã lập chỉ mục ({ $count } tệp)
status-indexing = Đang lập chỉ mục… { $done }/{ $total }
status-paused = Tạm dừng
status-error = Lỗi
status-result-count-one = { $count } kết quả
status-result-count-many = { $count } kết quả
status-selection = · Đã chọn { $count }
status-selection-size = Đã chọn: { $size }
status-query-timing = Truy vấn: { $ms } ms
status-endpoint-local = CSDL cục bộ
status-endpoint-remote = Đang tìm trên { $name }

menu-file = Tệp
menu-edit = Chỉnh sửa
menu-view = Xem
menu-search = Tìm kiếm
menu-bookmarks = Dấu trang
menu-tools = Công cụ
menu-help = Trợ giúp

theme-system = Hệ thống
theme-light = Sáng
theme-dark = Tối

lens-filename = Tên tệp
lens-content = Nội dung
lens-audio = Âm thanh
lens-similarity = Độ tương đồng
lens-similarity-section = Có thể bạn muốn tìm

parse-error-empty = Nhập truy vấn để bắt đầu.
parse-error-unknown = Cú pháp không hợp lệ ở gần đây.

action-open = Mở
action-reveal = Hiện trong thư mục
action-copy-path = Sao chép đường dẫn
action-copy-name = Sao chép tên
action-delete = Xóa

quick-filter-audio = Âm thanh
quick-filter-video = Video
quick-filter-image = Hình ảnh
quick-filter-document = Tài liệu
quick-filter-executable = Tệp thực thi
quick-filter-archive = Tệp nén

wizard-title = Chào mừng đến với Freally Sourcerer
wizard-step-roots = Chọn nội dung cần lập chỉ mục
wizard-step-hotkey = Chọn phím tắt toàn cục
wizard-step-locale = Chọn ngôn ngữ của bạn
wizard-step-theme = Chọn giao diện
wizard-finish = Hoàn tất

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Tùy chọn
settings-search-placeholder = Tìm trong tùy chọn…
settings-restore-defaults = Khôi phục mặc định
settings-ok = OK
settings-cancel = Hủy
settings-apply = Áp dụng

# Tree nav groups (PRD §8.1.1).
settings-group-general = Chung
settings-group-indexes = Chỉ mục
settings-group-lenses = Ống kính
settings-group-network = Mạng

# Tree nav leaves.
settings-node-ui = Giao diện
settings-node-home = Trang chủ
settings-node-search = Tìm kiếm
settings-node-results = Kết quả
settings-node-view = Xem
settings-node-context-menu = Menu ngữ cảnh
settings-node-fonts-colors = Phông chữ & Màu sắc
settings-node-keyboard = Bàn phím
settings-node-history = Lịch sử
settings-node-indexes-top = (cấp cao nhất)
settings-node-volumes = Ổ đĩa
settings-node-folders = Thư mục
settings-node-file-lists = Danh sách tệp
settings-node-exclude = Loại trừ
settings-node-https-server = Tìm kiếm từ PC khác
settings-node-etp-api = Các PC khác
settings-node-privacy = Quyền riêng tư & Cập nhật
settings-node-logs = Nhật ký & Gỡ lỗi
settings-node-backup = Sao lưu, Xuất, Đặt lại
settings-node-locale = Ngôn ngữ
settings-node-about = Giới thiệu

# §8.2 General → UI.
settings-ui-theme = Giao diện
settings-ui-run-bg = Chạy trong nền
settings-ui-run-bg-hint = Đóng cửa sổ vẫn để Sourcerer chạy trong khay hệ thống (cần biểu tượng khay để quay lại); Tệp › Thoát sẽ đóng nó.
settings-ui-show-tray = Hiện biểu tượng khay / thanh menu
settings-ui-single-click-tray = Nhấp một lần vào khay / thanh menu
settings-ui-new-window-from-tray = Mở cửa sổ mới từ biểu tượng khay
tray-show = Hiện Freally Sourcerer
settings-ui-new-window-on-launch = Mở cửa sổ mới khi khởi chạy Freally Sourcerer
settings-ui-search-as-you-type = Tìm kiếm khi đang gõ
settings-ui-select-on-mouse-click = Chọn tìm kiếm khi nhấp chuột
settings-ui-focus-on-activate = Lấy nét ô tìm kiếm khi kích hoạt
settings-ui-full-row-select = Chọn cả hàng
settings-ui-single-click-open = Mở bằng một lần nhấp
settings-ui-underline-titles = Gạch chân tiêu đề biểu tượng
settings-ui-row-density = Mật độ kết quả
settings-ui-row-density-compact = Gọn (32 px)
settings-ui-row-density-comfortable = Thoải mái (44 px)
settings-ui-show-timing-badges = Hiện huy hiệu thời gian cho mỗi ống kính
settings-ui-anim-crossfade = Hiệu ứng chuyển giao diện mờ dần

# §8.3 General → Home.
settings-home-match-case = Phân biệt chữ hoa/thường
settings-home-match-whole-word = Khớp toàn bộ từ
settings-home-match-path = Khớp đường dẫn
settings-home-match-diacritics = Khớp dấu thanh
settings-home-match-regex = Khớp regex
settings-home-search = Tìm kiếm (truy vấn mặc định tùy chỉnh)
settings-home-filter = Bộ lọc
settings-home-sort = Sắp xếp
settings-home-view = Xem
settings-home-index = Chỉ mục
settings-home-default-lens-visibility = Hiển thị ống kính mặc định
settings-home-default-lens-result-limits = Giới hạn kết quả ống kính mặc định

# §8.4 General → Search.
settings-search-fast-ascii = Tìm kiếm ASCII nhanh
settings-search-mp-sep = Khớp đường dẫn khi từ khóa chứa dấu phân cách đường dẫn
settings-search-mw-fn = Khớp toàn bộ tên tệp khi dùng ký tự đại diện
settings-search-lit-ops = Cho phép toán tử dạng ký tự
settings-search-paren = Cho phép nhóm bằng dấu ngoặc tròn
settings-search-env = Mở rộng biến môi trường
settings-search-fwd-slash = Thay dấu gạch chéo xuôi bằng gạch chéo ngược
settings-search-precedence = Thứ tự ưu tiên toán tử
settings-search-strict-everything = Chế độ cú pháp Everything nghiêm ngặt
settings-search-auto-regex = Tự động phát hiện regex
settings-search-mod-comp = Gợi ý hoàn thành công cụ sửa đổi
settings-search-parse-tree = Hiện cây phân tích khi di chuột

# §8.5 General → Results.
settings-results-hide-empty = Ẩn kết quả khi tìm kiếm trống
settings-results-clear-on-search = Bỏ chọn khi tìm kiếm
settings-results-close-on-execute = Đóng cửa sổ khi thực thi
settings-results-dbl-path = Mở đường dẫn bằng nhấp đúp ở cột đường dẫn
settings-results-auto-scroll = Tự động cuộn khung xem
settings-results-dquote-copy = Sao chép trong dấu ngoặc kép dưới dạng đường dẫn
settings-results-no-ext-rename = Không chọn phần mở rộng khi đổi tên
settings-results-sort-date-desc = Sắp xếp theo ngày giảm dần trước
settings-results-sort-size-desc = Sắp xếp theo kích thước giảm dần trước
settings-results-list-focus = Lấy nét danh sách kết quả
settings-results-icon-prio = Ưu tiên tải biểu tượng
settings-results-thumb-prio = Ưu tiên tải hình thu nhỏ
settings-results-ext-prio = Ưu tiên tải thông tin mở rộng
settings-results-group-by-lens = Nhóm kết quả theo ống kính
settings-results-snippet-inline = Hiện xem trước đoạn trích cùng dòng

# §8.6 General → View.
settings-view-double-buffer = Đệm kép
settings-view-alt-rows = Màu hàng xen kẽ
settings-view-row-mouseover = Hiện hiệu ứng di chuột trên hàng
settings-view-highlight-terms = Tô sáng từ khóa tìm kiếm
settings-view-status-show-selected = Hiện mục đã chọn trên thanh trạng thái
settings-view-rc-with-sel = Hiện số kết quả kèm số mục đã chọn
settings-view-status-show-size = Hiện kích thước trên thanh trạng thái
settings-view-tooltips = Hiện chú giải công cụ
settings-view-update-on-scroll = Cập nhật hiển thị ngay sau khi cuộn
settings-view-size-format = Định dạng kích thước
settings-view-selection-rect = Khung chọn
settings-view-audio-badges = Hiện huy hiệu LUFS / codec / độ dài trên hàng âm thanh
settings-view-similarity-score = Hiện điểm tương đồng trên hàng tương đồng
settings-view-preview-pane = Khung xem trước
settings-view-hover-preview = Hiện xem trước khi di chuột
settings-view-hover-delay = Xem trước khi di chuột mở sau
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } giây
settings-view-hover-sound = Xem trước khi di chuột phát âm thanh

# §8.7 General → Context Menu.
settings-context-menu-visibility = Hiển thị
settings-context-menu-show = Hiện
settings-context-menu-shift = Chỉ hiện khi giữ Shift
settings-context-menu-hide = Ẩn
settings-context-menu-command = Macro lệnh
settings-context-menu-open-folders = Mở (Thư mục)
settings-context-menu-open-files = Mở (Tệp)
settings-context-menu-open-path = Mở đường dẫn
settings-context-menu-explore = Khám phá
settings-context-menu-explore-path = Khám phá đường dẫn
settings-context-menu-copy-name = Sao chép tên vào bộ nhớ tạm
settings-context-menu-copy-path = Sao chép đường dẫn vào bộ nhớ tạm
settings-context-menu-copy-full-name = Sao chép tên đầy đủ vào bộ nhớ tạm
settings-context-menu-reveal = Hiện trong Freally Sourcerer
settings-context-menu-send-to = Gửi tới Freally Sourcerer (đường dẫn)

# §8.8 General → Fonts & Colors.
settings-fc-font = Phông chữ
settings-fc-size = Cỡ chữ
settings-fc-state-normal = Bình thường
settings-fc-state-highlighted = Được tô sáng
settings-fc-state-current-sort = Sắp xếp hiện tại
settings-fc-state-current-sort-h = Sắp xếp hiện tại (Được tô sáng)
settings-fc-state-selected = Đã chọn
settings-fc-state-selected-h = Đã chọn (Được tô sáng)
settings-fc-state-inactive-selected = Đã chọn không hoạt động
settings-fc-state-inactive-selected-h = Đã chọn không hoạt động (Được tô sáng)
settings-fc-foreground = Tiền cảnh
settings-fc-background = Nền
settings-fc-bold = Đậm
settings-fc-italic = Nghiêng
settings-fc-default = Mặc định
settings-fc-per-lens-accent = Màu nhấn theo ống kính
settings-fc-theme-inherit = Tự động đổi màu tùy chỉnh khi chuyển giao diện

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Phím tắt toàn cục
settings-keyboard-hotkey-unavailable = Không thể dùng { $chord }: một chương trình khác hoặc hệ thống đã dùng tổ hợp này.
settings-keyboard-new-window = Phím tắt cửa sổ mới
settings-keyboard-show-window = Phím tắt hiện cửa sổ
settings-keyboard-toggle-window = Phím tắt bật/tắt cửa sổ
settings-keyboard-show-commands = Hiện lệnh chứa
settings-keyboard-add-chord = + Thêm tổ hợp
settings-keyboard-remove-chord = Xóa

# §8.10 History.
settings-history-search-enable = Bật lịch sử tìm kiếm
settings-history-search-keep = Giữ lịch sử tìm kiếm trong { $days } ngày
settings-history-run-enable = Bật lịch sử chạy
settings-history-run-keep = Giữ lịch sử chạy trong { $days } ngày
settings-history-clear-now = Xóa ngay
settings-history-privacy-mode = Chế độ riêng tư
settings-history-per-lens = Lịch sử theo ống kính

# §8.11 Indexes (top-level).
settings-ix-database-location = Vị trí cơ sở dữ liệu
settings-ix-multiuser = Tên tệp cơ sở dữ liệu nhiều người dùng
settings-ix-compress = Nén cơ sở dữ liệu
settings-ix-recent-changes = Lập chỉ mục thay đổi gần đây
settings-ix-file-size = Lập chỉ mục kích thước tệp
settings-ix-fast-size-sort = Sắp xếp theo kích thước nhanh
settings-ix-folder-size = Lập chỉ mục kích thước thư mục
settings-ix-fast-folder-size-sort = Sắp xếp theo kích thước thư mục nhanh
settings-ix-date-created = Lập chỉ mục ngày tạo
settings-ix-fast-date-created = Sắp xếp theo ngày tạo nhanh
settings-ix-date-modified = Lập chỉ mục ngày sửa đổi
settings-ix-fast-date-modified = Sắp xếp theo ngày sửa đổi nhanh
settings-ix-date-accessed = Lập chỉ mục ngày truy cập
settings-ix-fast-date-accessed = Sắp xếp theo ngày truy cập nhanh
settings-ix-attributes = Lập chỉ mục thuộc tính
settings-ix-fast-attributes = Sắp xếp theo thuộc tính nhanh
settings-ix-fast-path-sort = Sắp xếp theo đường dẫn nhanh
settings-ix-fast-extension-sort = Sắp xếp theo phần mở rộng nhanh
settings-ix-force-rebuild = Buộc dựng lại
settings-ix-compact = Nén gọn chỉ mục
settings-ix-verify = Xác minh chỉ mục
settings-ix-integrity-policy = Chính sách toàn vẹn chỉ mục
settings-ix-memory-budget = Hạn mức bộ nhớ cho trình lập chỉ mục
settings-ix-throttle = Điều tiết lập chỉ mục nền

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Tự động thêm ổ đĩa cố định mới
settings-vol-auto-removable = Tự động thêm ổ đĩa di động mới
settings-vol-detected = Ổ đĩa đã phát hiện
settings-vol-include = Đưa vào chỉ mục
settings-vol-include-only = Chỉ đưa vào (glob/regex)
settings-vol-enable-usn = Bật nhật ký USN
settings-vol-enable-fsevents = Bật luồng FSEvents
settings-vol-enable-inotify = Bật inotify (hoặc fanotify nếu được nâng quyền)
settings-vol-buffer = Kích thước bộ đệm nhật ký (KB)
settings-vol-allocation-delta = Delta cấp phát (KB)
settings-vol-load-recent = Tải thay đổi gần đây từ nhật ký khi khởi động
settings-vol-monitor = Theo dõi thay đổi
settings-vol-recreate-journal = Tạo lại nhật ký
settings-vol-reset-stream = Đặt lại luồng FSEvents
settings-vol-upgrade-fanotify = Nâng cấp lên fanotify (polkit)
settings-vol-remove = Xóa

# §8.13 Indexes → Folders.
settings-folders-watched = Thư mục được theo dõi
settings-folders-add = Thêm…
settings-folders-rescan-now = Quét lại ngay
settings-folders-rescan-all = Quét lại tất cả ngay
settings-folders-monitor = Cố gắng theo dõi thay đổi
settings-folders-buffer = Kích thước bộ đệm
settings-folders-rescan-on-full = Quét lại khi bộ đệm đầy

# §8.14 Indexes → File Lists.
settings-flists-add = Thêm…
settings-flists-monitor = Theo dõi thay đổi
settings-flists-editor = Trình chỉnh sửa danh sách tệp…
settings-flists-format = Định dạng danh sách tệp
settings-flists-format-text = Văn bản (mỗi đường dẫn một dòng)
settings-flists-format-json = JSON (kèm siêu dữ liệu)
settings-flists-format-srcb = Gói Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Loại trừ tệp và thư mục ẩn
settings-exclude-system = Loại trừ tệp và thư mục hệ thống
settings-exclude-list-en = Bật danh sách loại trừ
settings-exclude-folders = Loại trừ thư mục
settings-exclude-include-only-files = Chỉ đưa vào các tệp (glob)
settings-exclude-files = Loại trừ tệp (glob)
settings-exclude-os-recommended = Áp dụng loại trừ do hệ điều hành đề xuất
settings-exclude-by-class = Loại trừ theo lớp phần mở rộng

# §8.16 Lenses → Filename.
settings-lf-trigram = Mức độ ráo riết của bộ lọc sơ bộ trigram
settings-lf-suffix-mem = Hạn mức bộ nhớ mảng hậu tố
settings-lf-wildcard-limit = Giới hạn mở rộng ký tự đại diện
settings-lf-regex-timeout = Thời gian chờ regex

# §8.17 Lenses → Content.
settings-lc-enable = Bật ống kính nội dung
settings-lc-time-budget = Hạn mức thời gian cho mỗi tài liệu
settings-lc-mem-ceiling = Trần bộ nhớ cho mỗi tài liệu
settings-lc-snippet-len = Độ dài đoạn trích
settings-lc-stop-words = Ngôn ngữ từ dừng
settings-lc-re-extract = Trích xuất lại khi đổi cài đặt
settings-lc-verify-blobs = Xác minh checksum blob văn bản trích xuất khi đọc

# §8.18 Lenses → Audio.
settings-la-enable = Bật ống kính âm thanh
settings-la-lufs-ref = Chuẩn tham chiếu LUFS
settings-la-peak-compute = Tính đỉnh qua
settings-la-silence-thresh = Ngưỡng im lặng
settings-la-re-extract-modify = Trích xuất lại khi có sự kiện Sửa đổi

# §8.19 Lenses → Similarity.
settings-ls-enable = Bật ống kính tương đồng
settings-ls-sig-size = Kích thước chữ ký MinHash (k)
settings-ls-bands = Dải LSH
settings-ls-recall = Ngưỡng truy hồi
settings-ls-result-cap = Giới hạn kết quả

# §8.20 Lenses → Custom.
settings-custom-registry = Sổ đăng ký
settings-custom-trust = Tin cậy
settings-custom-refresh-hashes = Làm mới mã băm

# §8.21-§8.22 Network.
settings-net-bind = Lắng nghe trên địa chỉ
settings-net-port = Lắng nghe trên cổng
settings-net-token-regen = Tạo mã thông báo mới

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Tự động cập nhật
settings-privacy-prerelease = Kênh bản phát hành sớm
settings-privacy-network-policy = Chính sách cuộc gọi mạng

# §8.24 Logs & Debug.
settings-logs-level = Mức nhật ký
settings-logs-location = Vị trí tệp nhật ký
settings-logs-retention = Thời gian lưu nhật ký
settings-logs-debug-overlay = Hiện lớp phủ gỡ lỗi
settings-logs-open-folder = Mở thư mục nhật ký
settings-logs-export-bundle = Xuất gói chẩn đoán

# §8.25 Backup, Export, Reset.
settings-backup-export = Xuất cài đặt
settings-backup-import = Nhập cài đặt
settings-backup-export-bookmarks = Xuất gói dấu trang
settings-backup-import-bookmarks = Nhập gói dấu trang
settings-backup-reset-all = Đặt lại tất cả cài đặt về mặc định

# §8.26 Locale.
settings-locale-current = Ngôn ngữ hiện tại
settings-locale-rtl-preview = Xem trước RTL
settings-locale-date-format = Định dạng ngày
settings-locale-number-format = Định dạng số

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Giấy phép
settings-about-credits = Ghi công
settings-about-notices = Thông báo mã nguồn mở

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Trình hướng dẫn lần chạy đầu
wizard-step-of-total = Bước { $step } trên { $total }
wizard-roots-hint = Thêm các thư mục hoặc ổ đĩa bạn muốn Freally Sourcerer theo dõi. Bạn có thể thay đổi sau trong cài đặt Chỉ mục.
wizard-browse = Duyệt…
wizard-roots-placeholder = …hoặc dán một đường dẫn
wizard-roots-add = Thêm
wizard-roots-remove = Xóa
wizard-roots-empty = Chưa cấu hình thư mục gốc nào.
wizard-locale-hint = Freally Sourcerer có sẵn 18 ngôn ngữ. Bạn có thể chuyển sau.
wizard-theme-hint = Hệ thống tuân theo cài đặt giao diện của hệ điều hành.
wizard-back = Quay lại
wizard-next = Tiếp

# Status bar polish.
statusbar-hotkey-hint = Phím tắt: { $hotkey }
statusbar-cycle-theme = Chuyển giao diện
statusbar-indexed-suffix = đã lập chỉ mục

# Results / lenses.
lens-expand = Mở rộng ống kính
lens-collapse = Thu gọn ống kính
lens-no-matches = Không có kết quả khớp trong ống kính này.

# Preview pane.
preview-header = Xem trước
preview-loading = Đang tải…
preview-select-file = Chọn một tệp để xem trước.
preview-unavailable = Không có bản xem trước

# Bookmarks.
bookmarks-label = ★ Dấu trang
bookmarks-empty-hint = Chưa có dấu trang nào. Nhấn Ctrl+D để lưu truy vấn hiện tại.
bookmarks-organize-title = Sắp xếp dấu trang
bookmarks-organize-empty = Chưa có dấu trang nào.
bookmarks-rename = Đổi tên
bookmarks-close = Đóng

# Settings tree extras.
settings-group-history = Lịch sử
settings-group-privacy = Quyền riêng tư & Cập nhật
settings-group-logs = Nhật ký & Gỡ lỗi
settings-group-backup = Sao lưu, Xuất, Đặt lại
settings-tree-custom-lens = Tùy chỉnh
settings-unsaved-changes = thay đổi chưa lưu

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Bản quyền © 2026 Mike Weaver.
about-close = Đóng
about-notices = Thông báo bên thứ ba

# Connect endpoint dialog.

# UI panel.
ui-hint = Giao diện, tích hợp khay / thanh menu, tìm kiếm khi đang gõ, mật độ hàng. Tương đương trực tiếp với voidtools-Everything cùng các bổ sung của Freally Sourcerer được đánh dấu (+).
ui-section-theme = Giao diện
ui-theme-system-default = Hệ thống (mặc định)
ui-section-tray = Khay / Thanh menu
ui-section-search-behavior = Hành vi tìm kiếm
ui-section-result-rows = Hàng kết quả
ui-single-click-system-default = Cài đặt hệ thống (mặc định)
ui-single-click-always = Luôn nhấp một lần
ui-single-click-always-double = Luôn nhấp đúp
ui-underline-always = Luôn luôn
ui-underline-on-hover = Khi di chuột
ui-underline-never = Không bao giờ

# Home panel.
home-hint = Mặc định được tải khi khởi chạy ứng dụng — mỗi danh sách thả xuống có thể giữ "Dùng giá trị gần nhất" hoặc ghim một giá trị cố định. Hiển thị ống kính / giới hạn kết quả là các bổ sung của Freally Sourcerer (+).
home-section-match = Mặc định khớp
home-section-search-sort = Mặc định tìm kiếm & sắp xếp
home-search-placeholder = Để trống theo mặc định
home-section-index = Nguồn chỉ mục
home-file-list-path = Đường dẫn danh sách tệp
home-https-endpoint = URL điểm cuối API HTTPS
home-endpoint-token = Token (hiển thị vân tay)

# Backup panel.
backup-section-settings = Cài đặt (+)
backup-section-bookmarks = Dấu trang + Trình trích xuất tùy chỉnh (+)
backup-section-reset = Đặt lại
backup-toast-exported = Đã xuất cài đặt sang { $path }
backup-toast-export-failed = Xuất thất bại: { $error }
backup-toast-imported = Đã nhập cài đặt
backup-toast-import-failed = Nhập thất bại: { $error }
backup-toast-bookmarks-exported = Đã xuất dấu trang
backup-toast-bookmarks-export-failed = Xuất dấu trang thất bại: { $error }
backup-toast-bookmarks-imported = Đã nhập dấu trang
backup-toast-bookmarks-import-failed = Nhập dấu trang thất bại: { $error }
backup-confirm-reset = Đặt lại tất cả cài đặt về mặc định? Thao tác này không thể hoàn tác (hộp thoại vẫn mở).
backup-confirm-import-commands = Tệp cài đặt này thêm các lệnh tùy chỉnh có thể chạy chương trình trên máy tính của bạn: { $programs }. Nhập chúng?
backup-toast-reset = Đã đặt lại tất cả cài đặt

# Keyboard panel.
keyboard-section-global = Phím tắt toàn cục
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Lệnh
keyboard-placeholder-command = mã lệnh (vd: file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Lịch sử tìm kiếm
history-section-run = Lịch sử chạy
history-section-privacy = Quyền riêng tư (+)
history-record-filename = Ghi lịch sử ống kính tên tệp
history-record-content = Ghi lịch sử ống kính nội dung
history-record-audio = Ghi lịch sử ống kính âm thanh
history-record-similarity = Ghi lịch sử ống kính tương đồng

# Locale panel.
locale-section-language = Ngôn ngữ (+)
locale-section-time-date = Giờ / Ngày (+)
locale-date-os = Mặc định hệ điều hành
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Tùy chỉnh
locale-date-custom-format = Định dạng tùy chỉnh
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Số (+)
locale-number-os = Mặc định hệ điều hành
locale-number-custom = Tùy chỉnh
locale-thousands-sep = Dấu phân cách hàng nghìn
locale-decimal-sep = Dấu phân cách thập phân

# Folders panel.
folders-hint = Các thư mục được theo dõi bổ sung ngoài các ổ đĩa mặc định.
folders-list-title = Thư mục được theo dõi
folders-empty = Chưa thêm thư mục nào.
folders-remove = Xóa
folders-section-title-dynamic = Cài đặt cho { $path }
folders-section-schedule = Lịch quét lại
folders-schedule-daily = Mỗi ngày lúc HH:MM
folders-schedule-hours = Mỗi N giờ
folders-schedule-minutes = Mỗi N phút
folders-minutes = Phút
folders-network-note = Một thư mục trên máy khác: nó không có nhật ký thay đổi mà PC này đọc được, nên được quét lại theo lịch (30 phút một lần trừ khi bạn đổi), không bao giờ được theo dõi.
folders-schedule-never = Không bao giờ
folders-hour = Giờ
folders-minute = Phút
folders-hours = Giờ
folders-id-label = ID thư mục (chỉ đọc)
folders-select-prompt = Chọn một thư mục để cấu hình.
folders-section-extras = Bổ sung của Freally Sourcerer (+)
folders-extras-note = Quét lại khi tiếp tục từ chế độ ngủ được bật mặc định trong bản dựng này; nút bật/tắt sẽ gia nhập các điều khiển cấp thư mục trong đợt hoàn thiện của Phase 13.

# Volumes panel.
volumes-hint = Tương đương đa nền tảng của các bảng NTFS / ReFS trong voidtools-Everything. Tự động phát hiện NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Tự động đưa vào
volumes-list-title = Ổ đĩa đã phát hiện
volumes-detecting = Đang phát hiện…
volumes-empty = Không phát hiện ổ đĩa nào.
volumes-select-prompt = Chọn một ổ đĩa để cấu hình.

# About panel polish.
about-section-version = Phiên bản (+)
about-section-license = Giấy phép (+)
about-license-text = Phần mềm tự do theo GNU AGPL, phiên bản 3. Giấy phép thương mại có sẵn theo yêu cầu.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Ghi công (+)
about-credits-inspired = Lấy cảm hứng từ Everything của voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Kho lưu trữ dự án

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Chứa các lệnh để làm việc với Freally Sourcerer.
menu-file-new-window = Cửa sổ tìm kiếm mới
menu-file-open-list = Mở danh sách tệp…
menu-file-close-list = Đóng danh sách tệp
menu-file-close = Đóng
menu-file-export-results = Xuất kết quả…
menu-file-exit = Thoát

# Edit menu.
menu-edit-hint = Chứa các lệnh để chỉnh sửa kết quả tìm kiếm.
menu-edit-cut = Cắt
menu-edit-copy = Sao chép
menu-edit-paste = Dán
menu-edit-copy-to-folder = Sao chép vào thư mục…
menu-edit-move-to-folder = Di chuyển vào thư mục…
menu-edit-select-all = Chọn tất cả
menu-edit-invert-selection = Đảo ngược lựa chọn
menu-edit-delete = Xóa…
menu-edit-select-dupes = Chọn bản trùng lặp
menu-edit-keep-oldest = Giữ bản cũ nhất
menu-edit-keep-newest = Giữ bản mới nhất
menu-edit-keep-shortest = Giữ đường dẫn ngắn nhất
delete-confirm-bin-one = Chuyển tệp này vào Thùng rác?
delete-confirm-bin-many = Chuyển { $count } tệp này vào Thùng rác?
delete-confirm-trash-one = Chuyển tệp này vào Thùng rác?
delete-confirm-trash-many = Chuyển { $count } tệp này vào Thùng rác?
menu-edit-advanced = Nâng cao
menu-edit-copy-full-name = Sao chép tên đầy đủ
menu-edit-copy-path = Sao chép đường dẫn
menu-edit-copy-filename = Sao chép tên tệp
menu-edit-copy-as-json = Sao chép dưới dạng JSON
menu-edit-copy-with-metadata = Sao chép kèm siêu dữ liệu

# View menu.
menu-view-hint = Chứa các lệnh để thao tác khung xem.
menu-view-filters = Bộ lọc
menu-view-preview = Xem trước
menu-view-status-bar = Thanh trạng thái
menu-view-thumbs-xl = Hình thu nhỏ cực lớn
menu-view-thumbs-l = Hình thu nhỏ lớn
menu-view-thumbs-m = Hình thu nhỏ vừa
menu-view-details = Chi tiết
menu-view-window-size = Kích thước cửa sổ
menu-view-window-size-hint = Chứa các lệnh để điều chỉnh kích thước cửa sổ.
menu-view-window-small = Nhỏ
menu-view-window-medium = Vừa
menu-view-window-large = Lớn
menu-view-window-auto = Vừa khít tự động
menu-view-zoom = Thu phóng
menu-view-zoom-hint = Chứa các lệnh để điều chỉnh cỡ phông chữ và biểu tượng.
menu-view-zoom-in = Phóng to
menu-view-zoom-out = Thu nhỏ
menu-view-zoom-reset = Đặt lại
menu-view-sort-by = Sắp xếp theo
menu-view-sort-by-hint = Chứa các lệnh để sắp xếp danh sách kết quả.
menu-view-sort-name = Tên
menu-view-sort-path = Đường dẫn
menu-view-sort-size = Kích thước
menu-view-sort-ext = Phần mở rộng
menu-view-sort-type = Loại
menu-view-sort-modified = Ngày sửa đổi
menu-view-sort-attributes = Thuộc tính
menu-view-sort-run-count = Số lần chạy
menu-view-sort-run-date = Ngày chạy
menu-view-sort-length = Độ dài
menu-view-sort-similarity = Điểm tương đồng
menu-view-sort-asc = Tăng dần
menu-view-sort-desc = Giảm dần
menu-view-go-to = Đi đến
menu-view-refresh = Làm mới
menu-view-theme = Giao diện
menu-view-theme-hint = Chuyển giữa giao diện hệ thống, sáng hoặc tối.
menu-view-lenses = Ống kính
menu-view-lenses-hint = Bật/tắt hiển thị của từng ống kính trong danh sách kết quả.
menu-view-on-top = Trên cùng
menu-view-on-top-hint = Chứa các lệnh để giữ cửa sổ này trên các cửa sổ khác.
menu-view-on-top-never = Không bao giờ
menu-view-on-top-always = Luôn luôn
menu-view-on-top-while-searching = Khi đang tìm kiếm

# Search menu.
menu-search-hint = Chứa các nút bật/tắt tìm kiếm.
menu-search-match-case = Phân biệt chữ hoa/thường
menu-search-match-whole-word = Khớp toàn bộ từ
menu-search-match-path = Khớp đường dẫn
menu-search-match-diacritics = Khớp dấu thanh
menu-search-enable-regex = Bật regex
menu-search-advanced = Tìm kiếm nâng cao…
menu-search-add-to-filters = Thêm vào bộ lọc…
menu-search-organize-filters = Sắp xếp bộ lọc…
menu-search-filter-everything = Everything
menu-search-filter-archive = Đã nén (Tệp nén)
menu-search-filter-folder = Thư mục
menu-search-filter-custom = Bộ lọc tùy chỉnh…

# Bookmarks menu.
menu-bookmarks-hint = Chứa các lệnh để làm việc với dấu trang.
menu-bookmarks-add = Thêm vào dấu trang
menu-bookmarks-organize = Sắp xếp dấu trang…

# Tools menu.
menu-tools-hint = Chứa các lệnh công cụ.
menu-tools-connect = Kết nối tới Sourcerer khác…
menu-tools-disconnect = Ngắt kết nối khỏi Sourcerer khác
menu-tools-file-list-editor = Trình chỉnh sửa danh sách tệp…
menu-tools-index-maintenance = Bảo trì chỉ mục
menu-tools-index-maintenance-hint = Công cụ bảo trì chỉ mục.
menu-tools-verify-index = Xác minh chỉ mục…
menu-tools-compact-index = Nén gọn chỉ mục…
menu-tools-rebuild-index = Buộc dựng lại chỉ mục…
menu-tools-custom-extractor = Trình quản lý trình trích xuất tùy chỉnh…
menu-tools-custom-extractor-hint = Quản lý các trình trích xuất tùy chỉnh chạy trong hộp cát Wasm.
menu-tools-options = Tùy chọn…

# Help menu.
menu-help-hint = Chứa các lệnh trợ giúp.
menu-help-help = Trợ giúp Freally Sourcerer
menu-help-search-syntax = Cú pháp tìm kiếm
menu-help-regex-syntax = Cú pháp regex
menu-help-audio-ref = Tham chiếu công cụ sửa đổi âm thanh
menu-help-similarity-ref = Tham chiếu công cụ sửa đổi tương đồng
menu-help-cli-options = Tùy chọn dòng lệnh
menu-help-website = Trang web Freally Sourcerer
menu-help-check-updates = Kiểm tra cập nhật…
menu-help-sponsor = Tài trợ / Quyên góp
menu-help-about = Giới thiệu về Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Tên
column-path = Đường dẫn
column-size = Kích thước
column-modified = Đã sửa đổi
column-type = Loại
column-ext = Phần mở rộng
column-sort-by = Sắp xếp theo { $name }
column-resize = Đổi kích thước cột { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Hành vi
section-rendering = Kết xuất
section-status-bar = Thanh trạng thái
section-display-format = Định dạng hiển thị
section-loading-priority = Ưu tiên tải
section-compatibility = Tương thích
section-storage = Lưu trữ
section-index-fields = Trường chỉ mục
section-maintenance = Bảo trì
section-logging = Ghi nhật ký
section-tools = Công cụ
section-privacy = Quyền riêng tư
section-auto-update = Tự động cập nhật (+)
section-bind = Máy chủ
section-lens = Ống kính
section-budgets = Hạn mức
section-other = Khác
section-per-format-mode = Chế độ theo định dạng
section-loudness = Độ to
section-tuning = Tinh chỉnh (+)
section-minhash-lsh = Tham số MinHash + LSH (+)
section-top-level = Cấp cao nhất
section-file-globs = Glob tệp
section-file-list-settings = Cài đặt cho danh sách tệp đã chọn
section-editor-format = Trình chỉnh sửa + Định dạng (E + +)
section-api-server = PC đã kết nối
section-freally-extras = Bổ sung của Freally Sourcerer (+)
section-freally-additions = Phần thêm của Freally Sourcerer (+)
section-freally-extensions = Phần mở rộng của Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Dùng giá trị gần nhất
opt-use-last-value-default = Dùng giá trị gần nhất (mặc định)
opt-low = Thấp
opt-normal-default = Bình thường (mặc định)
opt-high = Cao
opt-disabled = Đã tắt
opt-off = Tắt
opt-on-battery = Khi dùng pin
opt-always = Luôn luôn
opt-clamp-default = Giới hạn (mặc định)
opt-wrap = Quay vòng
opt-none = Không
opt-strict-refuse = Nghiêm ngặt (từ chối truy vấn khi hỏng)
opt-lenient-warn = Khoan dung (cảnh báo nhưng vẫn truy vấn)
opt-system-default = Mặc định hệ thống
opt-drag-select = Kéo để chọn
opt-auto-binary = Tự động (nhị phân)
opt-auto-decimal = Tự động (thập phân)

# Unit suffixes shown next to number inputs.
unit-days = ngày
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Háo hức
opt-lazy-default = Lười (mặc định)
opt-on = Bật
opt-on-default = Bật (mặc định)
opt-all = Tất cả
opt-weekly = Hằng tuần
opt-monthly = Hằng tháng
opt-name-asc = Tên tăng dần
opt-name-desc = Tên giảm dần
opt-size-asc = Kích thước tăng dần
opt-size-desc = Kích thước giảm dần
opt-modified-asc = Ngày sửa đổi tăng dần
opt-modified-desc = Ngày sửa đổi giảm dần
opt-compact = Gọn
opt-comfortable = Thoải mái
opt-details = Chi tiết
opt-thumbnails = Hình thu nhỏ
opt-local-db-default = Cơ sở dữ liệu cục bộ (mặc định)
opt-file-list = Danh sách tệp
opt-https-endpoint = Điểm cuối API HTTPS
opt-right-default = Phải (mặc định)
opt-bottom = Dưới
opt-or-and-default = OR > AND (mặc định)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (mặc định)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = Đỉnh thực (lấy mẫu gấp 4×, mặc định)
opt-sample-peak = Đỉnh mẫu
opt-auto-per-doc = Tự động (theo tài liệu)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (mặc định)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } bản sao · { $bytes }
dupe-group-same-contents = Cùng nội dung · { $size }
status-comparing-contents = Đang so sánh nội dung: { $done } trên { $total } tệp
status-file-list = Danh sách tệp: { $name }
status-file-list-truncated = Đang hiển thị 5.000 mục đầu tiên
refine-label = Trong kết quả
refine-input-label = Thu hẹp kết quả hiện tại
refine-placeholder = Nhập để thu hẹp, Enter để thêm
refine-count = { $shown } trên { $total }
refine-remove-chip = Bỏ bộ lọc { $term }
refine-clear = Xóa
refine-close = Đóng thanh thu hẹp
menu-search-within-results = Tìm trong kết quả
ctx-menu-label = Hành động với kết quả
ctx-open = Mở
ctx-reveal = Hiện trong trình quản lý tệp
ctx-view-hits = Xem kết quả khớp trong ngữ cảnh
ctx-open-with = Mở bằng
ctx-open-with-none = Không có ứng dụng nào được đăng ký
ctx-loading = Đang tải…
ctx-copy-contents = Sao chép nội dung
ctx-copy-as-file = Sao chép dưới dạng tệp
ctx-copy-path-list = Sao chép danh sách đường dẫn
ctx-quote-lines = Mỗi dòng một đường dẫn
ctx-quote-quoted = Trong dấu ngoặc kép
ctx-quote-space = Cách nhau bằng dấu cách
ctx-quote-escaped = Thoát ký tự cho shell
ctx-terminal-here = Mở terminal tại đây
ctx-delete = Xóa…
verb-failed = { $verb } thất bại: { $error }
hitviewer-title = Kết quả khớp trong { $name }
hitviewer-no-matches = Không có kết quả khớp
hitviewer-match-position = Khớp { $current } trên { $total }
hitviewer-prev = Trước
hitviewer-next = Tiếp
hitviewer-loading = Đang trích xuất…
hitviewer-extractor = Trích xuất bởi { $id }
hitviewer-truncated = Tài liệu đã được cắt bớt để hiển thị
hitviewer-keys = F3 tiếp · Shift+F3 trước · Esc đóng
close = Đóng
toast-dismiss = Bỏ qua
toast-file-list-opened = Đã mở { $name } — { $count } mục
toast-file-list-open-failed = Không mở được danh sách tệp: { $error }
toast-export-done = Đã xuất { $written } kết quả dưới dạng { $format }
toast-export-lossy = Đã xuất { $written } trên { $total } kết quả dưới dạng { $format }
toast-export-failed = Xuất thất bại: { $error }
toast-search-failed = Tìm kiếm thất bại: { $error }
toast-new-window-failed = Không thể mở cửa sổ tìm kiếm mới: { $error }
toast-settings-save-failed = Không thể lưu cài đặt: { $error }
toast-settings-reset-failed = Không thể khôi phục mặc định: { $error }
toast-index-root-failed = Không thể thêm { $path } vào chỉ mục: { $error }
report-button = Báo cáo
report-unavailable = Không thể mở trang báo cáo.
report-crashed = Lần trước Freally Sourcerer đã dừng đột ngột.
report-dismiss = Bỏ qua
settings-privacy-reports = Báo cáo lỗi chỉ được đề xuất khi Freally Sourcerer gặp lỗi hoặc bị sự cố. “Báo cáo” mở trang báo cáo trên freallyproducts.com trong trình duyệt của bạn và cho thấy chính xác nội dung của báo cáo: vị trí lỗi trong ứng dụng, phiên bản ứng dụng và hệ điều hành của bạn, và mỗi đường dẫn tệp chỉ còn lại tên tệp. Không có gì được gửi trừ khi bạn tự gửi từ trang đó.
logs-crash-drills = Diễn tập báo cáo sự cố
logs-simulate-crash = Mô phỏng một báo cáo sự cố
logs-force-crash = Buộc gây sự cố thử nghiệm và thoát
updates-check-now = Kiểm tra cập nhật ngay
updates-checking = Đang kiểm tra…
updates-last-checked = Lần kiểm tra gần nhất
updates-never-checked = Chưa bao giờ
updates-current = Bạn đang dùng bản phát hành mới nhất ({ $current }).
updates-available = Đã có phiên bản { $version }. Bạn đang dùng { $current }.
updates-confirm-title = Cài đặt bản cập nhật
updates-confirm-body = Đã có Freally Sourcerer { $version }.\n\nBạn đang dùng { $current }. Bạn có muốn đóng Freally Sourcerer và cài đặt phiên bản mới ngay bây giờ không?
updates-confirm-yes = Có, cài đặt
updates-confirm-no = Để sau
updates-installing = Đang tải và cài đặt { $version }… Freally Sourcerer sẽ đóng.
updates-failed = Cập nhật thất bại: { $error }
updates-notes-heading = Có gì mới
toast-copied-paths = Đã sao chép { $count } đường dẫn
toast-copied-contents = Đã sao chép nội dung của { $name }
toast-copied-files = Đã sao chép { $count } tệp
settings-node-custom-commands = Lệnh tùy chỉnh
settings-custom-commands-hint = Các lệnh bạn thêm ở đây sẽ xuất hiện trong menu chuột phải của kết quả. Dùng { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } và { "{" }ext{ "}" } trong đối số.
settings-custom-commands-empty = Chưa có lệnh tùy chỉnh nào.
settings-custom-commands-unnamed = Lệnh chưa đặt tên
settings-custom-commands-name = Tên
settings-custom-commands-program = Chương trình
settings-custom-commands-args = Đối số
settings-custom-commands-extensions = Chỉ cho các phần mở rộng
settings-custom-commands-add = Thêm lệnh
did-you-mean-label = Có phải bạn muốn tìm
menu-search-match-phonetic = Khớp phiên âm CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Tình trạng chỉ mục…
health-title = Tình trạng chỉ mục
health-loading = Đang đọc tình trạng chỉ mục…
health-all-good = Mọi vị trí được theo dõi đều đã cập nhật.
health-no-watched-roots = Chưa có thư mục nào được lập chỉ mục.
health-col-volume = Vị trí
health-col-status = Trạng thái
health-col-lag = Độ trễ
health-col-last-event = Thay đổi gần nhất
health-col-applied = Đã áp dụng
health-col-dropped = Bị bỏ
health-col-queue = Hàng đợi
health-status-live = Trực tiếp
health-status-scan-only = Chỉ quét
health-lag-value = { $last } ms (đỉnh { $max } ms)
health-no-events-yet = Chưa có thay đổi
health-never = Chưa bao giờ
health-ago = { $secs } giây trước
health-legend = Độ trễ là khoảng thời gian từ khi có thay đổi trên đĩa đến khi nó xuất hiện trong kết quả. “Đã áp dụng” đếm các sự kiện đã lập chỉ mục, sự kiện được gộp nằm trong ngoặc.
health-extraction-untracked = Tồn đọng trích xuất nội dung chưa được theo dõi.
health-extraction-backlog = Tồn đọng trích xuất nội dung: { $count }
health-fix-rebuild = Dựng lại chỉ mục
health-advice-journal-stream-reset = Hệ điều hành đã loại bỏ luồng thay đổi trên { $root }. Những thay đổi trong khoảng đó không có trong chỉ mục — dựng lại sẽ khôi phục chúng.
health-advice-events-dropped = { $count } thay đổi trên { $root } đến nhanh hơn khả năng lập chỉ mục và đã bị bỏ. Dựng lại sẽ khôi phục chúng.
health-advice-not-monitoring = Các thay đổi trên { $root } không được theo dõi, nên kết quả chỉ cập nhật khi quét lại thư mục.
health-advice-high-lag = Các thay đổi trên { $root } mất tới { $count } ms mới xuất hiện trong kết quả.
health-advice-queue-saturated = Hàng đợi thay đổi của { $root } gần đầy ({ $count } đang chờ); các thay đổi có thể bắt đầu bị bỏ.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = ngoại tuyến — { $name }
results-similarity-score = độ tương đồng { $score }
results-offline-badge-title = Ổ đĩa chứa tệp này chưa được kết nối. Mục này lấy từ danh mục mà Freally Sourcerer lưu cho thiết bị đó.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Hoàn tác
menu-edit-redo = Làm lại
menu-edit-bulk-rename = Đổi tên…
rename-title = Đổi tên { $count } mục đã chọn
rename-find = Tìm
rename-replace = Thay bằng
rename-use-regex = Biểu thức chính quy
rename-ignore-case = Bỏ qua hoa thường
rename-part = Áp dụng cho
rename-part-stem = Tên không có phần mở rộng
rename-part-full = Toàn bộ tên tệp
rename-case = Kiểu chữ
rename-case-none = Không đổi
rename-case-lower = chữ thường
rename-case-upper = CHỮ HOA
rename-case-title = Viết Hoa Đầu Từ
rename-counter-start = Bộ đếm từ
rename-hint = Dùng { "{" }n{ "}" } cho bộ đếm và { "{" }n:03{ "}" } để thêm số 0. Với biểu thức chính quy, $1 chèn một nhóm.
rename-col-before = Trước
rename-col-after = Sau
rename-col-status = Trạng thái
rename-status-ok = Sẽ đổi tên
rename-status-unchanged = Không đổi
rename-status-invalid = Tên không hợp lệ
rename-status-collision = Hai tệp sẽ trùng tên
rename-status-exists = Đã có tệp mang tên này
rename-invalid-empty = Tên sẽ bị trống
rename-invalid-path-separator = Tên không được chứa dấu phân cách thư mục
rename-invalid-dot-name = Tên không thể là . hoặc ..
rename-invalid-forbidden-character = Tên chứa ký tự không được phép
rename-invalid-reserved-name = Tên bị hệ điều hành dành riêng
rename-invalid-bad-pattern = Mẫu tìm kiếm không hợp lệ
rename-summary = { $count } tệp sẽ được đổi tên.
rename-blocked = Hãy sửa các dòng được đánh dấu trước khi đổi tên. Cho đến lúc đó không có gì thay đổi.
rename-apply = Đổi tên
rename-toast-done = Đã đổi tên { $count } tệp
rename-nothing-selected = Hãy chọn một số kết quả trước.
ops-toast-undone = Đã hoàn tác — khôi phục { $count } tệp
ops-toast-redone = Đã làm lại — đổi tên lại { $count } tệp
about-portable-on = Chế độ di động đang bật
about-portable-hint = Chỉ mục, cài đặt và dấu trang của bạn ở lại trong thư mục này. Không có gì được ghi vào máy tính này.
settings-results-natural-sort = Sắp xếp tự nhiên (file2 trước file10)
menu-search-ignore-punctuation = Bỏ qua dấu câu
menu-search-ignore-whitespace = Bỏ qua khoảng trắng
regex-builder-title = Trình tạo biểu thức chính quy
regex-builder-placeholder = Nhập một mẫu, ví dụ ^baocao-\d+
regex-builder-match-count = { $matched } trong { $total } tên đang hiển thị khớp
regex-builder-no-results = Hãy tìm kiếm trước — trình tạo thử mẫu của bạn trên các tên đang hiển thị.
regex-builder-cheatsheet = Bảng tra nhanh
regex-builder-flavor-note = Cú pháp Rust. Không có tham chiếu ngược và không có lookaround — công cụ tìm kiếm không hỗ trợ.
regex-builder-use = Dùng mẫu này
regex-cheat-any = Một ký tự bất kỳ
regex-cheat-classes = Chữ số, ký tự từ, khoảng trắng
regex-cheat-set = Một trong tập hợp, hoặc không thuộc tập hợp
regex-cheat-repeat = Không hoặc nhiều, một hoặc nhiều, tùy chọn
regex-cheat-count = Đúng bằng, ít nhất, hoặc một khoảng
regex-cheat-anchor = Đầu và cuối tên
regex-cheat-alt = Cái này hoặc cái kia
regex-cheat-inline-flag = Bỏ qua hoa thường từ đây
regex-cheat-noncapturing = Nhóm mà không bắt giữ
regex-cheat-escape = Thoát một ký tự đặc biệt
quicklook-title = Xem trước lớn
quicklook-position = { $at } trên { $total }
quicklook-hint = Phím mũi tên duyệt kết quả · Phím cách hoặc Esc để đóng
quicklook-open-native = Mở bằng Xem nhanh của macOS
menu-view-sidebar = Thanh bên
sidebar-title = Thanh bên
sidebar-bookmarks = Dấu trang
sidebar-filters = Bộ lọc
sidebar-volumes = Ổ đĩa
sidebar-recent = Tìm kiếm gần đây
sidebar-no-bookmarks = Chưa có dấu trang
sidebar-no-volumes = Chưa lập chỉ mục ổ đĩa nào
sidebar-no-recent = Chưa có gì
sidebar-clear-recent = Xóa
menu-tools-permission-health = Tình trạng quyền truy cập…
permissions-title = Tình trạng quyền truy cập
permissions-all-clear = Mọi thứ bạn yêu cầu Freally Sourcerer lập chỉ mục đều đọc được.
permissions-summary = { $denied } thư mục không đọc được vì bị từ chối truy cập, và { $other } thất bại vì lý do khác. Các tệp bên trong không có trong chỉ mục và sẽ không xuất hiện trong kết quả.
permissions-truncated = Còn { $dropped } mục nữa được đếm nhưng không liệt kê.
permissions-how-to-fix = Cách khắc phục
permissions-by-volume = Ở đâu
permissions-group-counts = { $denied } bị từ chối · { $other } khác
permissions-macos-granted = Freally Sourcerer đã có Quyền truy cập toàn bộ đĩa. Các thư mục dưới đây được bảo vệ bởi thứ khác — hãy kiểm tra chủ sở hữu và quyền của chúng.
permissions-macos-steps = macOS bảo vệ các thư mục này cho đến khi bạn cấp Quyền truy cập toàn bộ đĩa. Mở Quyền riêng tư & Bảo mật → Truy cập toàn bộ đĩa, bật Freally Sourcerer, thoát rồi mở lại Freally Sourcerer và quét lại.
permissions-macos-open-settings = Mở cài đặt Truy cập toàn bộ đĩa
permissions-macos-undetermined = Freally Sourcerer không xác định được liệu Quyền truy cập toàn bộ đĩa đã được cấp hay chưa, nên có thể đây không phải nguyên nhân.
permissions-linux-steps = Người dùng của bạn không đọc được các đường dẫn này. Hãy kiểm tra chủ sở hữu và chế độ của thư mục, hoặc gắn kết hệ thống tệp với quyền mà tài khoản của bạn có thể đi qua. Lập chỉ mục các đường dẫn toàn hệ thống có thể cần dịch vụ nền chạy với quyền nâng cao.
permissions-windows-steps = Một quy tắc truy cập của Windows từ chối tài khoản của bạn. Mở Thuộc tính → Bảo mật của thư mục để xem quy tắc nào đang áp dụng, hoặc chạy dịch vụ lập chỉ mục dưới người dùng có quyền đọc.
permissions-generic-steps = Hệ điều hành đã từ chối đọc các đường dẫn này. Hãy kiểm tra quyền của chúng.
status-paths-skipped = bỏ qua { $count } thư mục
media-open-externally = Mở bằng trình phát hệ thống
media-play-pause = Phát hoặc tạm dừng
media-seek = Tua
media-loop = Lặp
media-volume = Âm lượng

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — thấu kính thuộc tính. Tên thuộc tính bắt nguồn từ khóa sổ đăng ký và không được dịch.
lens-property = Thuộc tính
settings-lp-blurb = Đọc phần đầu của tệp — kích thước ảnh, EXIF, tác giả tài liệu, kiến trúc tệp nhị phân — ngay khi một truy vấn hỏi tới, rồi lưu kết quả cho đến khi tệp thay đổi.
settings-lp-enable = Bật thấu kính thuộc tính
settings-lp-budget = Giới hạn thời gian trích xuất mỗi tệp
section-lp-groups = Nhóm thuộc tính
section-lp-columns = Cột
settings-lp-auto-layouts = Tự đổi cột khi chỉ chọn một loại
section-lp-sqlite = Cơ sở dữ liệu SQLite
settings-lp-sqlite-blurb = Tên bảng và tên cột luôn được lập chỉ mục. Nội dung hàng thì không, trừ khi bạn bật mục này — một cơ sở dữ liệu trong thư mục tải về là dữ liệu ứng dụng của ai đó.
settings-lp-sqlite-rows = Lập chỉ mục các hàng đầu tiên của cột văn bản
column-add = Thêm cột
column-remove = Bỏ cột { $name }
stats-title = Thống kê kết quả
stats-open-hint = Hiện thống kê của các kết quả này
stats-loading = Đang tổng hợp…
stats-failed = Không thể tổng hợp các kết quả này: { $error }
stats-truncated = Đã đếm 200.000 kết quả đầu tiên; mọi con số bên dưới là mức tối thiểu.
stats-files = Tệp
stats-folders = Thư mục
stats-total-bytes = Tổng dung lượng
stats-dupe-groups = Nhóm trùng lặp
stats-dupe-freed = Giải phóng khi giữ một bản mỗi nhóm
stats-extremes = Giá trị cực trị
stats-largest = Lớn nhất
stats-oldest = Cũ nhất
stats-newest = Mới nhất
stats-by-kind = Theo loại
stats-by-extension = Theo phần mở rộng
yes = Có
no = Không

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Chiều rộng
property-height = Chiều cao
property-dimensions = Kích thước
property-aspect-ratio = Tỷ lệ khung hình
property-orientation = Hướng
property-megapixels = Megapixel
property-bit-depth = Độ sâu bit
property-color-space = Không gian màu
property-has-alpha = Có độ trong suốt
property-animated = Ảnh động
property-frame-count = Số khung hình
property-progressive = Lũy tiến
property-icc-profile = Hồ sơ ICC
property-date-taken = Ngày chụp
property-camera-make = Hãng máy ảnh
property-camera-model = Mẫu máy ảnh
property-iso = ISO
property-aperture = Khẩu độ
property-focal-length = Tiêu cự
property-flash = Đèn flash
property-has-gps = Có GPS
property-video-codec = Codec video
property-container = Định dạng chứa
property-duration = Thời lượng
property-resolution = Độ phân giải
property-framerate = Tốc độ khung hình
property-video-bitrate = Bitrate video
property-audio-tracks = Rãnh âm thanh
property-subtitle-tracks = Rãnh phụ đề
property-author = Tác giả
property-title = Tiêu đề
property-subject = Chủ đề
property-keywords = Từ khóa
property-page-count = Số trang
property-word-count = Số từ
property-created-with = Tạo bằng
property-binary-type = Loại tệp nhị phân
property-product-name = Tên sản phẩm
property-company = Công ty
property-file-version = Phiên bản tệp
property-product-version = Phiên bản sản phẩm
property-signature = Chữ ký
property-publisher = Nhà phát hành
property-package-name = Tên gói
property-package-version = Phiên bản gói
property-package-arch = Kiến trúc gói
property-package-vendor = Nhà cung cấp gói
property-package-format = Định dạng gói
property-bundle-id = Mã gói
property-link-target = Đích lối tắt
property-link-args = Tham số lối tắt
property-link-type = Loại lối tắt
property-broken-link = Lối tắt hỏng
property-entry-count = Số mục
property-compression-ratio = Tỷ lệ nén
property-encrypted-archive = Kho lưu trữ mã hóa
property-multi-volume = Nhiều phần
property-uncompressed-size = Kích thước chưa nén
property-font-family = Họ phông chữ
property-font-style = Kiểu phông chữ
property-font-weight = Độ đậm phông chữ
property-glyph-count = Số glyph
property-font-scripts = Hệ chữ viết
property-font-embedding = Nhúng
property-from = Từ
property-mail-to = Đến
property-mail-date = Ngày gửi
property-attachment-count = Số tệp đính kèm
property-message-count = Số thư
property-table-count = Số bảng
property-table-names = Tên bảng
property-column-names = Tên cột
property-row-count = Số hàng
property-artist = Nghệ sĩ
property-album-artist = Nghệ sĩ album
property-album = Album
property-genre = Thể loại
property-year = Năm
property-track = Số bài
property-composer = Nhà soạn nhạc
property-loop = Vòng lặp
property-root-note = Nốt gốc
property-tempo = Nhịp độ
property-beats = Số phách

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Thỏa thuận cấp phép người dùng cuối
eula-version = Phiên bản { $version }
eula-intro = Vui lòng xem thỏa thuận bên dưới. Bạn phải chấp nhận trước khi sử dụng Freally Sourcerer.
eula-scroll-hint = Cuộn đến cuối để bật "Tôi đồng ý".
eula-thanks = Cảm ơn bạn đã đọc.
eula-agree = Tôi đồng ý
eula-decline = Từ chối & Thoát
eula-error = Không thể lưu chấp nhận: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Thu nhỏ
titlebar-maximize = Phóng to
titlebar-restore = Khôi phục
titlebar-close = Đóng

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Xem trước { $name }
peek-play = Phát

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Thẻ…
ctx-note = Ghi chú…
ctx-add-to-collection = Thêm vào bộ sưu tập
ctx-new-collection = Bộ sưu tập mới…
ctx-remove-from-collection = Bỏ khỏi bộ sưu tập
tags-title-one = Thẻ của { $name }
tags-title-many = Thẻ của { $count } tệp
tags-none = Chưa có thẻ.
tags-remove = Bỏ { $tag }
tags-keep = Giữ { $tag }
tags-add-label = Thêm thẻ
tags-add-placeholder = công việc, khẩn
tags-hint = Phân cách các thẻ bằng dấu phẩy. Thẻ được giữ cạnh chỉ mục, không bao giờ trong tệp.
note-title = Ghi chú cho { $name }
note-label = Ghi chú
note-hint = Ghi chú trống sẽ xóa ghi chú.
collection-new-title = Bộ sưu tập mới
collection-rename-title = Đổi tên { $name }
collection-name-label = Tên
collection-name-quote = Tên không được chứa dấu ngoặc kép.
collection-delete-confirm = Xóa bộ sưu tập { $name }? Các tệp của nó vẫn ở nguyên chỗ.
sidebar-collections = Bộ sưu tập
sidebar-no-collections = Chưa có: nhấp chuột phải vào một kết quả, rồi chọn Thêm vào bộ sưu tập.
sidebar-collection-rename = Đổi tên { $name }
sidebar-collection-delete = Xóa { $name }
annotation-failed = Chưa lưu: { $error }
toast-tags-saved-one = Đã lưu thẻ
toast-tags-saved-many = Đã lưu thẻ cho { $count } tệp
toast-note-saved = Đã lưu ghi chú
toast-note-removed = Đã xóa ghi chú
toast-added-to-collection = Đã thêm { $count } vào { $name }
toast-removed-from-collection = Đã bỏ { $count } khỏi { $name }
toast-collection-renamed = Tên mới: { $name }
toast-collection-deleted = Đã xóa { $name }

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Sắp xếp macro…
macros-title = Macro
macros-hint = Macro thay cho một lượt tìm kiếm: đặt tên cho nó ở đây, rồi gõ tên kèm dấu hai chấm trong ô tìm kiếm, như work:. Viết $1$ trong lượt tìm kiếm của nó để nhận một giá trị, như by:lovelace.
macros-empty = Chưa có macro nào.
macros-name = Tên
macros-add = Thêm
macros-save = Lưu
macros-edit = Sửa
macros-refused = Chưa lưu: { $reason }
macros-query = Tìm kiếm

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Lưu ảnh chụp nhanh…
menu-search-snapshots = Ảnh chụp nhanh…
snapshots-title = Ảnh chụp nhanh
snapshots-save-label = Lưu lượt tìm kiếm trên màn hình với tên
snapshots-save = Lưu ảnh chụp nhanh
snapshots-empty = Chưa có ảnh chụp nhanh nào.
snapshots-meta = Tệp: { $count } · chụp { $date }
snapshots-compare = So sánh với hiện tại
snapshots-since = Kể từ “{ $name }”
snapshots-added = Thêm mới: { $count }
snapshots-gone = Đã mất: { $count }
snapshots-changed = Đã thay đổi: { $count }
snapshots-unchanged = Từ đó đến nay không có gì thay đổi.
snapshots-refused = Chưa thực hiện: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Theo dõi lượt tìm kiếm này…
monitors-title = Theo dõi
monitors-add-label = Theo dõi lượt tìm kiếm trên màn hình với tên
monitors-add = Theo dõi
monitors-empty = Chưa có mục theo dõi nào.
monitors-new-count = Mới: { $count }
monitors-paused = Tạm dừng khi Chế độ riêng tư đang bật
monitors-open = Mở
monitors-opened = Mới kể từ lần xem trước: { $count }
monitors-none-new = Không có gì mới kể từ lần xem trước.
monitors-refused = Chưa thực hiện: { $reason }
monitors-toast = { $name }: { $count } mới
sidebar-monitors = Theo dõi
sidebar-no-monitors = Không có mục theo dõi

## Build 9 (TASK-053): file hashes
checksum-ask = Để tìm mã kiểm tra này cần đọc { $files } tệp ({ $size }). Đọc ngay?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Tìm kiếm
tui-hint = ↑↓ di chuyển · Tab ống kính tiếp theo · Enter in đường dẫn · Esc thoát
tui-type-to-search = Gõ để tìm kiếm
tui-searching = Đang tìm…
tui-no-matches = Không có kết quả
tui-error = Trình lập chỉ mục không phản hồi: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Danh mục
catalogues-hint = Mọi ổ đĩa Sourcerer đã lập chỉ mục, dù đang cắm hay không. Tệp trên ổ đã rút vẫn tìm thấy được; đổi tên một danh mục để phân biệt các ổ, hoặc quên ổ bạn sẽ không cắm lại.
catalogues-empty = Chưa có ổ đĩa nào được lập chỉ mục.
catalogues-online = Đang cắm
catalogues-offline = Không cắm
catalogues-name = Tên
catalogues-rename = Đổi tên
catalogues-mount = Gắn tại
catalogues-last-seen = Thấy lần cuối
catalogues-holds = Chứa
catalogues-totals = Tệp: { $files } · { $size }
catalogues-forget = Quên…
catalogues-forget-plugged-in = Không thể quên một ổ đang cắm.
catalogues-forget-confirm = Quên “{ $name }”? Các tệp của nó rời khỏi chỉ mục của Sourcerer (tệp: { $files }, { $size }); các tệp trên ổ không bị động đến. Khi cắm lại, ổ được lập chỉ mục lại từ đầu.
catalogues-forgotten = Đã quên “{ $name }” (tệp: { $files }).
catalogues-failed = Không thể thay đổi danh mục: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Trợ năng
a11y-hint = Các màu mang ý nghĩa được tô lại theo chế độ bạn chọn; mỗi ý nghĩa còn có một từ hoặc một dấu hiệu.
a11y-color-vision = Thị giác màu
a11y-color-vision-none = Tiêu chuẩn
a11y-color-vision-red-green = Đỏ-lục
a11y-color-vision-blue-yellow = Lam-vàng
a11y-color-vision-mono = Đơn sắc
a11y-contrast = Độ tương phản
a11y-contrast-system = Theo hệ thống
a11y-contrast-normal = Bình thường
a11y-contrast-high = Cao
a11y-motion = Chuyển động
a11y-motion-system = Theo hệ thống
a11y-motion-on = Giảm
a11y-motion-off = Đầy đủ
a11y-text-size = Cỡ chữ

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Cho các PC khác của bạn trong cùng mạng gia đình tìm kiếm chỉ mục của PC này. Chúng thấy tên tệp và thư mục, vị trí, kích thước và ngày của chúng, không bao giờ thấy nội dung bên trong tệp. Chỉ PC có địa chỉ mạng riêng và giữ mã thông báo mới vào được. Không có gì lắng nghe cho đến khi bạn bật lên, và không có gì được thông báo trên mạng.
lan-enable = Cho các PC khác tìm kiếm PC này
lan-listening = Đang lắng nghe trên { $address }.
lan-not-listening = Không lắng nghe: { $error }
lan-off = Tắt: không có gì lắng nghe.
lan-started = Giờ các PC khác có thể tìm kiếm PC này.
lan-fingerprint = Chứng chỉ của PC này (PC kia hiển thị đúng chứng chỉ này khi kết nối lần đầu):
lan-token-section = Mã thông báo
lan-token-once = Mã thông báo, chỉ hiển thị lần này. Hãy sao chép sang PC kia:
lan-token-copy = Sao chép mã thông báo
lan-token-copied = Đã sao chép mã thông báo.
lan-token-kept = Đã có mã thông báo. Mã chỉ hiển thị khi được tạo: hãy tạo mã mới nếu bạn cần lại (mã cũ khi đó ngừng hoạt động).
lan-token-none = Mã thông báo được tạo khi bạn bật lần đầu.
lan-token-made = Đã tạo mã thông báo mới; mã cũ không còn dùng được.
lan-failed = Thất bại: { $error }
lan-remotes-intro = Các PC mà PC này đã kết nối, và chứng chỉ mỗi PC hiển thị lần đầu. Hãy quên một PC để kết nối lại từ đầu sau khi nó tạo chứng chỉ mới.
lan-remotes-none = Chưa có. Công cụ › Kết nối tới Sourcerer khác… kết nối tới một PC.
lan-remotes-forget = Quên
lan-remotes-forget-named = Quên { $name }
lan-remotes-searched = đang được tìm
connect-title = Kết nối tới Sourcerer khác
connect-address = Địa chỉ:
connect-token = Mã thông báo:
connect-hint = Địa chỉ của PC kia trong mạng gia đình của bạn, ví dụ 192.168.1.20 (thêm :cổng nếu không phải 7437), và mã thông báo hiển thị trong Tùy chọn › Tìm kiếm từ PC khác của nó. Để trống mã thông báo cho PC bạn đã từng kết nối.
connect-go = Kết nối
connect-trust-question = Chứng chỉ này đã trả lời. Hãy so sánh với chứng chỉ trong Tùy chọn › Tìm kiếm từ PC khác trên PC đó, và chỉ kết nối nếu chúng trùng khớp:
connect-trust = Trùng khớp: kết nối
connect-connected = Đang tìm trên { $name }.
connect-error-address = Đó không phải là một địa chỉ.
connect-error-unreachable = Không thể kết nối tới: { $error }
connect-error-changed = Chứng chỉ của nó đã thay đổi kể từ lần kết nối trước. Nếu PC đó đã tạo chứng chỉ mới, hãy quên nó trong Tùy chọn › Các PC khác, rồi kết nối lại.
connect-error-token = Mã thông báo bị từ chối.
connect-error-tries = Quá nhiều mã thông báo sai: hãy thử lại sau một phút.
connect-error-not-connected = Chưa kết nối tới PC nào khác.
connect-error-refused = Bị từ chối: { $error }
results-remote-badge = trên { $name }
results-remote-badge-title = Tìm thấy trên PC khác: mở trên PC đó, không phải ở đây
remote-open-there = { $name } nằm trên { $pc }: hãy mở trên PC đó.
