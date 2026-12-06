# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Tek arama. Her kaynak. Her işletim sistemi.
window-title = Freally Sourcerer
search-placeholder = Ara…
about-version = Sürüm { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Hazır
status-indexed = Dizine alındı ({ $count } dosya)
status-indexing = Dizine alınıyor… { $done }/{ $total }
status-paused = Duraklatıldı
status-error = Hata
status-result-count-one = { $count } sonuç
status-result-count-many = { $count } sonuç
status-selection = · { $count } seçildi
status-selection-size = Seçilen: { $size }
status-query-timing = Sorgu: { $ms } ms
status-endpoint-local = Yerel VT
status-endpoint-remote = { $name } aranıyor

menu-file = Dosya
menu-edit = Düzen
menu-view = Görünüm
menu-search = Arama
menu-bookmarks = Yer İmleri
menu-tools = Araçlar
menu-help = Yardım

theme-system = Sistem
theme-light = Açık
theme-dark = Koyu

lens-filename = Dosya adı
lens-content = İçerik
lens-audio = Ses
lens-similarity = Benzerlik
lens-similarity-section = Belki şunu arıyorsunuz

parse-error-empty = Başlamak için bir sorgu yazın.
parse-error-unknown = Buradaki söz dizimi tanınmadı.

action-open = Aç
action-reveal = Klasörde göster
action-copy-path = Yolu kopyala
action-copy-name = Adı kopyala
action-delete = Sil

quick-filter-audio = Ses
quick-filter-video = Video
quick-filter-image = Görüntü
quick-filter-document = Belge
quick-filter-executable = Yürütülebilir
quick-filter-archive = Arşiv

wizard-title = Freally Sourcerer'a Hoş Geldiniz
wizard-step-roots = Dizine alınacakları seçin
wizard-step-hotkey = Bir genel kısayol seçin
wizard-step-locale = Dilinizi seçin
wizard-step-theme = Bir tema seçin
wizard-finish = Bitir

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Seçenekler
settings-search-placeholder = Seçeneklerde ara…
settings-restore-defaults = Varsayılanları Geri Yükle
settings-ok = Tamam
settings-cancel = İptal
settings-apply = Uygula

# Tree nav groups (PRD §8.1.1).
settings-group-general = Genel
settings-group-indexes = Dizinler
settings-group-lenses = Mercekler
settings-group-network = Ağ

# Tree nav leaves.
settings-node-ui = Arayüz
settings-node-home = Giriş
settings-node-search = Arama
settings-node-results = Sonuçlar
settings-node-view = Görünüm
settings-node-context-menu = Bağlam Menüsü
settings-node-fonts-colors = Yazı Tipleri ve Renkler
settings-node-keyboard = Klavye
settings-node-history = Geçmiş
settings-node-indexes-top = (üst düzey)
settings-node-volumes = Birimler
settings-node-folders = Klasörler
settings-node-file-lists = Dosya Listeleri
settings-node-exclude = Hariç Tut
settings-node-https-server = Başka bir PC'den ara
settings-node-etp-api = Diğer PC'ler
settings-node-privacy = Gizlilik ve Güncellemeler
settings-node-logs = Günlükler ve Hata Ayıklama
settings-node-backup = Yedekleme, Dışa Aktarma, Sıfırlama
settings-node-locale = Yerel Ayar
settings-node-about = Hakkında

# §8.2 General → UI.
settings-ui-theme = Tema
settings-ui-run-bg = Arka planda çalıştır
settings-ui-run-bg-hint = Pencereyi kapatmak Sourcerer'ı bildirim alanında çalışır bırakır (geri dönmek için simgesi gerekir); Dosya › Çıkış onu kapatır.
settings-ui-show-tray = Tepsi / menü çubuğu simgesini göster
settings-ui-single-click-tray = Tepsiye / menü çubuğuna tek tıklama
settings-ui-new-window-from-tray = Tepsi simgesinden yeni pencere aç
tray-show = Freally Sourcerer'ı göster
settings-ui-new-window-on-launch = Freally Sourcerer başlatılırken yeni pencere aç
settings-ui-search-as-you-type = Yazarken ara
settings-ui-select-on-mouse-click = Fare tıklamasında aramayı seç
settings-ui-focus-on-activate = Etkinleştirildiğinde aramaya odaklan
settings-ui-full-row-select = Tüm satırı seç
settings-ui-single-click-open = Tek tıklamayla aç
settings-ui-underline-titles = Simge başlıklarının altını çiz
settings-ui-row-density = Sonuç yoğunluğu
settings-ui-row-density-compact = Sıkışık (32 px)
settings-ui-row-density-comfortable = Rahat (44 px)
settings-ui-show-timing-badges = Mercek başına zamanlama rozetlerini göster
settings-ui-anim-crossfade = Animasyonlu tema geçişi

# §8.3 General → Home.
settings-home-match-case = Büyük/küçük harf eşleştir
settings-home-match-whole-word = Tam sözcük eşleştir
settings-home-match-path = Yol eşleştir
settings-home-match-diacritics = Aksan işaretlerini eşleştir
settings-home-match-regex = Düzenli ifade eşleştir
settings-home-search = Arama (özel varsayılan sorgu)
settings-home-filter = Filtre
settings-home-sort = Sırala
settings-home-view = Görünüm
settings-home-index = Dizin
settings-home-default-lens-visibility = Varsayılan mercek görünürlüğü
settings-home-default-lens-result-limits = Varsayılan mercek sonuç sınırları

# §8.4 General → Search.
settings-search-fast-ascii = Hızlı ASCII araması
settings-search-mp-sep = Arama terimi yol ayırıcı içerdiğinde yol eşleştir
settings-search-mw-fn = Joker karakter kullanırken tam dosya adını eşleştir
settings-search-lit-ops = Değişmez işleçlere izin ver
settings-search-paren = Yuvarlak parantezle gruplamaya izin ver
settings-search-env = Ortam değişkenlerini genişlet
settings-search-fwd-slash = Eğik çizgileri ters eğik çizgiyle değiştir
settings-search-precedence = İşleç önceliği
settings-search-strict-everything = Katı Everything söz dizimi modu
settings-search-auto-regex = Düzenli ifadeyi otomatik algıla
settings-search-mod-comp = Değiştirici tamamlamaları
settings-search-parse-tree = Üzerine gelince ayrıştırma ağacını göster

# §8.5 General → Results.
settings-results-hide-empty = Arama boşken sonuçları gizle
settings-results-clear-on-search = Aramada seçimi temizle
settings-results-close-on-execute = Çalıştırınca pencereyi kapat
settings-results-dbl-path = Yol sütununda çift tıklamayla yolu aç
settings-results-auto-scroll = Görünümü otomatik kaydır
settings-results-dquote-copy = Çift tırnaklı kopyayı yol olarak al
settings-results-no-ext-rename = Yeniden adlandırırken uzantıyı seçme
settings-results-sort-date-desc = Önce tarihe göre azalan sırala
settings-results-sort-size-desc = Önce boyuta göre azalan sırala
settings-results-list-focus = Sonuç listesi odağı
settings-results-icon-prio = Simge yükleme önceliği
settings-results-thumb-prio = Küçük resim yükleme önceliği
settings-results-ext-prio = Genişletilmiş bilgi yükleme önceliği
settings-results-group-by-lens = Sonuçları merceğe göre grupla
settings-results-snippet-inline = Satır içinde parça önizlemesi göster

# §8.6 General → View.
settings-view-double-buffer = Çift arabellek
settings-view-alt-rows = Satırları dönüşümlü renklendir
settings-view-row-mouseover = Fare üzerine gelince satırı göster
settings-view-highlight-terms = Vurgulanan arama terimlerini göster
settings-view-status-show-selected = Seçili öğeyi durum çubuğunda göster
settings-view-rc-with-sel = Sonuç sayısını seçim sayısıyla birlikte göster
settings-view-status-show-size = Boyutu durum çubuğunda göster
settings-view-tooltips = İpuçlarını göster
settings-view-update-on-scroll = Kaydırdıktan hemen sonra ekranı güncelle
settings-view-size-format = Boyut biçimi
settings-view-selection-rect = Seçim dikdörtgeni
settings-view-audio-badges = Ses satırlarında LUFS / codec / uzunluk rozetlerini göster
settings-view-similarity-score = Benzerlik satırlarında benzerlik puanını göster
settings-view-preview-pane = Önizleme bölmesi
settings-view-hover-preview = Üzerine gelince önizleme göster
settings-view-hover-delay = Üzerine gelince önizleme şu sürede açılır
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } sn
settings-view-hover-sound = Üzerine gelince önizleme sesi çalar

# §8.7 General → Context Menu.
settings-context-menu-visibility = Görünürlük
settings-context-menu-show = Göster
settings-context-menu-shift = Yalnızca Shift basılıyken göster
settings-context-menu-hide = Gizle
settings-context-menu-command = Komut makrosu
settings-context-menu-open-folders = Aç (Klasörler)
settings-context-menu-open-files = Aç (Dosyalar)
settings-context-menu-open-path = Yolu Aç
settings-context-menu-explore = Keşfet
settings-context-menu-explore-path = Yolu Keşfet
settings-context-menu-copy-name = Adı Panoya Kopyala
settings-context-menu-copy-path = Yolu Panoya Kopyala
settings-context-menu-copy-full-name = Tam Adı Panoya Kopyala
settings-context-menu-reveal = Freally Sourcerer'da Göster
settings-context-menu-send-to = Freally Sourcerer'a Gönder (yol)

# §8.8 General → Fonts & Colors.
settings-fc-font = Yazı Tipi
settings-fc-size = Boyut
settings-fc-state-normal = Normal
settings-fc-state-highlighted = Vurgulanan
settings-fc-state-current-sort = Geçerli Sıralama
settings-fc-state-current-sort-h = Geçerli Sıralama (Vurgulanan)
settings-fc-state-selected = Seçili
settings-fc-state-selected-h = Seçili (Vurgulanan)
settings-fc-state-inactive-selected = Etkin Olmayan Seçili
settings-fc-state-inactive-selected-h = Etkin Olmayan Seçili (Vurgulanan)
settings-fc-foreground = Ön Plan
settings-fc-background = Arka Plan
settings-fc-bold = Kalın
settings-fc-italic = İtalik
settings-fc-default = Varsayılan
settings-fc-per-lens-accent = Mercek Başına Vurgu
settings-fc-theme-inherit = Tema değişiminde özel renkleri otomatik çevir

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Genel Kısayol
settings-keyboard-hotkey-unavailable = { $chord } kullanılamıyor: başka bir program veya sistem zaten kullanıyor.
settings-keyboard-new-window = Yeni pencere Kısayolu
settings-keyboard-show-window = Pencere göster Kısayolu
settings-keyboard-toggle-window = Pencere aç/kapat Kısayolu
settings-keyboard-show-commands = Şunu içeren komutları göster
settings-keyboard-add-chord = + Akor ekle
settings-keyboard-remove-chord = Kaldır

# §8.10 History.
settings-history-search-enable = Arama geçmişini etkinleştir
settings-history-search-keep = Arama geçmişini { $days } gün sakla
settings-history-run-enable = Çalıştırma geçmişini etkinleştir
settings-history-run-keep = Çalıştırma geçmişini { $days } gün sakla
settings-history-clear-now = Şimdi Temizle
settings-history-privacy-mode = Gizlilik modu
settings-history-per-lens = Mercek başına geçmiş

# §8.11 Indexes (top-level).
settings-ix-database-location = Veritabanı konumu
settings-ix-multiuser = Çok kullanıcılı veritabanı dosya adı
settings-ix-compress = Veritabanını sıkıştır
settings-ix-recent-changes = Son değişiklikleri dizine al
settings-ix-file-size = Dosya boyutunu dizine al
settings-ix-fast-size-sort = Hızlı boyut sıralaması
settings-ix-folder-size = Klasör boyutunu dizine al
settings-ix-fast-folder-size-sort = Hızlı klasör boyutu sıralaması
settings-ix-date-created = Oluşturulma tarihini dizine al
settings-ix-fast-date-created = Hızlı oluşturulma tarihi sıralaması
settings-ix-date-modified = Değiştirilme tarihini dizine al
settings-ix-fast-date-modified = Hızlı değiştirilme tarihi sıralaması
settings-ix-date-accessed = Erişilme tarihini dizine al
settings-ix-fast-date-accessed = Hızlı erişilme tarihi sıralaması
settings-ix-attributes = Öznitelikleri dizine al
settings-ix-fast-attributes = Hızlı öznitelik sıralaması
settings-ix-fast-path-sort = Hızlı yol sıralaması
settings-ix-fast-extension-sort = Hızlı uzantı sıralaması
settings-ix-force-rebuild = Yeniden Oluşturmaya Zorla
settings-ix-compact = Dizini Sıkıştır
settings-ix-verify = Dizini Doğrula
settings-ix-integrity-policy = Dizin bütünlüğü ilkesi
settings-ix-memory-budget = Dizinleyici için bellek bütçesi
settings-ix-throttle = Arka plan dizinleme kısıtlaması

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Yeni sabit birimleri otomatik dahil et
settings-vol-auto-removable = Yeni çıkarılabilir birimleri otomatik dahil et
settings-vol-detected = Algılanan birimler
settings-vol-include = Dizine dahil et
settings-vol-include-only = Yalnızca dahil et (glob/regex)
settings-vol-enable-usn = USN Günlüğünü etkinleştir
settings-vol-enable-fsevents = FSEvents akışını etkinleştir
settings-vol-enable-inotify = inotify'ı etkinleştir (yetki varsa fanotify)
settings-vol-buffer = Günlük arabellek boyutu (KB)
settings-vol-allocation-delta = Ayırma farkı (KB)
settings-vol-load-recent = Başlangıçta günlükten son değişiklikleri yükle
settings-vol-monitor = Değişiklikleri izle
settings-vol-recreate-journal = Günlüğü yeniden oluştur
settings-vol-reset-stream = FSEvents akışını sıfırla
settings-vol-upgrade-fanotify = fanotify'a yükselt (polkit)
settings-vol-remove = Kaldır

# §8.13 Indexes → Folders.
settings-folders-watched = İzlenen klasörler
settings-folders-add = Ekle…
settings-folders-rescan-now = Şimdi Yeniden Tara
settings-folders-rescan-all = Tümünü Şimdi Yeniden Tara
settings-folders-monitor = Değişiklikleri izlemeyi dene
settings-folders-buffer = Arabellek boyutu
settings-folders-rescan-on-full = Arabellek dolunca yeniden tara

# §8.14 Indexes → File Lists.
settings-flists-add = Ekle…
settings-flists-monitor = Değişiklikleri izle
settings-flists-editor = Dosya Listesi Düzenleyicisi…
settings-flists-format = Dosya listesi biçimi
settings-flists-format-text = Metin (satır başına bir yol)
settings-flists-format-json = JSON (üst veriyle)
settings-flists-format-srcb = Freally Paketi (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Gizli dosya ve klasörleri hariç tut
settings-exclude-system = Sistem dosya ve klasörlerini hariç tut
settings-exclude-list-en = Hariç tutma listesini etkinleştir
settings-exclude-folders = Klasörleri hariç tut
settings-exclude-include-only-files = Yalnızca dosyaları dahil et (glob)
settings-exclude-files = Dosyaları hariç tut (glob)
settings-exclude-os-recommended = İşletim sisteminin önerdiği hariç tutmaları uygula
settings-exclude-by-class = Uzantı sınıfına göre hariç tut

# §8.16 Lenses → Filename.
settings-lf-trigram = Üçlü gram ön filtre saldırganlığı
settings-lf-suffix-mem = Sonek dizisi bellek bütçesi
settings-lf-wildcard-limit = Joker karakter genişletme sınırı
settings-lf-regex-timeout = Düzenli ifade zaman aşımı

# §8.17 Lenses → Content.
settings-lc-enable = İçerik merceğini etkinleştir
settings-lc-time-budget = Belge başına süre bütçesi
settings-lc-mem-ceiling = Belge başına bellek üst sınırı
settings-lc-snippet-len = Parça uzunluğu
settings-lc-stop-words = Durdurma sözcükleri dili
settings-lc-re-extract = Ayar değişikliğinde yeniden ayıkla
settings-lc-verify-blobs = Okumada ayıklanan metin blob sağlamalarını doğrula

# §8.18 Lenses → Audio.
settings-la-enable = Ses merceğini etkinleştir
settings-la-lufs-ref = LUFS referans standardı
settings-la-peak-compute = Tepe değerini şununla hesapla
settings-la-silence-thresh = Sessizlik eşiği
settings-la-re-extract-modify = Değiştirme olayında yeniden ayıkla

# §8.19 Lenses → Similarity.
settings-ls-enable = Benzerlik merceğini etkinleştir
settings-ls-sig-size = MinHash imza boyutu (k)
settings-ls-bands = LSH bantları
settings-ls-recall = Geri çağırma eşiği
settings-ls-result-cap = Sonuç üst sınırı

# §8.20 Lenses → Custom.
settings-custom-registry = Kayıt Defteri
settings-custom-trust = Güven
settings-custom-refresh-hashes = Karmaları yenile

# §8.21-§8.22 Network.
settings-net-bind = Bu adreste dinle
settings-net-port = Bağlantı noktasını dinle
settings-net-token-regen = Yeni belirteç oluştur

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Otomatik güncelleme
settings-privacy-prerelease = Ön sürüm kanalı
settings-privacy-network-policy = Ağ çağrıları ilkesi

# §8.24 Logs & Debug.
settings-logs-level = Günlük düzeyi
settings-logs-location = Günlük dosyası konumu
settings-logs-retention = Günlük saklama süresi
settings-logs-debug-overlay = Hata ayıklama katmanını göster
settings-logs-open-folder = Günlük klasörünü aç
settings-logs-export-bundle = Tanılama paketini dışa aktar

# §8.25 Backup, Export, Reset.
settings-backup-export = Ayarları dışa aktar
settings-backup-import = Ayarları içe aktar
settings-backup-export-bookmarks = Yer imi paketini dışa aktar
settings-backup-import-bookmarks = Yer imi paketini içe aktar
settings-backup-reset-all = Tüm ayarları varsayılanlara sıfırla

# §8.26 Locale.
settings-locale-current = Geçerli yerel ayar
settings-locale-rtl-preview = RTL önizlemesi
settings-locale-date-format = Tarih biçimi
settings-locale-number-format = Sayı biçimi

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Lisans
settings-about-credits = Katkıda Bulunanlar
settings-about-notices = Açık kaynak bildirimleri

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = İlk çalıştırma sihirbazı
wizard-step-of-total = Adım { $step } / { $total }
wizard-roots-hint = Freally Sourcerer'ın izlemesini istediğiniz klasörleri veya birimleri ekleyin. Bunu daha sonra Dizinler ayarlarından değiştirebilirsiniz.
wizard-browse = Gözat…
wizard-roots-placeholder = …veya bir yol yapıştırın
wizard-roots-add = Ekle
wizard-roots-remove = Kaldır
wizard-roots-empty = Henüz yapılandırılmış kök yok.
wizard-locale-hint = Freally Sourcerer 18 dilde sunulur. Daha sonra değiştirebilirsiniz.
wizard-theme-hint = Sistem, işletim sisteminizin görünüm ayarını izler.
wizard-back = Geri
wizard-next = İleri

# Status bar polish.
statusbar-hotkey-hint = Kısayol: { $hotkey }
statusbar-cycle-theme = Temayı değiştir
statusbar-indexed-suffix = dizine alındı

# Results / lenses.
lens-expand = Merceği genişlet
lens-collapse = Merceği daralt
lens-no-matches = Bu mercekte eşleşme yok.

# Preview pane.
preview-header = Önizleme
preview-loading = Yükleniyor…
preview-select-file = Önizlemek için bir dosya seçin.
preview-unavailable = Önizleme yok

# Bookmarks.
bookmarks-label = ★ Yer İmleri
bookmarks-empty-hint = Henüz yer imi yok. Geçerli sorguyu kaydetmek için Ctrl+D'ye basın.
bookmarks-organize-title = Yer İmlerini Düzenle
bookmarks-organize-empty = Henüz yer imi yok.
bookmarks-rename = Yeniden Adlandır
bookmarks-close = Kapat

# Settings tree extras.
settings-group-history = Geçmiş
settings-group-privacy = Gizlilik ve Güncellemeler
settings-group-logs = Günlükler ve Hata Ayıklama
settings-group-backup = Yedekleme, Dışa Aktarma, Sıfırlama
settings-tree-custom-lens = Özel
settings-unsaved-changes = kaydedilmemiş değişiklikler

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Telif Hakkı © 2026 Mike Weaver.
about-close = Kapat
about-notices = Üçüncü taraf bildirimleri

# Connect endpoint dialog.

# UI panel.
ui-hint = Tema, tepsi / menü çubuğu tümleştirmesi, yazarken arama, satır yoğunluğu. Doğrudan voidtools-Everything denkliği artı (+) ile işaretlenmiş Freally Sourcerer eklentileri.
ui-section-theme = Tema
ui-theme-system-default = Sistem (varsayılan)
ui-section-tray = Tepsi / Menü Çubuğu
ui-section-search-behavior = Arama Davranışı
ui-section-result-rows = Sonuç Satırları
ui-single-click-system-default = Sistem ayarları (varsayılan)
ui-single-click-always = Her zaman tek tıklama
ui-single-click-always-double = Her zaman çift tıklama
ui-underline-always = Her zaman
ui-underline-on-hover = Üzerine gelince
ui-underline-never = Asla

# Home panel.
home-hint = Uygulama başlangıcında yüklenen varsayılanlar — her açılır menü "Son değeri kullan" seçeneğinde kalabilir veya sabit bir değere sabitlenebilir. Mercek görünürlüğü / sonuç sınırları Freally Sourcerer eklentileridir (+).
home-section-match = Eşleştirme Varsayılanları
home-section-search-sort = Arama ve Sıralama Varsayılanları
home-search-placeholder = Varsayılan olarak boş
home-section-index = Dizin Kaynağı
home-file-list-path = Dosya listesi yolu
home-https-endpoint = HTTPS API uç nokta URL'si
home-endpoint-token = Belirteç (parmak izi gösterilir)

# Backup panel.
backup-section-settings = Ayarlar (+)
backup-section-bookmarks = Yer İmleri + Özel Ayıklayıcılar (+)
backup-section-reset = Sıfırla
backup-toast-exported = Ayarlar { $path } konumuna aktarıldı
backup-toast-export-failed = Dışa aktarma başarısız: { $error }
backup-toast-imported = Ayarlar içe aktarıldı
backup-toast-import-failed = İçe aktarma başarısız: { $error }
backup-toast-bookmarks-exported = Yer imleri dışa aktarıldı
backup-toast-bookmarks-export-failed = Yer imi dışa aktarımı başarısız: { $error }
backup-toast-bookmarks-imported = Yer imleri içe aktarıldı
backup-toast-bookmarks-import-failed = Yer imi içe aktarımı başarısız: { $error }
backup-confirm-reset = Tüm ayarlar varsayılanlara sıfırlansın mı? Bu geri alınamaz (iletişim kutusu açık kalır).
backup-confirm-import-commands = Bu ayar dosyası, bilgisayarınızda program çalıştırabilen özel komutlar ekliyor: { $programs }. İçe aktarılsın mı?
backup-toast-reset = Tüm ayarlar sıfırlandı

# Keyboard panel.
keyboard-section-global = Genel Kısayollar
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Komutlar
keyboard-placeholder-command = komut kimliği (ör. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Arama Geçmişi
history-section-run = Çalıştırma Geçmişi
history-section-privacy = Gizlilik (+)
history-record-filename = Dosya adı merceği geçmişini kaydet
history-record-content = İçerik merceği geçmişini kaydet
history-record-audio = Ses merceği geçmişini kaydet
history-record-similarity = Benzerlik merceği geçmişini kaydet

# Locale panel.
locale-section-language = Dil (+)
locale-section-time-date = Saat / Tarih (+)
locale-date-os = İşletim sistemi varsayılanı
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Özel
locale-date-custom-format = Özel biçim
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Sayılar (+)
locale-number-os = İşletim sistemi varsayılanı
locale-number-custom = Özel
locale-thousands-sep = Binlik ayırıcı
locale-decimal-sep = Ondalık ayırıcı

# Folders panel.
folders-hint = Varsayılan birimlerin ötesinde ek izlenen klasörler.
folders-list-title = İzlenen klasörler
folders-empty = Henüz klasör eklenmedi.
folders-remove = Kaldır
folders-section-title-dynamic = { $path } için ayarlar
folders-section-schedule = Yeniden tarama zamanlaması
folders-schedule-daily = Her gün SS:DD'de
folders-schedule-hours = Her N saatte bir
folders-schedule-minutes = Her N dakikada bir
folders-minutes = Dakika
folders-network-note = Başka bir makinedeki klasör: bu PC'nin okuyabileceği bir değişiklik günlüğü yoktur, bu yüzden izlenmez, zamanlamasına göre yeniden taranır (siz değiştirmezseniz 30 dakikada bir).
folders-schedule-never = Asla
folders-hour = Saat
folders-minute = Dakika
folders-hours = Saat
folders-id-label = Klasör kimliği (salt okunur)
folders-select-prompt = Yapılandırmak için bir klasör seçin.
folders-section-extras = Freally Sourcerer Ekstraları (+)
folders-extras-note = Uykudan devam ederken yeniden tarama bu sürümde varsayılan olarak etkindir; geçiş anahtarı, Faz 13'ün cilalama aşamasında klasör düzeyindeki denetimlere katılacaktır.

# Volumes panel.
volumes-hint = voidtools-Everything'in NTFS / ReFS panellerinin platformlar arası karşılığı. NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux) otomatik algılanır.
volumes-section-auto-include = Otomatik dahil etme
volumes-list-title = Algılanan birimler
volumes-detecting = Algılanıyor…
volumes-empty = Birim algılanmadı.
volumes-select-prompt = Yapılandırmak için bir birim seçin.

# About panel polish.
about-section-version = Sürüm (+)
about-section-license = Lisans (+)
about-license-text = GNU AGPL sürüm 3 kapsamında özgür yazılım. İstek üzerine ticari lisans sunulur.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Katkıda Bulunanlar (+)
about-credits-inspired = voidtools tarafından geliştirilen Everything'den esinlenilmiştir.
about-credits-voidtools = voidtools.com
about-credits-repo = Proje deposu

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Freally Sourcerer ile çalışmaya yönelik komutları içerir.
menu-file-new-window = Yeni Arama Penceresi
menu-file-open-list = Dosya Listesi Aç…
menu-file-close-list = Dosya Listesini Kapat
menu-file-close = Kapat
menu-file-export-results = Sonuçları Dışa Aktar…
menu-file-exit = Çıkış

# Edit menu.
menu-edit-hint = Arama sonuçlarını düzenlemeye yönelik komutları içerir.
menu-edit-cut = Kes
menu-edit-copy = Kopyala
menu-edit-paste = Yapıştır
menu-edit-copy-to-folder = Klasöre Kopyala…
menu-edit-move-to-folder = Klasöre Taşı…
menu-edit-select-all = Tümünü Seç
menu-edit-invert-selection = Seçimi Ters Çevir
menu-edit-delete = Sil…
menu-edit-select-dupes = Kopyaları seç
menu-edit-keep-oldest = En eskisini tut
menu-edit-keep-newest = En yenisini tut
menu-edit-keep-shortest = En kısa yolu tut
delete-confirm-bin-one = Bu dosya Geri Dönüşüm Kutusu'na taşınsın mı?
delete-confirm-bin-many = Bu { $count } dosya Geri Dönüşüm Kutusu'na taşınsın mı?
delete-confirm-trash-one = Bu dosya Çöp Kutusu'na taşınsın mı?
delete-confirm-trash-many = Bu { $count } dosya Çöp Kutusu'na taşınsın mı?
menu-edit-advanced = Gelişmiş
menu-edit-copy-full-name = Tam Adı Kopyala
menu-edit-copy-path = Yolu Kopyala
menu-edit-copy-filename = Dosya Adını Kopyala
menu-edit-copy-as-json = JSON Olarak Kopyala
menu-edit-copy-with-metadata = Üst Veriyle Kopyala

# View menu.
menu-view-hint = Görünümü değiştirmeye yönelik komutları içerir.
menu-view-filters = Filtreler
menu-view-preview = Önizleme
menu-view-status-bar = Durum Çubuğu
menu-view-thumbs-xl = Çok Büyük Küçük Resimler
menu-view-thumbs-l = Büyük Küçük Resimler
menu-view-thumbs-m = Orta Küçük Resimler
menu-view-details = Ayrıntılar
menu-view-window-size = Pencere Boyutu
menu-view-window-size-hint = Pencere boyutunu ayarlamaya yönelik komutları içerir.
menu-view-window-small = Küçük
menu-view-window-medium = Orta
menu-view-window-large = Büyük
menu-view-window-auto = Otomatik Sığdır
menu-view-zoom = Yakınlaştır
menu-view-zoom-hint = Yazı tipi ve simge boyutunu ayarlamaya yönelik komutları içerir.
menu-view-zoom-in = Yakınlaştır
menu-view-zoom-out = Uzaklaştır
menu-view-zoom-reset = Sıfırla
menu-view-sort-by = Sıralama ölçütü
menu-view-sort-by-hint = Sonuç listesini sıralamaya yönelik komutları içerir.
menu-view-sort-name = Ad
menu-view-sort-path = Yol
menu-view-sort-size = Boyut
menu-view-sort-ext = Uzantı
menu-view-sort-type = Tür
menu-view-sort-modified = Değiştirilme Tarihi
menu-view-sort-attributes = Öznitelikler
menu-view-sort-run-count = Çalıştırma Sayısı
menu-view-sort-run-date = Çalıştırılma Tarihi
menu-view-sort-length = Uzunluk
menu-view-sort-similarity = Benzerlik Puanı
menu-view-sort-asc = Artan
menu-view-sort-desc = Azalan
menu-view-go-to = Git
menu-view-refresh = Yenile
menu-view-theme = Tema
menu-view-theme-hint = Sistem, açık veya koyu temalar arasında geçiş yapın.
menu-view-lenses = Mercekler
menu-view-lenses-hint = Sonuç listesindeki her merceğin görünürlüğünü aç/kapat.
menu-view-on-top = Üstte
menu-view-on-top-hint = Bu pencereyi diğer pencerelerin üstünde tutmaya yönelik komutları içerir.
menu-view-on-top-never = Asla
menu-view-on-top-always = Her zaman
menu-view-on-top-while-searching = Arama Yaparken

# Search menu.
menu-search-hint = Arama geçişlerini içerir.
menu-search-match-case = Büyük/Küçük Harf Eşleştir
menu-search-match-whole-word = Tam Sözcük Eşleştir
menu-search-match-path = Yol Eşleştir
menu-search-match-diacritics = Aksan İşaretlerini Eşleştir
menu-search-enable-regex = Düzenli İfadeyi Etkinleştir
menu-search-advanced = Gelişmiş Arama…
menu-search-add-to-filters = Filtrelere Ekle…
menu-search-organize-filters = Filtreleri Düzenle…
menu-search-filter-everything = Everything
menu-search-filter-archive = Sıkıştırılmış (Arşiv)
menu-search-filter-folder = Klasör
menu-search-filter-custom = Özel Filtre…

# Bookmarks menu.
menu-bookmarks-hint = Yer imleriyle çalışmaya yönelik komutları içerir.
menu-bookmarks-add = Yer İmlerine Ekle
menu-bookmarks-organize = Yer İmlerini Düzenle…

# Tools menu.
menu-tools-hint = Araç komutlarını içerir.
menu-tools-connect = Başka bir Sourcerer'a bağlan…
menu-tools-disconnect = Diğer Sourcerer ile bağlantıyı kes
menu-tools-file-list-editor = Dosya Listesi Düzenleyicisi…
menu-tools-index-maintenance = Dizin bakımı
menu-tools-index-maintenance-hint = Dizin bakım araçları.
menu-tools-verify-index = Dizini Doğrula…
menu-tools-compact-index = Dizini Sıkıştır…
menu-tools-rebuild-index = Dizini Yeniden Oluşturmaya Zorla…
menu-tools-custom-extractor = Özel Ayıklayıcı Yöneticisi…
menu-tools-custom-extractor-hint = Wasm korumalı alandaki özel ayıklayıcıları yönetin.
menu-tools-options = Seçenekler…

# Help menu.
menu-help-hint = Yardım komutlarını içerir.
menu-help-help = Freally Sourcerer Yardımı
menu-help-search-syntax = Arama Söz Dizimi
menu-help-regex-syntax = Düzenli İfade Söz Dizimi
menu-help-audio-ref = Ses Değiştirici Başvurusu
menu-help-similarity-ref = Benzerlik Değiştirici Başvurusu
menu-help-cli-options = Komut Satırı Seçenekleri
menu-help-website = Freally Sourcerer Web Sitesi
menu-help-check-updates = Güncellemeleri Denetle…
menu-help-sponsor = Sponsor Ol / Bağış Yap
menu-help-about = Freally Sourcerer Hakkında…

# Result column headers (short forms used in the table header row).
column-name = Ad
column-path = Yol
column-size = Boyut
column-modified = Değiştirilme
column-type = Tür
column-ext = Uzantı
column-sort-by = { $name } ölçütüne göre sırala
column-resize = { $name } sütununu yeniden boyutlandır

# Section subtitle bars used inside multiple settings panels.
section-behavior = Davranış
section-rendering = İşleme
section-status-bar = Durum Çubuğu
section-display-format = Görüntüleme Biçimi
section-loading-priority = Yükleme Önceliği
section-compatibility = Uyumluluk
section-storage = Depolama
section-index-fields = Dizin Alanları
section-maintenance = Bakım
section-logging = Günlük Kaydı
section-tools = Araçlar
section-privacy = Gizlilik
section-auto-update = Otomatik güncelleme (+)
section-bind = Sunucu
section-lens = Mercek
section-budgets = Bütçeler
section-other = Diğer
section-per-format-mode = Biçim Başına Mod
section-loudness = Ses Yüksekliği
section-tuning = İnce Ayar (+)
section-minhash-lsh = MinHash + LSH Parametreleri (+)
section-top-level = Üst düzey
section-file-globs = Dosya glob'ları
section-file-list-settings = Seçili dosya listesi için ayarlar
section-editor-format = Düzenleyici + Biçim (E + +)
section-api-server = Bağlanılan PC'ler
section-freally-extras = Freally Sourcerer Ekstraları (+)
section-freally-additions = Freally Sourcerer Eklentileri (+)
section-freally-extensions = Freally Sourcerer Uzantıları (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Son değeri kullan
opt-use-last-value-default = Son değeri kullan (varsayılan)
opt-low = Düşük
opt-normal-default = Normal (varsayılan)
opt-high = Yüksek
opt-disabled = Devre dışı
opt-off = Kapalı
opt-on-battery = Pilde çalışırken
opt-always = Her zaman
opt-clamp-default = Sınırla (varsayılan)
opt-wrap = Kaydır
opt-none = Yok
opt-strict-refuse = Katı (bozulmada sorguları reddet)
opt-lenient-warn = Hoşgörülü (uyar ama sorgula)
opt-system-default = Sistem varsayılanı
opt-drag-select = Sürükleyerek seç
opt-auto-binary = Otomatik (ikili)
opt-auto-decimal = Otomatik (ondalık)

# Unit suffixes shown next to number inputs.
unit-days = gün
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Erken
opt-lazy-default = Tembel (varsayılan)
opt-on = Açık
opt-on-default = Açık (varsayılan)
opt-all = Tümü
opt-weekly = Haftalık
opt-monthly = Aylık
opt-name-asc = Ad artan
opt-name-desc = Ad azalan
opt-size-asc = Boyut artan
opt-size-desc = Boyut azalan
opt-modified-asc = Değiştirilme tarihi artan
opt-modified-desc = Değiştirilme tarihi azalan
opt-compact = Sıkışık
opt-comfortable = Rahat
opt-details = Ayrıntılar
opt-thumbnails = Küçük resimler
opt-local-db-default = Yerel veritabanı (varsayılan)
opt-file-list = Dosya listesi
opt-https-endpoint = HTTPS API uç noktası
opt-right-default = Sağ (varsayılan)
opt-bottom = Alt
opt-or-and-default = OR > AND (varsayılan)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (varsayılan)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Yayın filmi (-23)
opt-true-peak = Gerçek tepe (4× aşırı örnekleme, varsayılan)
opt-sample-peak = Örnek tepe
opt-auto-per-doc = Otomatik (belge başına)
opt-log-error = Hata
opt-log-warn = Uyarı
opt-log-info-default = Bilgi (varsayılan)
opt-log-debug = Hata Ayıklama
opt-log-trace = İzleme


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } kopya · { $bytes }
dupe-group-same-contents = Aynı içerik · { $size }
status-comparing-contents = İçerikler karşılaştırılıyor: { $total } dosyadan { $done } tanesi
status-file-list = Dosya listesi: { $name }
status-file-list-truncated = İlk 5.000 kayıt gösteriliyor
refine-label = Sonuçlar içinde
refine-input-label = Geçerli sonuçları daralt
refine-placeholder = Daraltmak için yazın, eklemek için Enter
refine-count = { $total } içinden { $shown }
refine-remove-chip = { $term } daraltmasını kaldır
refine-clear = Temizle
refine-close = Daraltma çubuğunu kapat
menu-search-within-results = Sonuçlar içinde ara
ctx-menu-label = Sonuç eylemleri
ctx-open = Aç
ctx-reveal = Dosya yöneticisinde göster
ctx-view-hits = Eşleşmeleri bağlamıyla gör
ctx-open-with = Birlikte aç
ctx-open-with-none = Kayıtlı uygulama yok
ctx-loading = Yükleniyor…
ctx-copy-contents = İçeriği kopyala
ctx-copy-as-file = Dosya olarak kopyala
ctx-copy-path-list = Yol listesini kopyala
ctx-quote-lines = Her satıra bir tane
ctx-quote-quoted = Tırnak içinde
ctx-quote-space = Boşlukla ayrılmış
ctx-quote-escaped = Kabuk için kaçışlı
ctx-terminal-here = Burada terminal aç
ctx-delete = Sil…
verb-failed = { $verb } başarısız: { $error }
hitviewer-title = { $name } içindeki eşleşmeler
hitviewer-no-matches = Eşleşme yok
hitviewer-match-position = { $total } eşleşmeden { $current }.
hitviewer-prev = Önceki
hitviewer-next = Sonraki
hitviewer-loading = Çıkarılıyor…
hitviewer-extractor = { $id } tarafından çıkarıldı
hitviewer-truncated = Belge görüntüleme için kısaltıldı
hitviewer-keys = F3 sonraki · Shift+F3 önceki · Esc kapat
close = Kapat
toast-dismiss = Kapat
toast-file-list-opened = { $name } açıldı — { $count } kayıt
toast-file-list-open-failed = Dosya listesi açılamadı: { $error }
toast-export-done = { $written } sonuç { $format } olarak dışa aktarıldı
toast-export-lossy = { $total } sonuçtan { $written } tanesi { $format } olarak dışa aktarıldı
toast-export-failed = Dışa aktarma başarısız: { $error }
toast-search-failed = Arama başarısız: { $error }
toast-new-window-failed = Yeni bir arama penceresi açılamadı: { $error }
toast-settings-save-failed = Ayarlar kaydedilemedi: { $error }
toast-settings-reset-failed = Varsayılanlar geri yüklenemedi: { $error }
toast-index-root-failed = { $path } dizine eklenemedi: { $error }
report-button = Bildir
report-unavailable = Bildirim sayfası açılamadı.
report-crashed = Freally Sourcerer geçen sefer beklenmedik şekilde kapandı.
report-dismiss = Kapat
settings-privacy-reports = Hata raporları yalnızca Freally Sourcerer bir hatayla karşılaştığında ya da çöktüğünde önerilir. “Bildir”, freallyproducts.com üzerindeki bildirim sayfasını tarayıcınızda açar ve raporun tam olarak neler içerdiğini gösterir: uygulamanın neresinde hata oluştuğu, uygulama sürümü ve işletim sisteminiz; her dosya yolundan yalnızca dosyanın adı kalır. Siz o sayfadan göndermedikçe hiçbir şey gönderilmez.
logs-crash-drills = Çökme raporu provaları
logs-simulate-crash = Çökme raporunu benzet
logs-force-crash = Test çökmesi zorla ve çık
updates-check-now = Şimdi güncellemeleri denetle
updates-checking = Denetleniyor…
updates-last-checked = Son denetim
updates-never-checked = Hiç
updates-current = En son sürümü ({ $current }) kullanıyorsunuz.
updates-available = { $version } sürümü mevcut. Şu anda { $current } kullanıyorsunuz.
updates-confirm-title = Güncellemeyi kur
updates-confirm-body = Freally Sourcerer { $version } mevcut.\n\nŞu anda { $current } kullanıyorsunuz. Freally Sourcerer’ı kapatıp yeni sürümü şimdi kurmak ister misiniz?
updates-confirm-yes = Evet, kur
updates-confirm-no = Şimdi değil
updates-installing = { $version } indiriliyor ve kuruluyor… Freally Sourcerer kapanacak.
updates-failed = Güncelleme başarısız: { $error }
updates-notes-heading = Yenilikler
toast-copied-paths = { $count } yol kopyalandı
toast-copied-contents = { $name } içeriği kopyalandı
toast-copied-files = { $count } dosya kopyalandı
settings-node-custom-commands = Özel komutlar
settings-custom-commands-hint = Buraya eklediğiniz komutlar sonuçların sağ tık menüsünde görünür. Argümanlarda { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } ve { "{" }ext{ "}" } kullanın.
settings-custom-commands-empty = Henüz özel komut yok.
settings-custom-commands-unnamed = Adsız komut
settings-custom-commands-name = Ad
settings-custom-commands-program = Program
settings-custom-commands-args = Argümanlar
settings-custom-commands-extensions = Yalnızca şu uzantılar için
settings-custom-commands-add = Komut ekle
did-you-mean-label = Şunu mu demek istediniz
menu-search-match-phonetic = CJK sesletimini eşleştir

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Dizin Durumu…
health-title = Dizin durumu
health-loading = Dizin durumu okunuyor…
health-all-good = İzlenen tüm konumlar güncel.
health-no-watched-roots = Henüz hiçbir klasör dizinlenmiyor.
health-col-volume = Konum
health-col-status = Durum
health-col-lag = Gecikme
health-col-last-event = Son değişiklik
health-col-applied = Uygulanan
health-col-dropped = Düşürülen
health-col-queue = Kuyruk
health-status-live = Canlı
health-status-scan-only = Yalnızca tarama
health-lag-value = { $last } ms (tepe { $max } ms)
health-no-events-yet = Henüz değişiklik yok
health-never = Hiç
health-ago = { $secs } sn önce
health-legend = Gecikme, diskteki bir değişiklikten sonuçlarda görünmesine kadar geçen süredir. “Uygulanan” dizinlenen olayları sayar, birleştirilen olaylar parantez içindedir.
health-extraction-untracked = İçerik çıkarma birikimi henüz izlenmiyor.
health-extraction-backlog = İçerik çıkarma birikimi: { $count }
health-fix-rebuild = Dizini yeniden oluştur
health-advice-journal-stream-reset = İşletim sistemi { $root } üzerindeki değişiklik akışını attı. Bu sırada yapılan değişiklikler dizinde yok — yeniden oluşturma onları geri getirir.
health-advice-events-dropped = { $root } üzerinde { $count } değişiklik dizinlenebileceğinden hızlı geldi ve düşürüldü. Yeniden oluşturma onları geri getirir.
health-advice-not-monitoring = { $root } üzerindeki değişiklikler izlenmiyor; sonuçlar yalnızca klasör yeniden tarandığında güncellenir.
health-advice-high-lag = { $root } üzerindeki değişikliklerin sonuçlarda görünmesi { $count } ms’ye kadar sürüyor.
health-advice-queue-saturated = { $root } için değişiklik kuyruğu neredeyse dolu ({ $count } bekliyor); değişiklikler düşürülmeye başlayabilir.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = çevrimdışı — { $name }
results-similarity-score = benzerlik { $score }
results-offline-badge-title = Bu dosyanın bulunduğu sürücü bağlı değil. Kayıt, Freally Sourcerer'ın o aygıt için tuttuğu katalogdan geliyor.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Geri al
menu-edit-redo = Yinele
menu-edit-bulk-rename = Yeniden adlandır…
rename-title = Seçili { $count } öğeyi yeniden adlandır
rename-find = Bul
rename-replace = Şununla değiştir
rename-use-regex = Düzenli ifade
rename-ignore-case = Büyük/küçük harfi yoksay
rename-part = Şuna uygula
rename-part-stem = Uzantısız ad
rename-part-full = Tüm dosya adı
rename-case = Harf durumu
rename-case-none = Değişmedi
rename-case-lower = küçük harf
rename-case-upper = BÜYÜK HARF
rename-case-title = Her Kelime Büyük
rename-counter-start = Sayaç başlangıcı
rename-hint = Sayaç için { "{" }n{ "}" }, doldurmak için { "{" }n:03{ "}" } kullanın. Düzenli ifadelerde $1 bir grup ekler.
rename-col-before = Önce
rename-col-after = Sonra
rename-col-status = Durum
rename-status-ok = Yeniden adlandırılacak
rename-status-unchanged = Değişmedi
rename-status-invalid = Geçersiz ad
rename-status-collision = İki dosya aynı adı alırdı
rename-status-exists = Bu ada sahip bir dosya zaten var
rename-invalid-empty = Ad boş kalırdı
rename-invalid-path-separator = Ad klasör ayıracı içeremez
rename-invalid-dot-name = Ad . veya .. olamaz
rename-invalid-forbidden-character = Ad izin verilmeyen bir karakter içeriyor
rename-invalid-reserved-name = Ad işletim sistemi tarafından ayrılmış
rename-invalid-bad-pattern = Arama deseni geçersiz
rename-summary = { $count } dosya yeniden adlandırılacak.
rename-blocked = Yeniden adlandırmadan önce işaretli satırları düzeltin. O zamana kadar hiçbir şey değişmez.
rename-apply = Yeniden adlandır
rename-toast-done = { $count } dosya yeniden adlandırıldı
rename-nothing-selected = Önce bazı sonuçları seçin.
ops-toast-undone = Geri alındı — { $count } dosya eski haline döndü
ops-toast-redone = Yinelendi — { $count } dosya yeniden adlandırıldı
about-portable-on = Taşınabilir mod açık
about-portable-hint = Dizininiz, ayarlarınız ve yer imleriniz bu klasörde kalır. Bu bilgisayara hiçbir şey yazılmaz.
settings-results-natural-sort = Doğal sıralama (file2, file10 öncesinde)
menu-search-ignore-punctuation = Noktalama işaretlerini yoksay
menu-search-ignore-whitespace = Boşlukları yoksay
regex-builder-title = Düzenli ifade oluşturucu
regex-builder-placeholder = Bir desen yaz, örn. ^rapor-\d+
regex-builder-match-count = Gösterilen { $total } addan { $matched } tanesi eşleşiyor
regex-builder-no-results = Önce bir arama yap — oluşturucu desenini ekrandaki adlarla dener.
regex-builder-cheatsheet = Kopya kâğıdı
regex-builder-flavor-note = Rust söz dizimi. Geri başvuru ve lookaround yok — arama motoru bunları desteklemiyor.
regex-builder-use = Bu deseni kullan
regex-cheat-any = Herhangi bir karakter
regex-cheat-classes = Rakam, sözcük karakteri, boşluk
regex-cheat-set = Kümeden biri ya da kümeden hiçbiri
regex-cheat-repeat = Sıfır veya daha çok, bir veya daha çok, isteğe bağlı
regex-cheat-count = Tam olarak, en az ya da bir aralık
regex-cheat-anchor = Adın başı ve sonu
regex-cheat-alt = Ya biri ya öteki
regex-cheat-inline-flag = Buradan sonra büyük/küçük harfi yoksay
regex-cheat-noncapturing = Yakalamadan grupla
regex-cheat-escape = Özel karakteri kaçır
quicklook-title = Büyük Önizleme
quicklook-position = { $total } içinden { $at }
quicklook-hint = Ok tuşları sonuçlar arasında gezinir · Boşluk veya Esc kapatır
quicklook-open-native = macOS Hızlı Bakış’ta aç
menu-view-sidebar = Kenar çubuğu
sidebar-title = Kenar çubuğu
sidebar-bookmarks = Yer imleri
sidebar-filters = Filtreler
sidebar-volumes = Birimler
sidebar-recent = Son aramalar
sidebar-no-bookmarks = Henüz yer imi yok
sidebar-no-volumes = Dizinlenmiş birim yok
sidebar-no-recent = Henüz bir şey yok
sidebar-clear-recent = Temizle
menu-tools-permission-health = İzin durumu…
permissions-title = İzin durumu
permissions-all-clear = Freally Sourcerer'dan dizinlemesini istediğiniz her şey okunabildi.
permissions-summary = Erişim reddedildiği için { $denied } klasör okunamadı, { $other } klasör ise başka nedenlerle başarısız oldu. İçlerindeki dosyalar dizinde değil ve sonuçlarda görünmeyecek.
permissions-truncated = { $dropped } tanesi daha sayıldı ama listelenmedi.
permissions-how-to-fix = Bu nasıl düzeltilir
permissions-by-volume = Nerede
permissions-group-counts = { $denied } reddedildi · { $other } diğer
permissions-macos-granted = Freally Sourcerer'ın zaten Tam Disk Erişimi var. Aşağıdaki klasörler başka bir şey tarafından korunuyor — sahipliklerini ve izinlerini kontrol edin.
permissions-macos-steps = Tam Disk Erişimi vermediğiniz sürece macOS bu klasörleri korur. Gizlilik ve Güvenlik → Tam Disk Erişimi'ni açın, Freally Sourcerer'ı etkinleştirin, Freally Sourcerer'dan çıkıp yeniden açın ve yeniden tarayın.
permissions-macos-open-settings = Tam Disk Erişimi ayarlarını aç
permissions-macos-undetermined = Freally Sourcerer, Tam Disk Erişimi'nin zaten verilip verilmediğini belirleyemedi; sorun bu olmayabilir.
permissions-linux-steps = Kullanıcınız bu yolları okuyamıyor. Klasörün sahibini ve modunu kontrol edin ya da dosya sistemini hesabınızın geçebileceği izinlerle bağlayın. Sistem genelindeki yolları dizinlemek, arka plan hizmetinin yükseltilmiş ayrıcalıklarla çalışmasını gerektirebilir.
permissions-windows-steps = Bir Windows erişim kuralı hesabınızı reddediyor. Hangi kuralın geçerli olduğunu görmek için klasörün Özellikler → Güvenlik bölümünü açın ya da dizin hizmetini okuyabilen bir kullanıcı olarak çalıştırın.
permissions-generic-steps = İşletim sistemi bu yolları okumayı reddetti. İzinlerini kontrol edin.
status-paths-skipped = { $count } klasör atlandı
media-open-externally = Sistem oynatıcısında aç
media-play-pause = Oynat veya duraklat
media-seek = İleri sar
media-loop = Döngü
media-volume = Ses düzeyi

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — özellik merceği. Özellik adları kayıt anahtarından türetilir ve çevrilmez.
lens-property = Özellikler
settings-lp-blurb = Bir arama ilk kez sorduğunda dosya başlıklarını okur — görüntü boyutları, EXIF, belge yazarları, ikili mimari — ve dosya değişene kadar yanıtı saklar.
settings-lp-enable = Özellik merceğini etkinleştir
settings-lp-budget = Dosya başına çıkarma süresi
section-lp-groups = Özellik grupları
section-lp-columns = Sütunlar
settings-lp-auto-layouts = Tek bir tür süzgeci seçildiğinde sütunları otomatik değiştir
section-lp-sqlite = SQLite veritabanları
settings-lp-sqlite-blurb = Tablo ve sütun adları her zaman dizinlenir. Satır içerikleri ise yalnızca bunu açarsanız — indirilenler klasöründeki bir veritabanı birinin uygulama verisidir.
settings-lp-sqlite-rows = Metin sütunlarının ilk satırlarını dizinle
column-add = Sütun ekle
column-remove = { $name } sütununu kaldır
stats-title = Sonuç istatistikleri
stats-open-hint = Bu sonuçların istatistiklerini göster
stats-loading = Özetleniyor…
stats-failed = Bu sonuçlar özetlenemedi: { $error }
stats-truncated = İlk 200.000 eşleşme sayıldı; aşağıdaki her sayı bir alt sınırdır.
stats-files = Dosyalar
stats-folders = Klasörler
stats-total-bytes = Toplam boyut
stats-dupe-groups = Kopya grupları
stats-dupe-freed = Her birinden biri tutulunca boşalan
stats-extremes = Uç değerler
stats-largest = En büyük
stats-oldest = En eski
stats-newest = En yeni
stats-by-kind = Türe göre
stats-by-extension = Uzantıya göre
yes = Evet
no = Hayır

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Genişlik
property-height = Yükseklik
property-dimensions = Boyutlar
property-aspect-ratio = En boy oranı
property-orientation = Yön
property-megapixels = Megapiksel
property-bit-depth = Bit derinliği
property-color-space = Renk alanı
property-has-alpha = Saydamlık var
property-animated = Hareketli
property-frame-count = Kare sayısı
property-progressive = Aşamalı
property-icc-profile = ICC profili
property-date-taken = Çekim tarihi
property-camera-make = Kamera markası
property-camera-model = Kamera modeli
property-iso = ISO
property-aperture = Diyafram
property-focal-length = Odak uzaklığı
property-flash = Flaş
property-has-gps = GPS var
property-video-codec = Video kodeki
property-container = Kapsayıcı
property-duration = Süre
property-resolution = Çözünürlük
property-framerate = Kare hızı
property-video-bitrate = Video bit hızı
property-audio-tracks = Ses parçaları
property-subtitle-tracks = Altyazı parçaları
property-author = Yazar
property-title = Başlık
property-subject = Konu
property-keywords = Anahtar sözcükler
property-page-count = Sayfa sayısı
property-word-count = Sözcük sayısı
property-created-with = Oluşturan uygulama
property-binary-type = İkili dosya türü
property-product-name = Ürün adı
property-company = Şirket
property-file-version = Dosya sürümü
property-product-version = Ürün sürümü
property-signature = İmza
property-publisher = Yayımcı
property-package-name = Paket adı
property-package-version = Paket sürümü
property-package-arch = Paket mimarisi
property-package-vendor = Paket sağlayıcısı
property-package-format = Paket biçimi
property-bundle-id = Paket kimliği
property-link-target = Kısayol hedefi
property-link-args = Kısayol bağımsız değişkenleri
property-link-type = Kısayol türü
property-broken-link = Bozuk kısayol
property-entry-count = Girdi sayısı
property-compression-ratio = Sıkıştırma oranı
property-encrypted-archive = Şifreli arşiv
property-multi-volume = Çok parçalı
property-uncompressed-size = Sıkıştırılmamış boyut
property-font-family = Yazı tipi ailesi
property-font-style = Yazı tipi stili
property-font-weight = Yazı tipi kalınlığı
property-glyph-count = Glif sayısı
property-font-scripts = Yazı sistemleri
property-font-embedding = Gömme
property-from = Kimden
property-mail-to = Kime
property-mail-date = Gönderim tarihi
property-attachment-count = Ek sayısı
property-message-count = İleti sayısı
property-table-count = Tablo sayısı
property-table-names = Tablo adları
property-column-names = Sütun adları
property-row-count = Satır sayısı
property-artist = Sanatçı
property-album-artist = Albüm sanatçısı
property-album = Albüm
property-genre = Tür
property-year = Yıl
property-track = Parça
property-composer = Besteci
property-loop = Döngü
property-root-note = Kök nota
property-tempo = Tempo
property-beats = Vuruşlar

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Son Kullanıcı Lisans Sözleşmesi
eula-version = Sürüm { $version }
eula-intro = Lütfen aşağıdaki sözleşmeyi inceleyin. Freally Sourcerer'ı kullanmadan önce kabul etmeniz gerekir.
eula-scroll-hint = "Kabul Ediyorum" seçeneğini etkinleştirmek için sona kadar kaydırın.
eula-thanks = Okuduğunuz için teşekkürler.
eula-agree = Kabul Ediyorum
eula-decline = Reddet ve Çık
eula-error = Kabul kaydedilemedi: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Simge durumuna küçült
titlebar-maximize = Ekranı kapla
titlebar-restore = Önceki boyut
titlebar-close = Kapat

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = { $name } önizlemesi
peek-play = Oynat

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Etiketler…
ctx-note = Not…
ctx-add-to-collection = Koleksiyona ekle
ctx-new-collection = Yeni koleksiyon…
ctx-remove-from-collection = Koleksiyondan çıkar
tags-title-one = { $name } etiketleri
tags-title-many = { $count } dosyanın etiketleri
tags-none = Henüz etiket yok.
tags-remove = { $tag } etiketini kaldır
tags-keep = { $tag } etiketini koru
tags-add-label = Etiket ekle
tags-add-placeholder = iş, acil
tags-hint = Etiketleri virgülle ayırın. Etiketler dizinin yanında tutulur, asla dosyada değil.
note-title = { $name } için not
note-label = Not
note-hint = Boş bir not, notu kaldırır.
collection-new-title = Yeni koleksiyon
collection-rename-title = { $name } adını değiştir
collection-name-label = Ad
collection-name-quote = Bir ad çift tırnak içeremez.
collection-delete-confirm = { $name } koleksiyonu silinsin mi? Dosyaları oldukları yerde kalır.
sidebar-collections = Koleksiyonlar
sidebar-no-collections = Henüz yok: bir sonuca sağ tıklayıp Koleksiyona ekle'yi seçin.
sidebar-collection-rename = { $name } adını değiştir
sidebar-collection-delete = { $name } sil
annotation-failed = Kaydedilmedi: { $error }
toast-tags-saved-one = Etiketler kaydedildi
toast-tags-saved-many = { $count } dosyanın etiketleri kaydedildi
toast-note-saved = Not kaydedildi
toast-note-removed = Not kaldırıldı
toast-added-to-collection = { $name } koleksiyonuna { $count } eklendi
toast-removed-from-collection = { $name } koleksiyonundan { $count } çıkarıldı
toast-collection-renamed = Yeni ad: { $name }
toast-collection-deleted = { $name } silindi

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Makroları Düzenle…
macros-title = Makrolar
macros-hint = Bir makro bir aramanın yerini tutar: burada ona bir ad verin, sonra aramada adını ve ardından iki nokta yazın, örneğin work:. Bir değer alması için aramasına $1$ yazın, örneğin by:lovelace.
macros-empty = Henüz makro yok.
macros-name = Ad
macros-add = Ekle
macros-save = Kaydet
macros-edit = Düzenle
macros-refused = Kaydedilmedi: { $reason }
macros-query = Arama

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Anlık Görüntü Kaydet…
menu-search-snapshots = Anlık Görüntüler…
snapshots-title = Anlık Görüntüler
snapshots-save-label = Ekrandaki aramayı şu adla kaydet
snapshots-save = Anlık Görüntü Kaydet
snapshots-empty = Henüz anlık görüntü yok.
snapshots-meta = Dosya: { $count } · alındı { $date }
snapshots-compare = Şimdiyle Karşılaştır
snapshots-since = “{ $name }” sonrasında
snapshots-added = Eklenen: { $count }
snapshots-gone = Kaybolan: { $count }
snapshots-changed = Değişen: { $count }
snapshots-unchanged = O zamandan beri hiçbir şey değişmedi.
snapshots-refused = Yapılmadı: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Bu Aramayı İzle…
monitors-title = İzlemeler
monitors-add-label = Ekrandaki aramayı şu adla izle
monitors-add = İzle
monitors-empty = Henüz izleme yok.
monitors-new-count = Yeni: { $count }
monitors-paused = Gizlilik modu açıkken duraklatıldı
monitors-open = Aç
monitors-opened = Son bakıştan beri yeni: { $count }
monitors-none-new = Son bakıştan beri yeni bir şey yok.
monitors-refused = Yapılmadı: { $reason }
monitors-toast = { $name }: { $count } yeni
sidebar-monitors = İzlemeler
sidebar-no-monitors = İzleme yok

## Build 9 (TASK-053): file hashes
checksum-ask = Bu sağlama toplamını bulmak için { $files } dosya okunur ({ $size }). Şimdi okunsun mu?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Ara
tui-hint = ↑↓ hareket · Tab sonraki mercek · Enter yolu yazdır · Esc çık
tui-type-to-search = Aramak için yazın
tui-searching = Aranıyor…
tui-no-matches = Eşleşme yok
tui-error = Dizinleyici yanıt vermedi: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Kataloglar
catalogues-hint = Sourcerer'ın dizinlediği her sürücü, takılı olsun ya da olmasın. Çıkarılmış bir sürücünün dosyaları bulunabilir kalır; sürücüleri ayırt etmek için bir kataloğu yeniden adlandırın ya da bir daha takmayacağınızı unutun.
catalogues-empty = Henüz hiçbir sürücü dizinlenmedi.
catalogues-online = Takılı
catalogues-offline = Takılı değil
catalogues-name = Ad
catalogues-rename = Yeniden adlandır
catalogues-mount = Bağlama noktası
catalogues-last-seen = Son görülme
catalogues-holds = İçerik
catalogues-totals = Dosyalar: { $files } · { $size }
catalogues-forget = Unut…
catalogues-forget-plugged-in = Takılı bir sürücü unutulamaz.
catalogues-forget-confirm = “{ $name }” unutulsun mu? Dosyaları Sourcerer'ın dizininden çıkar (dosyalar: { $files }, { $size }); sürücüdeki dosyalara dokunulmaz. Yeniden takılırsa baştan dizinlenir.
catalogues-forgotten = “{ $name }” unutuldu (dosyalar: { $files }).
catalogues-failed = Kataloglar değiştirilemedi: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Erişilebilirlik
a11y-hint = Anlam taşıyan renkler seçtiğiniz moda göre yeniden boyanır; her anlamın ayrıca bir sözcüğü ya da işareti vardır.
a11y-color-vision = Renk görme
a11y-color-vision-none = Standart
a11y-color-vision-red-green = Kırmızı-yeşil
a11y-color-vision-blue-yellow = Mavi-sarı
a11y-color-vision-mono = Tek renkli
a11y-contrast = Kontrast
a11y-contrast-system = Sistemi izle
a11y-contrast-normal = Normal
a11y-contrast-high = Yüksek
a11y-motion = Hareket
a11y-motion-system = Sistemi izle
a11y-motion-on = Azaltılmış
a11y-motion-off = Tam
a11y-text-size = Metin boyutu

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Aynı ev ağındaki diğer PC'lerinizin bu PC'nin dizininde arama yapmasına izin verin. Dosya ve klasörlerin adlarını, nerede olduklarını, boyutlarını ve tarihlerini görürler, bir dosyanın içini asla görmezler. Yalnızca belirteci olan, özel ağ adresindeki bir PC girebilir. Siz açana kadar hiçbir şey dinlemez ve ağda hiçbir şey duyurulmaz.
lan-enable = Diğer PC'lerin bunda arama yapmasına izin ver
lan-listening = { $address } dinleniyor.
lan-not-listening = Dinlemiyor: { $error }
lan-off = Kapalı: hiçbir şey dinlemiyor.
lan-started = Diğer PC'ler artık bunda arama yapabilir.
lan-fingerprint = Bu PC'nin sertifikası (diğer PC ilk bağlandığında aynısını gösterir):
lan-token-section = Belirteç
lan-token-once = Belirteç, yalnızca bu kez gösteriliyor. Diğer PC'ye kopyalayın:
lan-token-copy = Belirteci kopyala
lan-token-copied = Belirteç kopyalandı.
lan-token-kept = Bir belirteç ayarlı. Yalnızca oluşturulduğunda gösterilir: yeniden gerekirse yenisini oluşturun (eskisi o zaman çalışmaz).
lan-token-none = Bunu ilk açtığınızda bir belirteç oluşturulur.
lan-token-made = Yeni belirteç oluşturuldu; eskisi artık çalışmıyor.
lan-failed = Başarısız: { $error }
lan-remotes-intro = Bu PC'nin bağlandığı PC'ler ve her birinin ilk seferde gösterdiği sertifika. Yeni bir sertifika oluşturan bir PC'ye baştan bağlanmak için onu unutun.
lan-remotes-none = Henüz yok. Araçlar › Başka bir Sourcerer'a bağlan… birine bağlanır.
lan-remotes-forget = Unut
lan-remotes-forget-named = { $name } adlı PC'yi unut
lan-remotes-searched = şu an aranıyor
connect-title = Başka bir Sourcerer'a bağlan
connect-address = Adres:
connect-token = Belirteç:
connect-hint = Diğer PC'nin ev ağınızdaki adresi, örneğin 192.168.1.20 (7437 değilse :port ekleyin), ve onun Seçenekler › Başka bir PC'den ara bölümünde gösterilen belirteç. Daha önce bağlandığınız bir PC için belirteci boş bırakın.
connect-go = Bağlan
connect-trust-question = Bu sertifika yanıt verdi. O PC'deki Seçenekler › Başka bir PC'den ara bölümündekiyle karşılaştırın ve yalnızca aynıysa bağlanın:
connect-trust = Aynılar: bağlan
connect-connected = Artık { $name } aranıyor.
connect-error-address = Bu bir adres değil.
connect-error-unreachable = Ulaşılamadı: { $error }
connect-error-changed = Son bağlantınızdan beri sertifikası değişti. O PC yenisini oluşturduysa onu Seçenekler › Diğer PC'ler içinde unutun, sonra yeniden bağlanın.
connect-error-token = Belirteç reddedildi.
connect-error-tries = Çok fazla yanlış belirteç: bir dakika sonra yeniden deneyin.
connect-error-not-connected = Başka bir PC'ye bağlı değil.
connect-error-refused = Reddetti: { $error }
results-remote-badge = { $name } üzerinde
results-remote-badge-title = Başka bir PC'de bulundu: burada değil, o PC'de açılır
remote-open-there = { $name }, { $pc } üzerinde: onu o PC'de açın.
