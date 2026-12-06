# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Satu pencarian. Setiap sumber. Setiap OS.
window-title = Freally Sourcerer
search-placeholder = Cari…
about-version = Versi { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Siap
status-indexed = Terindeks ({ $count } berkas)
status-indexing = Mengindeks… { $done }/{ $total }
status-paused = Dijeda
status-error = Galat
status-result-count-one = { $count } hasil
status-result-count-many = { $count } hasil
status-selection = · { $count } dipilih
status-selection-size = Dipilih: { $size }
status-query-timing = Kueri: { $ms } ms
status-endpoint-local = DB Lokal
status-endpoint-remote = Mencari di { $name }

menu-file = Berkas
menu-edit = Edit
menu-view = Tampilan
menu-search = Cari
menu-bookmarks = Markah
menu-tools = Alat
menu-help = Bantuan

theme-system = Sistem
theme-light = Terang
theme-dark = Gelap

lens-filename = Nama Berkas
lens-content = Konten
lens-audio = Audio
lens-similarity = Kemiripan
lens-similarity-section = Mungkin maksud Anda

parse-error-empty = Ketik kueri untuk memulai.
parse-error-unknown = Sintaks tidak dikenali di sekitar sini.

action-open = Buka
action-reveal = Tampilkan di folder
action-copy-path = Salin path
action-copy-name = Salin nama
action-delete = Hapus

quick-filter-audio = Audio
quick-filter-video = Video
quick-filter-image = Gambar
quick-filter-document = Dokumen
quick-filter-executable = Berkas Eksekusi
quick-filter-archive = Arsip

wizard-title = Selamat datang di Freally Sourcerer
wizard-step-roots = Pilih yang akan diindeks
wizard-step-hotkey = Pilih tombol pintas global
wizard-step-locale = Pilih bahasa Anda
wizard-step-theme = Pilih tema
wizard-finish = Selesai

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Opsi
settings-search-placeholder = Cari opsi…
settings-restore-defaults = Kembalikan ke Bawaan
settings-ok = OK
settings-cancel = Batal
settings-apply = Terapkan

# Tree nav groups (PRD §8.1.1).
settings-group-general = Umum
settings-group-indexes = Indeks
settings-group-lenses = Lensa
settings-group-network = Jaringan

# Tree nav leaves.
settings-node-ui = UI
settings-node-home = Beranda
settings-node-search = Cari
settings-node-results = Hasil
settings-node-view = Tampilan
settings-node-context-menu = Menu Konteks
settings-node-fonts-colors = Font & Warna
settings-node-keyboard = Papan Ketik
settings-node-history = Riwayat
settings-node-indexes-top = (tingkat atas)
settings-node-volumes = Volume
settings-node-folders = Folder
settings-node-file-lists = Daftar Berkas
settings-node-exclude = Kecualikan
settings-node-https-server = Cari dari PC lain
settings-node-etp-api = PC lain
settings-node-privacy = Privasi & Pembaruan
settings-node-logs = Log & Debug
settings-node-backup = Cadangkan, Ekspor, Reset
settings-node-locale = Lokal
settings-node-about = Tentang

# §8.2 General → UI.
settings-ui-theme = Tema
settings-ui-run-bg = Jalankan di latar belakang
settings-ui-run-bg-hint = Menutup jendela membiarkan Sourcerer tetap berjalan di baki (perlu ikon baki untuk kembali); Berkas › Keluar menutupnya.
settings-ui-show-tray = Tampilkan ikon baki / bilah menu
settings-ui-single-click-tray = Klik tunggal baki / bilah menu
settings-ui-new-window-from-tray = Buka jendela baru dari ikon baki
tray-show = Tampilkan Freally Sourcerer
settings-ui-new-window-on-launch = Buka jendela baru saat menjalankan Freally Sourcerer
settings-ui-search-as-you-type = Cari sambil mengetik
settings-ui-select-on-mouse-click = Pilih pencarian saat klik tetikus
settings-ui-focus-on-activate = Fokuskan pencarian saat diaktifkan
settings-ui-full-row-select = Pilih seluruh baris
settings-ui-single-click-open = Buka dengan klik tunggal
settings-ui-underline-titles = Garis bawahi judul ikon
settings-ui-row-density = Kepadatan hasil
settings-ui-row-density-compact = Padat (32 px)
settings-ui-row-density-comfortable = Nyaman (44 px)
settings-ui-show-timing-badges = Tampilkan lencana waktu per lensa
settings-ui-anim-crossfade = Transisi tema beranimasi

# §8.3 General → Home.
settings-home-match-case = Cocokkan huruf besar/kecil
settings-home-match-whole-word = Cocokkan seluruh kata
settings-home-match-path = Cocokkan path
settings-home-match-diacritics = Cocokkan diakritik
settings-home-match-regex = Cocokkan regex
settings-home-search = Cari (kueri bawaan kustom)
settings-home-filter = Filter
settings-home-sort = Urutkan
settings-home-view = Tampilan
settings-home-index = Indeks
settings-home-default-lens-visibility = Visibilitas lensa bawaan
settings-home-default-lens-result-limits = Batas hasil lensa bawaan

# §8.4 General → Search.
settings-search-fast-ascii = Pencarian ASCII cepat
settings-search-mp-sep = Cocokkan path saat istilah pencarian memuat pemisah path
settings-search-mw-fn = Cocokkan seluruh nama berkas saat memakai wildcard
settings-search-lit-ops = Izinkan operator literal
settings-search-paren = Izinkan pengelompokan tanda kurung
settings-search-env = Perluas variabel lingkungan
settings-search-fwd-slash = Ganti garis miring depan dengan garis miring belakang
settings-search-precedence = Prioritas operator
settings-search-strict-everything = Mode sintaks ketat Everything
settings-search-auto-regex = Deteksi regex otomatis
settings-search-mod-comp = Pelengkapan pengubah
settings-search-parse-tree = Tampilkan parse-tree saat diarahkan

# §8.5 General → Results.
settings-results-hide-empty = Sembunyikan hasil saat pencarian kosong
settings-results-clear-on-search = Hapus pilihan saat mencari
settings-results-close-on-execute = Tutup jendela saat mengeksekusi
settings-results-dbl-path = Buka path dengan klik ganda di kolom path
settings-results-auto-scroll = Gulir tampilan secara otomatis
settings-results-dquote-copy = Salin tanda kutip ganda sebagai path
settings-results-no-ext-rename = Jangan pilih ekstensi saat mengganti nama
settings-results-sort-date-desc = Urutkan tanggal menurun dahulu
settings-results-sort-size-desc = Urutkan ukuran menurun dahulu
settings-results-list-focus = Fokus daftar hasil
settings-results-icon-prio = Prioritas pemuatan ikon
settings-results-thumb-prio = Prioritas pemuatan gambar mini
settings-results-ext-prio = Prioritas pemuatan informasi lanjutan
settings-results-group-by-lens = Kelompokkan hasil berdasarkan lensa
settings-results-snippet-inline = Tampilkan pratinjau cuplikan sebaris

# §8.6 General → View.
settings-view-double-buffer = Buffer ganda
settings-view-alt-rows = Warna baris berselang-seling
settings-view-row-mouseover = Tampilkan sorotan baris saat tetikus di atas
settings-view-highlight-terms = Tampilkan istilah pencarian tersorot
settings-view-status-show-selected = Tampilkan item terpilih di bilah status
settings-view-rc-with-sel = Tampilkan jumlah hasil bersama jumlah pilihan
settings-view-status-show-size = Tampilkan ukuran di bilah status
settings-view-tooltips = Tampilkan tooltip
settings-view-update-on-scroll = Perbarui tampilan segera setelah menggulir
settings-view-size-format = Format ukuran
settings-view-selection-rect = Persegi panjang pilihan
settings-view-audio-badges = Tampilkan lencana LUFS / codec / durasi pada baris audio
settings-view-similarity-score = Tampilkan skor kemiripan pada baris kemiripan
settings-view-preview-pane = Panel pratinjau
settings-view-hover-preview = Tampilkan pratinjau saat diarahkan
settings-view-hover-delay = Pratinjau saat diarahkan terbuka setelah
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } dtk
settings-view-hover-sound = Pratinjau saat diarahkan memutar suara

# §8.7 General → Context Menu.
settings-context-menu-visibility = Visibilitas
settings-context-menu-show = Tampilkan
settings-context-menu-shift = Tampilkan hanya saat Shift ditahan
settings-context-menu-hide = Sembunyikan
settings-context-menu-command = Makro perintah
settings-context-menu-open-folders = Buka (Folder)
settings-context-menu-open-files = Buka (Berkas)
settings-context-menu-open-path = Buka Path
settings-context-menu-explore = Jelajahi
settings-context-menu-explore-path = Jelajahi Path
settings-context-menu-copy-name = Salin Nama ke Papan Klip
settings-context-menu-copy-path = Salin Path ke Papan Klip
settings-context-menu-copy-full-name = Salin Nama Lengkap ke Papan Klip
settings-context-menu-reveal = Tampilkan di Freally Sourcerer
settings-context-menu-send-to = Kirim ke Freally Sourcerer (path)

# §8.8 General → Fonts & Colors.
settings-fc-font = Font
settings-fc-size = Ukuran
settings-fc-state-normal = Normal
settings-fc-state-highlighted = Tersorot
settings-fc-state-current-sort = Urutan Saat Ini
settings-fc-state-current-sort-h = Urutan Saat Ini (Tersorot)
settings-fc-state-selected = Terpilih
settings-fc-state-selected-h = Terpilih (Tersorot)
settings-fc-state-inactive-selected = Terpilih Tidak Aktif
settings-fc-state-inactive-selected-h = Terpilih Tidak Aktif (Tersorot)
settings-fc-foreground = Latar Depan
settings-fc-background = Latar Belakang
settings-fc-bold = Tebal
settings-fc-italic = Miring
settings-fc-default = Bawaan
settings-fc-per-lens-accent = Aksen Per-Lensa
settings-fc-theme-inherit = Balik otomatis warna kustom saat ganti tema

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Tombol Pintas Global
settings-keyboard-hotkey-unavailable = { $chord } tidak dapat digunakan: program lain atau sistem sudah memakainya.
settings-keyboard-new-window = Tombol Pintas jendela baru
settings-keyboard-show-window = Tombol Pintas tampilkan jendela
settings-keyboard-toggle-window = Tombol Pintas alihkan jendela
settings-keyboard-show-commands = Tampilkan perintah yang memuat
settings-keyboard-add-chord = + Tambah kombinasi
settings-keyboard-remove-chord = Hapus

# §8.10 History.
settings-history-search-enable = Aktifkan riwayat pencarian
settings-history-search-keep = Simpan riwayat pencarian selama { $days } hari
settings-history-run-enable = Aktifkan riwayat jalankan
settings-history-run-keep = Simpan riwayat jalankan selama { $days } hari
settings-history-clear-now = Hapus Sekarang
settings-history-privacy-mode = Mode privasi
settings-history-per-lens = Riwayat per-lensa

# §8.11 Indexes (top-level).
settings-ix-database-location = Lokasi basis data
settings-ix-multiuser = Nama berkas basis data multi-pengguna
settings-ix-compress = Kompresi basis data
settings-ix-recent-changes = Indeks perubahan terbaru
settings-ix-file-size = Indeks ukuran berkas
settings-ix-fast-size-sort = Urutan ukuran cepat
settings-ix-folder-size = Indeks ukuran folder
settings-ix-fast-folder-size-sort = Urutan ukuran folder cepat
settings-ix-date-created = Indeks tanggal dibuat
settings-ix-fast-date-created = Urutan tanggal dibuat cepat
settings-ix-date-modified = Indeks tanggal diubah
settings-ix-fast-date-modified = Urutan tanggal diubah cepat
settings-ix-date-accessed = Indeks tanggal diakses
settings-ix-fast-date-accessed = Urutan tanggal diakses cepat
settings-ix-attributes = Indeks atribut
settings-ix-fast-attributes = Urutan atribut cepat
settings-ix-fast-path-sort = Urutan path cepat
settings-ix-fast-extension-sort = Urutan ekstensi cepat
settings-ix-force-rebuild = Paksa Bangun Ulang
settings-ix-compact = Padatkan Indeks
settings-ix-verify = Verifikasi Indeks
settings-ix-integrity-policy = Kebijakan integritas indeks
settings-ix-memory-budget = Anggaran memori untuk pengindeks
settings-ix-throttle = Pembatasan pengindeksan latar belakang

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Sertakan otomatis volume tetap baru
settings-vol-auto-removable = Sertakan otomatis volume lepasan baru
settings-vol-detected = Volume terdeteksi
settings-vol-include = Sertakan dalam indeks
settings-vol-include-only = Sertakan saja (glob/regex)
settings-vol-enable-usn = Aktifkan USN Journal
settings-vol-enable-fsevents = Aktifkan aliran FSEvents
settings-vol-enable-inotify = Aktifkan inotify (atau fanotify jika dengan hak akses tinggi)
settings-vol-buffer = Ukuran buffer journal (KB)
settings-vol-allocation-delta = Delta alokasi (KB)
settings-vol-load-recent = Muat perubahan terbaru dari journal saat memulai
settings-vol-monitor = Pantau perubahan
settings-vol-recreate-journal = Buat ulang journal
settings-vol-reset-stream = Reset aliran FSEvents
settings-vol-upgrade-fanotify = Tingkatkan ke fanotify (polkit)
settings-vol-remove = Hapus

# §8.13 Indexes → Folders.
settings-folders-watched = Folder yang dipantau
settings-folders-add = Tambah…
settings-folders-rescan-now = Pindai Ulang Sekarang
settings-folders-rescan-all = Pindai Ulang Semua Sekarang
settings-folders-monitor = Coba pantau perubahan
settings-folders-buffer = Ukuran buffer
settings-folders-rescan-on-full = Pindai ulang saat buffer penuh

# §8.14 Indexes → File Lists.
settings-flists-add = Tambah…
settings-flists-monitor = Pantau perubahan
settings-flists-editor = Editor Daftar Berkas…
settings-flists-format = Format daftar berkas
settings-flists-format-text = Teks (satu path per baris)
settings-flists-format-json = JSON (dengan metadata)
settings-flists-format-srcb = Freally Bundle (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Kecualikan berkas dan folder tersembunyi
settings-exclude-system = Kecualikan berkas dan folder sistem
settings-exclude-list-en = Aktifkan daftar pengecualian
settings-exclude-folders = Kecualikan folder
settings-exclude-include-only-files = Sertakan berkas saja (glob)
settings-exclude-files = Kecualikan berkas (glob)
settings-exclude-os-recommended = Terapkan pengecualian yang direkomendasikan OS
settings-exclude-by-class = Kecualikan berdasarkan kelas ekstensi

# §8.16 Lenses → Filename.
settings-lf-trigram = Agresivitas pra-filter trigram
settings-lf-suffix-mem = Anggaran memori suffix-array
settings-lf-wildcard-limit = Batas perluasan wildcard
settings-lf-regex-timeout = Batas waktu regex

# §8.17 Lenses → Content.
settings-lc-enable = Aktifkan lensa konten
settings-lc-time-budget = Anggaran waktu per dokumen
settings-lc-mem-ceiling = Batas memori per dokumen
settings-lc-snippet-len = Panjang cuplikan
settings-lc-stop-words = Bahasa stop-word
settings-lc-re-extract = Ekstrak ulang saat pengaturan berubah
settings-lc-verify-blobs = Verifikasi checksum blob teks terekstrak saat dibaca

# §8.18 Lenses → Audio.
settings-la-enable = Aktifkan lensa audio
settings-la-lufs-ref = Standar referensi LUFS
settings-la-peak-compute = Hitung puncak via
settings-la-silence-thresh = Ambang keheningan
settings-la-re-extract-modify = Ekstrak ulang saat peristiwa Modify

# §8.19 Lenses → Similarity.
settings-ls-enable = Aktifkan lensa kemiripan
settings-ls-sig-size = Ukuran tanda tangan MinHash (k)
settings-ls-bands = Pita LSH
settings-ls-recall = Ambang recall
settings-ls-result-cap = Batas hasil

# §8.20 Lenses → Custom.
settings-custom-registry = Registri
settings-custom-trust = Tepercaya
settings-custom-refresh-hashes = Segarkan hash

# §8.21-§8.22 Network.
settings-net-bind = Dengarkan di alamat
settings-net-port = Dengarkan di port
settings-net-token-regen = Buat token baru

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Pembaruan otomatis
settings-privacy-prerelease = Saluran pra-rilis
settings-privacy-network-policy = Kebijakan panggilan jaringan

# §8.24 Logs & Debug.
settings-logs-level = Tingkat log
settings-logs-location = Lokasi berkas log
settings-logs-retention = Retensi log
settings-logs-debug-overlay = Tampilkan overlay debug
settings-logs-open-folder = Buka folder log
settings-logs-export-bundle = Ekspor paket diagnostik

# §8.25 Backup, Export, Reset.
settings-backup-export = Ekspor pengaturan
settings-backup-import = Impor pengaturan
settings-backup-export-bookmarks = Ekspor paket markah
settings-backup-import-bookmarks = Impor paket markah
settings-backup-reset-all = Reset semua pengaturan ke bawaan

# §8.26 Locale.
settings-locale-current = Lokal saat ini
settings-locale-rtl-preview = Pratinjau RTL
settings-locale-date-format = Format tanggal
settings-locale-number-format = Format angka

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Lisensi
settings-about-credits = Kredit
settings-about-notices = Pemberitahuan sumber terbuka

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Wisaya jalankan pertama
wizard-step-of-total = Langkah { $step } dari { $total }
wizard-roots-hint = Tambahkan folder atau volume yang ingin dipantau Freally Sourcerer. Anda dapat mengubahnya nanti dari pengaturan Indeks.
wizard-browse = Telusuri…
wizard-roots-placeholder = …atau tempel sebuah path
wizard-roots-add = Tambah
wizard-roots-remove = Hapus
wizard-roots-empty = Belum ada root yang dikonfigurasi.
wizard-locale-hint = Freally Sourcerer tersedia dalam 18 bahasa. Anda dapat beralih nanti.
wizard-theme-hint = Sistem mengikuti pengaturan tampilan OS Anda.
wizard-back = Kembali
wizard-next = Berikutnya

# Status bar polish.
statusbar-hotkey-hint = Tombol Pintas: { $hotkey }
statusbar-cycle-theme = Putar tema
statusbar-indexed-suffix = terindeks

# Results / lenses.
lens-expand = Bentangkan lensa
lens-collapse = Ciutkan lensa
lens-no-matches = Tidak ada kecocokan di lensa ini.

# Preview pane.
preview-header = Pratinjau
preview-loading = Memuat…
preview-select-file = Pilih berkas untuk dipratinjau.
preview-unavailable = Pratinjau tidak tersedia

# Bookmarks.
bookmarks-label = ★ Markah
bookmarks-empty-hint = Belum ada markah. Tekan Ctrl+D untuk menyimpan kueri saat ini.
bookmarks-organize-title = Atur Markah
bookmarks-organize-empty = Belum ada markah.
bookmarks-rename = Ganti Nama
bookmarks-close = Tutup

# Settings tree extras.
settings-group-history = Riwayat
settings-group-privacy = Privasi & Pembaruan
settings-group-logs = Log & Debug
settings-group-backup = Cadangkan, Ekspor, Reset
settings-tree-custom-lens = Kustom
settings-unsaved-changes = perubahan belum disimpan

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Hak Cipta © 2026 Mike Weaver.
about-close = Tutup
about-notices = Pemberitahuan pihak ketiga

# Connect endpoint dialog.

# UI panel.
ui-hint = Tema, integrasi baki / bilah menu, cari sambil mengetik, kepadatan baris. Kesetaraan langsung dengan voidtools-Everything plus tambahan Freally Sourcerer yang ditandai dengan (+).
ui-section-theme = Tema
ui-theme-system-default = Sistem (bawaan)
ui-section-tray = Baki / Bilah Menu
ui-section-search-behavior = Perilaku Pencarian
ui-section-result-rows = Baris Hasil
ui-single-click-system-default = Pengaturan sistem (bawaan)
ui-single-click-always = Selalu klik tunggal
ui-single-click-always-double = Selalu klik ganda
ui-underline-always = Selalu
ui-underline-on-hover = Saat diarahkan
ui-underline-never = Tidak pernah

# Home panel.
home-hint = Bawaan dimuat saat aplikasi dijalankan — setiap menu turun dapat tetap di "Gunakan nilai terakhir" atau menyematkan nilai tetap. Visibilitas lensa / batas hasil adalah tambahan Freally Sourcerer (+).
home-section-match = Bawaan Pencocokan
home-section-search-sort = Bawaan Pencarian & Pengurutan
home-search-placeholder = Kosong secara bawaan
home-section-index = Sumber Indeks
home-file-list-path = Path daftar berkas
home-https-endpoint = URL endpoint API HTTPS
home-endpoint-token = Token (sidik jari ditampilkan)

# Backup panel.
backup-section-settings = Pengaturan (+)
backup-section-bookmarks = Markah + Pengekstrak Kustom (+)
backup-section-reset = Reset
backup-toast-exported = Pengaturan diekspor ke { $path }
backup-toast-export-failed = Ekspor gagal: { $error }
backup-toast-imported = Pengaturan diimpor
backup-toast-import-failed = Impor gagal: { $error }
backup-toast-bookmarks-exported = Markah diekspor
backup-toast-bookmarks-export-failed = Ekspor markah gagal: { $error }
backup-toast-bookmarks-imported = Markah diimpor
backup-toast-bookmarks-import-failed = Impor markah gagal: { $error }
backup-confirm-reset = Reset semua pengaturan ke bawaan? Ini tidak dapat dibatalkan (dialog tetap terbuka).
backup-confirm-import-commands = Berkas pengaturan ini menambahkan perintah khusus yang dapat menjalankan program di komputer Anda: { $programs }. Impor?
backup-toast-reset = Semua pengaturan direset

# Keyboard panel.
keyboard-section-global = Tombol Pintas Global
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Perintah
keyboard-placeholder-command = id perintah (mis. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Riwayat Pencarian
history-section-run = Riwayat Jalankan
history-section-privacy = Privasi (+)
history-record-filename = Rekam riwayat lensa nama berkas
history-record-content = Rekam riwayat lensa konten
history-record-audio = Rekam riwayat lensa audio
history-record-similarity = Rekam riwayat lensa kemiripan

# Locale panel.
locale-section-language = Bahasa (+)
locale-section-time-date = Waktu / Tanggal (+)
locale-date-os = Bawaan OS
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Kustom
locale-date-custom-format = Format kustom
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Angka (+)
locale-number-os = Bawaan OS
locale-number-custom = Kustom
locale-thousands-sep = Pemisah ribuan
locale-decimal-sep = Pemisah desimal

# Folders panel.
folders-hint = Folder tambahan yang dipantau di luar volume bawaan.
folders-list-title = Folder yang dipantau
folders-empty = Belum ada folder ditambahkan.
folders-remove = Hapus
folders-section-title-dynamic = Pengaturan untuk { $path }
folders-section-schedule = Jadwal pindai ulang
folders-schedule-daily = Setiap hari pukul HH:MM
folders-schedule-hours = Setiap N jam
folders-schedule-minutes = Setiap N menit
folders-minutes = Menit
folders-network-note = Folder di mesin lain: folder ini tidak punya jurnal perubahan yang bisa dibaca PC ini, jadi dipindai ulang sesuai jadwalnya (setiap 30 menit kecuali Anda mengubahnya), tidak pernah dipantau.
folders-schedule-never = Tidak pernah
folders-hour = Jam
folders-minute = Menit
folders-hours = Jam
folders-id-label = ID Folder (hanya-baca)
folders-select-prompt = Pilih folder untuk mengonfigurasinya.
folders-section-extras = Tambahan Freally Sourcerer (+)
folders-extras-note = Pindai ulang saat melanjutkan dari tidur aktif secara bawaan di build ini; tombolnya bergabung dengan kontrol tingkat-folder pada penyempurnaan Fase 13.

# Volumes panel.
volumes-hint = Analog lintas platform dari panel NTFS / ReFS voidtools-Everything. Mendeteksi otomatis NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Sertakan otomatis
volumes-list-title = Volume terdeteksi
volumes-detecting = Mendeteksi…
volumes-empty = Tidak ada volume terdeteksi.
volumes-select-prompt = Pilih volume untuk mengonfigurasinya.

# About panel polish.
about-section-version = Versi (+)
about-section-license = Lisensi (+)
about-license-text = Perangkat lunak bebas di bawah GNU AGPL, versi 3. Lisensi komersial tersedia atas permintaan.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Kredit (+)
about-credits-inspired = Terinspirasi oleh Everything dari voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Repositori proyek

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Berisi perintah untuk bekerja dengan Freally Sourcerer.
menu-file-new-window = Jendela Pencarian Baru
menu-file-open-list = Buka Daftar Berkas…
menu-file-close-list = Tutup Daftar Berkas
menu-file-close = Tutup
menu-file-export-results = Ekspor Hasil…
menu-file-exit = Keluar

# Edit menu.
menu-edit-hint = Berisi perintah untuk mengedit hasil pencarian.
menu-edit-cut = Potong
menu-edit-copy = Salin
menu-edit-paste = Tempel
menu-edit-copy-to-folder = Salin ke Folder…
menu-edit-move-to-folder = Pindahkan ke Folder…
menu-edit-select-all = Pilih Semua
menu-edit-invert-selection = Balik Pilihan
menu-edit-delete = Hapus…
menu-edit-select-dupes = Pilih duplikat
menu-edit-keep-oldest = Simpan yang terlama
menu-edit-keep-newest = Simpan yang terbaru
menu-edit-keep-shortest = Simpan jalur terpendek
delete-confirm-bin-one = Pindahkan file ini ke Recycle Bin?
delete-confirm-bin-many = Pindahkan { $count } file ini ke Recycle Bin?
delete-confirm-trash-one = Pindahkan file ini ke Tempat Sampah?
delete-confirm-trash-many = Pindahkan { $count } file ini ke Tempat Sampah?
menu-edit-advanced = Lanjutan
menu-edit-copy-full-name = Salin Nama Lengkap
menu-edit-copy-path = Salin Path
menu-edit-copy-filename = Salin Nama Berkas
menu-edit-copy-as-json = Salin sebagai JSON
menu-edit-copy-with-metadata = Salin dengan metadata

# View menu.
menu-view-hint = Berisi perintah untuk memanipulasi tampilan.
menu-view-filters = Filter
menu-view-preview = Pratinjau
menu-view-status-bar = Bilah Status
menu-view-thumbs-xl = Gambar Mini Ekstra Besar
menu-view-thumbs-l = Gambar Mini Besar
menu-view-thumbs-m = Gambar Mini Sedang
menu-view-details = Detail
menu-view-window-size = Ukuran Jendela
menu-view-window-size-hint = Berisi perintah untuk menyesuaikan ukuran jendela.
menu-view-window-small = Kecil
menu-view-window-medium = Sedang
menu-view-window-large = Besar
menu-view-window-auto = Pas Otomatis
menu-view-zoom = Zoom
menu-view-zoom-hint = Berisi perintah untuk menyesuaikan ukuran font dan ikon.
menu-view-zoom-in = Perbesar
menu-view-zoom-out = Perkecil
menu-view-zoom-reset = Reset
menu-view-sort-by = Urutkan berdasarkan
menu-view-sort-by-hint = Berisi perintah untuk mengurutkan daftar hasil.
menu-view-sort-name = Nama
menu-view-sort-path = Path
menu-view-sort-size = Ukuran
menu-view-sort-ext = Ekstensi
menu-view-sort-type = Tipe
menu-view-sort-modified = Tanggal Diubah
menu-view-sort-attributes = Atribut
menu-view-sort-run-count = Jumlah Jalankan
menu-view-sort-run-date = Tanggal Jalankan
menu-view-sort-length = Durasi
menu-view-sort-similarity = Skor Kemiripan
menu-view-sort-asc = Menaik
menu-view-sort-desc = Menurun
menu-view-go-to = Ke
menu-view-refresh = Segarkan
menu-view-theme = Tema
menu-view-theme-hint = Beralih antara tema sistem, terang, atau gelap.
menu-view-lenses = Lensa
menu-view-lenses-hint = Alihkan visibilitas setiap lensa di daftar hasil.
menu-view-on-top = Di Atas
menu-view-on-top-hint = Berisi perintah untuk menjaga jendela ini di atas jendela lain.
menu-view-on-top-never = Tidak pernah
menu-view-on-top-always = Selalu
menu-view-on-top-while-searching = Saat Mencari

# Search menu.
menu-search-hint = Berisi tombol pencarian.
menu-search-match-case = Cocokkan Huruf Besar/Kecil
menu-search-match-whole-word = Cocokkan Seluruh Kata
menu-search-match-path = Cocokkan Path
menu-search-match-diacritics = Cocokkan Diakritik
menu-search-enable-regex = Aktifkan Regex
menu-search-advanced = Pencarian Lanjutan…
menu-search-add-to-filters = Tambahkan ke Filter…
menu-search-organize-filters = Atur Filter…
menu-search-filter-everything = Everything
menu-search-filter-archive = Terkompresi (Arsip)
menu-search-filter-folder = Folder
menu-search-filter-custom = Filter Kustom…

# Bookmarks menu.
menu-bookmarks-hint = Berisi perintah untuk bekerja dengan markah.
menu-bookmarks-add = Tambahkan ke Markah
menu-bookmarks-organize = Atur Markah…

# Tools menu.
menu-tools-hint = Berisi perintah alat.
menu-tools-connect = Hubungkan ke Sourcerer lain…
menu-tools-disconnect = Putuskan dari Sourcerer lain
menu-tools-file-list-editor = Editor Daftar Berkas…
menu-tools-index-maintenance = Pemeliharaan indeks
menu-tools-index-maintenance-hint = Alat pemeliharaan indeks.
menu-tools-verify-index = Verifikasi Indeks…
menu-tools-compact-index = Padatkan Indeks…
menu-tools-rebuild-index = Paksa Bangun Ulang Indeks…
menu-tools-custom-extractor = Pengelola Pengekstrak Kustom…
menu-tools-custom-extractor-hint = Kelola pengekstrak kustom dengan kotak pasir Wasm.
menu-tools-options = Opsi…

# Help menu.
menu-help-hint = Berisi perintah bantuan.
menu-help-help = Bantuan Freally Sourcerer
menu-help-search-syntax = Sintaks Pencarian
menu-help-regex-syntax = Sintaks Regex
menu-help-audio-ref = Referensi Pengubah Audio
menu-help-similarity-ref = Referensi Pengubah Kemiripan
menu-help-cli-options = Opsi Baris Perintah
menu-help-website = Situs Web Freally Sourcerer
menu-help-check-updates = Periksa Pembaruan…
menu-help-sponsor = Sponsori / Donasi
menu-help-about = Tentang Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Nama
column-path = Path
column-size = Ukuran
column-modified = Diubah
column-type = Tipe
column-ext = Ekst
column-sort-by = Urutkan berdasarkan { $name }
column-resize = Ubah ukuran kolom { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Perilaku
section-rendering = Perenderan
section-status-bar = Bilah Status
section-display-format = Format Tampilan
section-loading-priority = Prioritas Pemuatan
section-compatibility = Kompatibilitas
section-storage = Penyimpanan
section-index-fields = Bidang Indeks
section-maintenance = Pemeliharaan
section-logging = Pencatatan Log
section-tools = Alat
section-privacy = Privasi
section-auto-update = Pembaruan otomatis (+)
section-bind = Server
section-lens = Lensa
section-budgets = Anggaran
section-other = Lainnya
section-per-format-mode = Mode Per-format
section-loudness = Kenyaringan
section-tuning = Penyetelan (+)
section-minhash-lsh = Parameter MinHash + LSH (+)
section-top-level = Tingkat atas
section-file-globs = Glob berkas
section-file-list-settings = Pengaturan untuk daftar berkas terpilih
section-editor-format = Editor + Format (E + +)
section-api-server = PC yang terhubung
section-freally-extras = Tambahan Freally Sourcerer (+)
section-freally-additions = Tambahan Freally Sourcerer (+)
section-freally-extensions = Ekstensi Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Gunakan nilai terakhir
opt-use-last-value-default = Gunakan nilai terakhir (bawaan)
opt-low = Rendah
opt-normal-default = Normal (bawaan)
opt-high = Tinggi
opt-disabled = Dinonaktifkan
opt-off = Mati
opt-on-battery = Saat memakai baterai
opt-always = Selalu
opt-clamp-default = Jepit (bawaan)
opt-wrap = Bungkus
opt-none = Tidak ada
opt-strict-refuse = Ketat (tolak kueri saat ada kerusakan)
opt-lenient-warn = Longgar (peringatkan tapi tetap kueri)
opt-system-default = Bawaan sistem
opt-drag-select = Seret-pilih
opt-auto-binary = Otomatis (biner)
opt-auto-decimal = Otomatis (desimal)

# Unit suffixes shown next to number inputs.
unit-days = hari
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Segera
opt-lazy-default = Malas (bawaan)
opt-on = Nyala
opt-on-default = Nyala (bawaan)
opt-all = Semua
opt-weekly = Mingguan
opt-monthly = Bulanan
opt-name-asc = Nama menaik
opt-name-desc = Nama menurun
opt-size-asc = Ukuran menaik
opt-size-desc = Ukuran menurun
opt-modified-asc = Tanggal diubah menaik
opt-modified-desc = Tanggal diubah menurun
opt-compact = Padat
opt-comfortable = Nyaman
opt-details = Detail
opt-thumbnails = Gambar Mini
opt-local-db-default = Basis data lokal (bawaan)
opt-file-list = Daftar berkas
opt-https-endpoint = Endpoint API HTTPS
opt-right-default = Kanan (bawaan)
opt-bottom = Bawah
opt-or-and-default = OR > AND (bawaan)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (bawaan)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = Puncak sejati (oversampling 4×, bawaan)
opt-sample-peak = Puncak sampel
opt-auto-per-doc = Otomatis (per-dokumen)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info (bawaan)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } salinan · { $bytes }
dupe-group-same-contents = Isi sama · { $size }
status-comparing-contents = Membandingkan isi: { $done } dari { $total } file
status-file-list = Daftar berkas: { $name }
status-file-list-truncated = Menampilkan 5.000 entri pertama
refine-label = Dalam hasil
refine-input-label = Persempit hasil saat ini
refine-placeholder = Ketik untuk mempersempit, Enter untuk menambah
refine-count = { $shown } dari { $total }
refine-remove-chip = Hapus penyaring { $term }
refine-clear = Bersihkan
refine-close = Tutup bilah penyempitan
menu-search-within-results = Cari dalam hasil
ctx-menu-label = Tindakan hasil
ctx-open = Buka
ctx-reveal = Tampilkan di pengelola berkas
ctx-view-hits = Lihat kecocokan dalam konteks
ctx-open-with = Buka dengan
ctx-open-with-none = Tidak ada aplikasi terdaftar
ctx-loading = Memuat…
ctx-copy-contents = Salin isi
ctx-copy-as-file = Salin sebagai berkas
ctx-copy-path-list = Salin daftar jalur
ctx-quote-lines = Satu per baris
ctx-quote-quoted = Dalam tanda kutip
ctx-quote-space = Dipisahkan spasi
ctx-quote-escaped = Di-escape untuk shell
ctx-terminal-here = Buka terminal di sini
ctx-delete = Hapus…
verb-failed = { $verb } gagal: { $error }
hitviewer-title = Kecocokan di { $name }
hitviewer-no-matches = Tidak ada kecocokan
hitviewer-match-position = Kecocokan { $current } dari { $total }
hitviewer-prev = Sebelumnya
hitviewer-next = Berikutnya
hitviewer-loading = Mengekstrak…
hitviewer-extractor = Diekstrak oleh { $id }
hitviewer-truncated = Dokumen dipotong untuk tampilan
hitviewer-keys = F3 berikutnya · Shift+F3 sebelumnya · Esc tutup
close = Tutup
toast-dismiss = Tutup
toast-file-list-opened = { $name } dibuka — { $count } entri
toast-file-list-open-failed = Tidak dapat membuka daftar berkas: { $error }
toast-export-done = { $written } hasil diekspor sebagai { $format }
toast-export-lossy = { $written } dari { $total } hasil diekspor sebagai { $format }
toast-export-failed = Ekspor gagal: { $error }
toast-search-failed = Pencarian gagal: { $error }
toast-new-window-failed = Tidak dapat membuka jendela pencarian baru: { $error }
toast-settings-save-failed = Tidak dapat menyimpan pengaturan: { $error }
toast-settings-reset-failed = Tidak dapat memulihkan setelan bawaan: { $error }
toast-index-root-failed = Tidak dapat menambahkan { $path } ke indeks: { $error }
report-button = Laporkan
report-unavailable = Halaman laporan tidak dapat dibuka.
report-crashed = Terakhir kali, Freally Sourcerer berhenti secara tak terduga.
report-dismiss = Abaikan
settings-privacy-reports = Laporan bug hanya ditawarkan saat Freally Sourcerer mengalami galat atau mogok. “Laporkan” membuka halaman laporan di freallyproducts.com pada peramban Anda dan menampilkan persis apa yang dibawa laporan: di bagian aplikasi mana galat terjadi, versi aplikasi, dan OS Anda, dengan setiap jalur berkas dipangkas menjadi nama berkasnya saja. Tidak ada yang dikirim kecuali Anda sendiri yang mengirimnya dari halaman tersebut.
logs-crash-drills = Latihan laporan kerusakan
logs-simulate-crash = Simulasikan laporan kerusakan
logs-force-crash = Paksa kerusakan uji dan keluar
updates-check-now = Periksa pembaruan sekarang
updates-checking = Memeriksa…
updates-last-checked = Terakhir diperiksa
updates-never-checked = Belum pernah
updates-current = Anda menjalankan rilis terbaru ({ $current }).
updates-available = Versi { $version } tersedia. Anda menjalankan { $current }.
updates-confirm-title = Pasang pembaruan
updates-confirm-body = Freally Sourcerer { $version } tersedia.\n\nAnda menjalankan { $current }. Tutup Freally Sourcerer dan pasang versi baru sekarang?
updates-confirm-yes = Ya, pasang
updates-confirm-no = Nanti saja
updates-installing = Mengunduh dan memasang { $version }… Freally Sourcerer akan ditutup.
updates-failed = Pembaruan gagal: { $error }
updates-notes-heading = Yang baru
toast-copied-paths = { $count } jalur disalin
toast-copied-contents = Isi { $name } disalin
toast-copied-files = { $count } berkas disalin
settings-node-custom-commands = Perintah khusus
settings-custom-commands-hint = Perintah yang Anda tambahkan di sini muncul di menu klik kanan hasil. Gunakan { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" }, dan { "{" }ext{ "}" } pada argumen.
settings-custom-commands-empty = Belum ada perintah khusus.
settings-custom-commands-unnamed = Perintah tanpa nama
settings-custom-commands-name = Nama
settings-custom-commands-program = Program
settings-custom-commands-args = Argumen
settings-custom-commands-extensions = Hanya untuk ekstensi
settings-custom-commands-add = Tambah perintah
did-you-mean-label = Apakah maksud Anda
menu-search-match-phonetic = Cocokkan fonetik CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Kesehatan Indeks…
health-title = Kesehatan indeks
health-loading = Membaca kesehatan indeks…
health-all-good = Semua lokasi yang dipantau sudah mutakhir.
health-no-watched-roots = Belum ada folder yang diindeks.
health-col-volume = Lokasi
health-col-status = Status
health-col-lag = Jeda
health-col-last-event = Perubahan terakhir
health-col-applied = Diterapkan
health-col-dropped = Terbuang
health-col-queue = Antrean
health-status-live = Langsung
health-status-scan-only = Hanya pindai
health-lag-value = { $last } ms (puncak { $max } ms)
health-no-events-yet = Belum ada perubahan
health-never = Tidak pernah
health-ago = { $secs } dtk lalu
health-legend = Jeda adalah waktu dari sebuah perubahan di disk sampai muncul di hasil. “Diterapkan” menghitung peristiwa yang diindeks, peristiwa yang digabung dalam tanda kurung.
health-extraction-untracked = Tumpukan ekstraksi konten belum dilacak.
health-extraction-backlog = Tumpukan ekstraksi konten: { $count }
health-fix-rebuild = Bangun ulang indeks
health-advice-journal-stream-reset = Sistem operasi membuang aliran perubahan pada { $root }. Perubahan yang terjadi sementara itu tidak ada di indeks — membangun ulang akan memulihkannya.
health-advice-events-dropped = { $count } perubahan pada { $root } datang lebih cepat daripada yang dapat diindeks dan terbuang. Membangun ulang akan memulihkannya.
health-advice-not-monitoring = Perubahan pada { $root } tidak dilacak, sehingga hasil hanya diperbarui saat folder dipindai ulang.
health-advice-high-lag = Perubahan pada { $root } butuh hingga { $count } ms untuk muncul di hasil.
health-advice-queue-saturated = Antrean perubahan untuk { $root } hampir penuh ({ $count } menunggu); perubahan mungkin mulai terbuang.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = luring — { $name }
results-similarity-score = kemiripan { $score }
results-offline-badge-title = Drive tempat berkas ini berada tidak terhubung. Entri ini berasal dari katalog Freally Sourcerer untuk perangkat tersebut.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Urungkan
menu-edit-redo = Ulangi
menu-edit-bulk-rename = Ganti nama…
rename-title = Ganti nama { $count } terpilih
rename-find = Cari
rename-replace = Ganti dengan
rename-use-regex = Ekspresi reguler
rename-ignore-case = Abaikan huruf besar/kecil
rename-part = Terapkan ke
rename-part-stem = Nama tanpa ekstensi
rename-part-full = Seluruh nama berkas
rename-case = Huruf
rename-case-none = Tidak berubah
rename-case-lower = huruf kecil
rename-case-upper = HURUF BESAR
rename-case-title = Huruf Awal Besar
rename-counter-start = Penghitung dari
rename-hint = Gunakan { "{" }n{ "}" } untuk penghitung dan { "{" }n:03{ "}" } untuk melengkapinya. Dengan ekspresi reguler, $1 menyisipkan sebuah grup.
rename-col-before = Sebelum
rename-col-after = Sesudah
rename-col-status = Status
rename-status-ok = Akan diganti
rename-status-unchanged = Tidak berubah
rename-status-invalid = Nama tidak valid
rename-status-collision = Dua berkas akan bernama sama
rename-status-exists = Sudah ada berkas dengan nama ini
rename-invalid-empty = Nama akan kosong
rename-invalid-path-separator = Nama tidak boleh memuat pemisah folder
rename-invalid-dot-name = Nama tidak boleh . atau ..
rename-invalid-forbidden-character = Nama memuat karakter yang tidak diizinkan
rename-invalid-reserved-name = Nama dicadangkan oleh sistem operasi
rename-invalid-bad-pattern = Pola pencarian tidak valid
rename-summary = { $count } berkas akan diganti namanya.
rename-blocked = Perbaiki baris yang ditandai sebelum mengganti nama. Sampai itu, tidak ada yang diubah.
rename-apply = Ganti nama
rename-toast-done = { $count } berkas diganti namanya
rename-nothing-selected = Pilih beberapa hasil dahulu.
ops-toast-undone = Diurungkan — { $count } berkas dikembalikan
ops-toast-redone = Diulangi — { $count } berkas diganti nama lagi
about-portable-on = Mode portabel aktif
about-portable-hint = Indeks, pengaturan, dan markah Anda tetap di folder ini. Tidak ada yang ditulis ke komputer ini.
settings-results-natural-sort = Pengurutan alami (file2 sebelum file10)
menu-search-ignore-punctuation = Abaikan tanda baca
menu-search-ignore-whitespace = Abaikan spasi
regex-builder-title = Pembuat ekspresi reguler
regex-builder-placeholder = Ketik pola, mis. ^laporan-\d+
regex-builder-match-count = { $matched } dari { $total } nama yang tampil cocok
regex-builder-no-results = Cari dulu — pembuat menguji pola Anda pada nama yang tampil di layar.
regex-builder-cheatsheet = Contekan
regex-builder-flavor-note = Sintaks Rust. Tanpa referensi balik dan tanpa lookaround — mesin pencari tidak mendukungnya.
regex-builder-use = Gunakan pola ini
regex-cheat-any = Satu karakter apa pun
regex-cheat-classes = Angka, karakter kata, spasi
regex-cheat-set = Salah satu dari himpunan, atau bukan salah satunya
regex-cheat-repeat = Nol atau lebih, satu atau lebih, opsional
regex-cheat-count = Tepat, sekurangnya, atau rentang
regex-cheat-anchor = Awal dan akhir nama
regex-cheat-alt = Salah satu dari dua
regex-cheat-inline-flag = Abaikan huruf besar/kecil mulai di sini
regex-cheat-noncapturing = Kelompokkan tanpa menangkap
regex-cheat-escape = Escape karakter khusus
quicklook-title = Pratinjau Besar
quicklook-position = { $at } dari { $total }
quicklook-hint = Tombol panah menelusuri hasil · Spasi atau Esc menutup
quicklook-open-native = Buka di Lihat Cepat macOS
menu-view-sidebar = Bilah sisi
sidebar-title = Bilah sisi
sidebar-bookmarks = Markah
sidebar-filters = Filter
sidebar-volumes = Volume
sidebar-recent = Pencarian terbaru
sidebar-no-bookmarks = Belum ada markah
sidebar-no-volumes = Belum ada volume terindeks
sidebar-no-recent = Belum ada
sidebar-clear-recent = Hapus
menu-tools-permission-health = Status izin…
permissions-title = Status izin
permissions-all-clear = Semua yang Anda minta diindeks dapat dibaca.
permissions-summary = { $denied } folder tidak dapat dibaca karena akses ditolak, dan { $other } gagal karena alasan lain. Berkas di dalamnya tidak ada di indeks dan tidak akan muncul di hasil.
permissions-truncated = { $dropped } lainnya dihitung tetapi tidak didaftar.
permissions-how-to-fix = Cara memperbaikinya
permissions-by-volume = Di mana
permissions-group-counts = { $denied } ditolak · { $other } lainnya
permissions-macos-granted = Freally Sourcerer sudah memiliki Akses Disk Penuh. Folder di bawah dilindungi oleh hal lain — periksa kepemilikan dan izinnya.
permissions-macos-steps = macOS melindungi folder ini sampai Anda memberikan Akses Disk Penuh. Buka Privasi & Keamanan → Akses Disk Penuh, aktifkan Freally Sourcerer, tutup lalu buka kembali Freally Sourcerer dan pindai ulang.
permissions-macos-open-settings = Buka pengaturan Akses Disk Penuh
permissions-macos-undetermined = Freally Sourcerer tidak dapat memastikan apakah Akses Disk Penuh sudah diberikan, jadi mungkin ini bukan masalahnya.
permissions-linux-steps = Pengguna Anda tidak dapat membaca jalur ini. Periksa pemilik dan mode folder, atau kaitkan sistem berkas dengan izin yang dapat dilalui akun Anda. Mengindeks jalur sistem mungkin memerlukan daemon berjalan dengan hak istimewa lebih tinggi.
permissions-windows-steps = Aturan akses Windows menolak akun Anda. Buka Properti → Keamanan folder untuk melihat aturan yang berlaku, atau jalankan layanan indeks sebagai pengguna yang dapat membacanya.
permissions-generic-steps = Sistem operasi menolak membaca jalur ini. Periksa izinnya.
status-paths-skipped = { $count } folder dilewati
media-open-externally = Buka di pemutar sistem
media-play-pause = Putar atau jeda
media-seek = Cari
media-loop = Ulang
media-volume = Volume

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — lensa properti. Nama properti diturunkan dari kunci registri dan tidak diterjemahkan.
lens-property = Properti
settings-lp-blurb = Membaca header berkas — dimensi gambar, EXIF, penulis dokumen, arsitektur biner — saat kueri pertama kali menanyakannya, lalu menyimpan jawabannya sampai berkas berubah.
settings-lp-enable = Aktifkan lensa properti
settings-lp-budget = Batas waktu ekstraksi per berkas
section-lp-groups = Grup properti
section-lp-columns = Kolom
settings-lp-auto-layouts = Ganti kolom otomatis saat satu jenis dipilih
section-lp-sqlite = Basis data SQLite
settings-lp-sqlite-blurb = Nama tabel dan kolom selalu diindeks. Isi baris tidak, kecuali Anda mengaktifkan ini — basis data di folder unduhan adalah data aplikasi milik seseorang.
settings-lp-sqlite-rows = Indeks baris pertama kolom teks
column-add = Tambah kolom
column-remove = Hapus kolom { $name }
stats-title = Statistik hasil
stats-open-hint = Tampilkan statistik hasil ini
stats-loading = Merangkum…
stats-failed = Tidak dapat merangkum hasil ini: { $error }
stats-truncated = 200.000 kecocokan pertama dihitung; setiap angka di bawah adalah batas bawah.
stats-files = Berkas
stats-folders = Folder
stats-total-bytes = Ukuran total
stats-dupe-groups = Grup duplikat
stats-dupe-freed = Dikosongkan dengan menyimpan satu dari tiap grup
stats-extremes = Ekstrem
stats-largest = Terbesar
stats-oldest = Terlama
stats-newest = Terbaru
stats-by-kind = Menurut jenis
stats-by-extension = Menurut ekstensi
yes = Ya
no = Tidak

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Lebar
property-height = Tinggi
property-dimensions = Dimensi
property-aspect-ratio = Rasio aspek
property-orientation = Orientasi
property-megapixels = Megapiksel
property-bit-depth = Kedalaman bit
property-color-space = Ruang warna
property-has-alpha = Dengan transparansi
property-animated = Animasi
property-frame-count = Jumlah bingkai
property-progressive = Progresif
property-icc-profile = Profil ICC
property-date-taken = Tanggal diambil
property-camera-make = Merek kamera
property-camera-model = Model kamera
property-iso = ISO
property-aperture = Bukaan
property-focal-length = Panjang fokus
property-flash = Lampu kilat
property-has-gps = Dengan GPS
property-video-codec = Codec video
property-container = Kontainer
property-duration = Durasi
property-resolution = Resolusi
property-framerate = Laju bingkai
property-video-bitrate = Bitrate video
property-audio-tracks = Trek audio
property-subtitle-tracks = Trek subtitle
property-author = Penulis
property-title = Judul
property-subject = Subjek
property-keywords = Kata kunci
property-page-count = Jumlah halaman
property-word-count = Jumlah kata
property-created-with = Dibuat dengan
property-binary-type = Jenis biner
property-product-name = Nama produk
property-company = Perusahaan
property-file-version = Versi berkas
property-product-version = Versi produk
property-signature = Tanda tangan
property-publisher = Penerbit
property-package-name = Nama paket
property-package-version = Versi paket
property-package-arch = Arsitektur paket
property-package-vendor = Vendor paket
property-package-format = Format paket
property-bundle-id = ID bundel
property-link-target = Target pintasan
property-link-args = Argumen pintasan
property-link-type = Jenis pintasan
property-broken-link = Pintasan rusak
property-entry-count = Jumlah entri
property-compression-ratio = Rasio kompresi
property-encrypted-archive = Arsip terenkripsi
property-multi-volume = Multivolume
property-uncompressed-size = Ukuran tak terkompresi
property-font-family = Keluarga fon
property-font-style = Gaya fon
property-font-weight = Ketebalan fon
property-glyph-count = Jumlah glif
property-font-scripts = Aksara
property-font-embedding = Penyematan
property-from = Dari
property-mail-to = Kepada
property-mail-date = Tanggal kirim
property-attachment-count = Jumlah lampiran
property-message-count = Jumlah pesan
property-table-count = Jumlah tabel
property-table-names = Nama tabel
property-column-names = Nama kolom
property-row-count = Jumlah baris
property-artist = Artis
property-album-artist = Artis album
property-album = Album
property-genre = Genre
property-year = Tahun
property-track = Trek
property-composer = Komposer
property-loop = Loop
property-root-note = Nada dasar
property-tempo = Tempo
property-beats = Ketukan

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Perjanjian Lisensi Pengguna Akhir
eula-version = Versi { $version }
eula-intro = Harap tinjau perjanjian di bawah ini. Anda harus menyetujuinya sebelum menggunakan Freally Sourcerer.
eula-scroll-hint = Gulir sampai akhir untuk mengaktifkan "Saya Setuju".
eula-thanks = Terima kasih telah membaca.
eula-agree = Saya Setuju
eula-decline = Tolak & Keluar
eula-error = Tidak dapat menyimpan persetujuan: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimalkan
titlebar-maximize = Maksimalkan
titlebar-restore = Pulihkan
titlebar-close = Tutup

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Pratinjau { $name }
peek-play = Putar

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tag…
ctx-note = Catatan…
ctx-add-to-collection = Tambahkan ke koleksi
ctx-new-collection = Koleksi baru…
ctx-remove-from-collection = Keluarkan dari koleksi
tags-title-one = Tag untuk { $name }
tags-title-many = Tag untuk { $count } berkas
tags-none = Belum ada tag.
tags-remove = Hapus { $tag }
tags-keep = Pertahankan { $tag }
tags-add-label = Tambahkan tag
tags-add-placeholder = kerja, penting
tags-hint = Pisahkan tag dengan koma. Tag disimpan di samping indeks, tidak pernah di dalam berkas.
note-title = Catatan untuk { $name }
note-label = Catatan
note-hint = Catatan kosong menghapus catatan.
collection-new-title = Koleksi baru
collection-rename-title = Ganti nama { $name }
collection-name-label = Nama
collection-name-quote = Nama tidak boleh berisi tanda kutip ganda.
collection-delete-confirm = Hapus koleksi { $name }? Berkasnya tetap di tempatnya.
sidebar-collections = Koleksi
sidebar-no-collections = Belum ada: klik kanan sebuah hasil, lalu Tambahkan ke koleksi.
sidebar-collection-rename = Ganti nama { $name }
sidebar-collection-delete = Hapus { $name }
annotation-failed = Tidak tersimpan: { $error }
toast-tags-saved-one = Tag disimpan
toast-tags-saved-many = Tag disimpan pada { $count } berkas
toast-note-saved = Catatan disimpan
toast-note-removed = Catatan dihapus
toast-added-to-collection = { $count } ditambahkan ke { $name }
toast-removed-from-collection = { $count } dikeluarkan dari { $name }
toast-collection-renamed = Nama baru: { $name }
toast-collection-deleted = { $name } dihapus

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Atur Makro…
macros-title = Makro
macros-hint = Makro mewakili sebuah pencarian: beri nama di sini, lalu ketik namanya diikuti titik dua dalam pencarian, seperti work:. Tulis $1$ dalam pencariannya agar menerima satu nilai, seperti by:lovelace.
macros-empty = Belum ada makro.
macros-name = Nama
macros-add = Tambah
macros-save = Simpan
macros-edit = Ubah
macros-refused = Tidak disimpan: { $reason }
macros-query = Cari

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Simpan Cuplikan…
menu-search-snapshots = Cuplikan…
snapshots-title = Cuplikan
snapshots-save-label = Simpan pencarian di layar sebagai
snapshots-save = Simpan Cuplikan
snapshots-empty = Belum ada cuplikan.
snapshots-meta = Berkas: { $count } · diambil { $date }
snapshots-compare = Bandingkan dengan Sekarang
snapshots-since = Sejak “{ $name }”
snapshots-added = Ditambahkan: { $count }
snapshots-gone = Hilang: { $count }
snapshots-changed = Berubah: { $count }
snapshots-unchanged = Tidak ada yang berubah sejak itu.
snapshots-refused = Tidak dilakukan: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Pantau Pencarian Ini…
monitors-title = Pantauan
monitors-add-label = Pantau pencarian di layar sebagai
monitors-add = Pantau
monitors-empty = Belum ada pantauan.
monitors-new-count = Baru: { $count }
monitors-paused = Dijeda selama mode privasi aktif
monitors-open = Buka
monitors-opened = Baru sejak terakhir dilihat: { $count }
monitors-none-new = Tidak ada yang baru sejak terakhir dilihat.
monitors-refused = Tidak dilakukan: { $reason }
monitors-toast = { $name }: { $count } baru
sidebar-monitors = Pantauan
sidebar-no-monitors = Tidak ada pantauan

## Build 9 (TASK-053): file hashes
checksum-ask = Menemukan checksum ini membaca { $files } berkas ({ $size }). Baca sekarang?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Cari
tui-hint = ↑↓ pindah · Tab lensa berikutnya · Enter cetak jalur · Esc keluar
tui-type-to-search = Ketik untuk mencari
tui-searching = Mencari…
tui-no-matches = Tidak ada yang cocok
tui-error = Pengindeks tidak menjawab: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Katalog
catalogues-hint = Setiap drive yang pernah diindeks Sourcerer, tercolok atau tidak. Berkas drive yang dicabut tetap bisa ditemukan; ganti nama katalog untuk membedakan drive, atau lupakan drive yang tidak akan Anda colokkan lagi.
catalogues-empty = Belum ada drive yang diindeks.
catalogues-online = Tercolok
catalogues-offline = Tidak tercolok
catalogues-name = Nama
catalogues-rename = Ganti nama
catalogues-mount = Dipasang di
catalogues-last-seen = Terakhir terlihat
catalogues-holds = Berisi
catalogues-totals = Berkas: { $files } · { $size }
catalogues-forget = Lupakan…
catalogues-forget-plugged-in = Drive yang tercolok tidak bisa dilupakan.
catalogues-forget-confirm = Lupakan “{ $name }”? Berkasnya keluar dari indeks Sourcerer (berkas: { $files }, { $size }); berkas di drive tidak disentuh. Jika dicolokkan lagi, drive diindeks ulang.
catalogues-forgotten = “{ $name }” dilupakan (berkas: { $files }).
catalogues-failed = Katalog tidak dapat diubah: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Aksesibilitas
a11y-hint = Warna yang membawa makna diwarnai ulang untuk mode yang Anda pilih; setiap makna juga punya kata atau tanda.
a11y-color-vision = Penglihatan warna
a11y-color-vision-none = Standar
a11y-color-vision-red-green = Merah-hijau
a11y-color-vision-blue-yellow = Biru-kuning
a11y-color-vision-mono = Monokrom
a11y-contrast = Kontras
a11y-contrast-system = Ikuti sistem
a11y-contrast-normal = Normal
a11y-contrast-high = Tinggi
a11y-motion = Gerakan
a11y-motion-system = Ikuti sistem
a11y-motion-on = Dikurangi
a11y-motion-off = Penuh
a11y-text-size = Ukuran teks

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Biarkan PC Anda yang lain di jaringan rumah yang sama mencari di indeks PC ini. Mereka melihat nama file dan folder, lokasinya, ukuran, dan tanggalnya, tidak pernah isi sebuah file. Hanya PC di alamat jaringan pribadi yang memegang token yang bisa masuk. Tidak ada yang mendengarkan sampai Anda menyalakannya, dan tidak ada yang diumumkan di jaringan.
lan-enable = Izinkan PC lain mencari di PC ini
lan-listening = Mendengarkan di { $address }.
lan-not-listening = Tidak mendengarkan: { $error }
lan-off = Mati: tidak ada yang mendengarkan.
lan-started = PC lain sekarang bisa mencari di PC ini.
lan-fingerprint = Sertifikat PC ini (PC lain menampilkan yang sama saat pertama terhubung):
lan-token-section = Token
lan-token-once = Token, ditampilkan sekali ini saja. Salin ke PC lain:
lan-token-copy = Salin token
lan-token-copied = Token disalin.
lan-token-kept = Token sudah diatur. Token hanya ditampilkan saat dibuat: buat yang baru jika Anda memerlukannya lagi (yang lama lalu tidak berlaku).
lan-token-none = Token dibuat saat Anda pertama kali menyalakannya.
lan-token-made = Token baru dibuat; yang lama tidak berlaku lagi.
lan-failed = Gagal: { $error }
lan-remotes-intro = PC yang pernah terhubung dengan PC ini, dan sertifikat yang ditunjukkan masing-masing pertama kali. Lupakan satu untuk terhubung lagi dari awal setelah PC itu membuat sertifikat baru.
lan-remotes-none = Belum ada. Alat › Hubungkan ke Sourcerer lain… menghubungkan ke satu PC.
lan-remotes-forget = Lupakan
lan-remotes-forget-named = Lupakan { $name }
lan-remotes-searched = sedang dicari
connect-title = Hubungkan ke Sourcerer lain
connect-address = Alamat:
connect-token = Token:
connect-hint = Alamat PC lain di jaringan rumah Anda, misalnya 192.168.1.20 (tambahkan :port jika bukan 7437), dan token yang ditampilkan di Opsi › Cari dari PC lain miliknya. Kosongkan token untuk PC yang pernah Anda hubungkan.
connect-go = Hubungkan
connect-trust-question = Sertifikat ini yang menjawab. Bandingkan dengan yang ada di Opsi › Cari dari PC lain di PC itu, dan hubungkan hanya jika sama:
connect-trust = Sama: hubungkan
connect-connected = Sekarang mencari di { $name }.
connect-error-address = Itu bukan alamat.
connect-error-unreachable = Tidak dapat dijangkau: { $error }
connect-error-changed = Sertifikatnya berubah sejak terakhir terhubung. Jika PC itu membuat yang baru, lupakan di Opsi › PC lain, lalu hubungkan lagi.
connect-error-token = Token ditolak.
connect-error-tries = Terlalu banyak token salah: coba lagi dalam satu menit.
connect-error-not-connected = Tidak terhubung ke PC lain.
connect-error-refused = Ditolak: { $error }
results-remote-badge = di { $name }
results-remote-badge-title = Ditemukan di PC lain: dibuka di PC itu, bukan di sini
remote-open-there = { $name } ada di { $pc }: buka di PC itu.
