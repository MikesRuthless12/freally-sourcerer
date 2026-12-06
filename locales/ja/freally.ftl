# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = ひとつの検索で、あらゆるソースを、あらゆるOSで。
window-title = Freally Sourcerer
search-placeholder = 検索…
about-version = バージョン { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = 準備完了
status-indexed = インデックス済み（{ $count } 件）
status-indexing = インデックス作成中… { $done }/{ $total }
status-paused = 一時停止中
status-error = エラー
status-result-count-one = { $count } 件の結果
status-result-count-many = { $count } 件の結果
status-selection = · { $count } 件選択中
status-selection-size = 選択中: { $size }
status-query-timing = クエリ: { $ms } ミリ秒
status-endpoint-local = ローカルDB
status-endpoint-remote = { $name } を検索中

menu-file = ファイル
menu-edit = 編集
menu-view = 表示
menu-search = 検索
menu-bookmarks = ブックマーク
menu-tools = ツール
menu-help = ヘルプ

theme-system = システム
theme-light = ライト
theme-dark = ダーク

lens-filename = ファイル名
lens-content = コンテンツ
lens-audio = オーディオ
lens-similarity = 類似度
lens-similarity-section = もしかしてこれ

parse-error-empty = クエリを入力して開始します。
parse-error-unknown = この付近に認識できない構文があります。

action-open = 開く
action-reveal = フォルダー内に表示
action-copy-path = パスをコピー
action-copy-name = 名前をコピー
action-delete = 削除

quick-filter-audio = オーディオ
quick-filter-video = ビデオ
quick-filter-image = 画像
quick-filter-document = ドキュメント
quick-filter-executable = 実行ファイル
quick-filter-archive = アーカイブ

wizard-title = Freally Sourcerer へようこそ
wizard-step-roots = インデックス対象を選択
wizard-step-hotkey = グローバルホットキーを選択
wizard-step-locale = 言語を選択
wizard-step-theme = テーマを選択
wizard-finish = 完了

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = オプション
settings-search-placeholder = オプションを検索…
settings-restore-defaults = 既定値に戻す
settings-ok = OK
settings-cancel = キャンセル
settings-apply = 適用

# Tree nav groups (PRD §8.1.1).
settings-group-general = 全般
settings-group-indexes = インデックス
settings-group-lenses = レンズ
settings-group-network = ネットワーク

# Tree nav leaves.
settings-node-ui = UI
settings-node-home = ホーム
settings-node-search = 検索
settings-node-results = 結果
settings-node-view = 表示
settings-node-context-menu = コンテキストメニュー
settings-node-fonts-colors = フォントと色
settings-node-keyboard = キーボード
settings-node-history = 履歴
settings-node-indexes-top = （最上位）
settings-node-volumes = ボリューム
settings-node-folders = フォルダー
settings-node-file-lists = ファイルリスト
settings-node-exclude = 除外
settings-node-https-server = 別のPCから検索
settings-node-etp-api = ほかのPC
settings-node-privacy = プライバシーと更新
settings-node-logs = ログとデバッグ
settings-node-backup = バックアップ・エクスポート・リセット
settings-node-locale = ロケール
settings-node-about = バージョン情報

# §8.2 General → UI.
settings-ui-theme = テーマ
settings-ui-run-bg = バックグラウンドで実行
settings-ui-run-bg-hint = ウィンドウを閉じても Sourcerer は通知領域で動き続けます（戻るには通知領域のアイコンが必要です）。ファイル › 終了 で終了します。
settings-ui-show-tray = トレイ／メニューバーアイコンを表示
settings-ui-single-click-tray = トレイ／メニューバーをシングルクリック
settings-ui-new-window-from-tray = トレイアイコンから新しいウィンドウを開く
tray-show = Freally Sourcerer を表示
settings-ui-new-window-on-launch = Freally Sourcerer の起動時に新しいウィンドウを開く
settings-ui-search-as-you-type = 入力に合わせて検索
settings-ui-select-on-mouse-click = マウスクリックで検索文字列を選択
settings-ui-focus-on-activate = アクティブ化時に検索にフォーカス
settings-ui-full-row-select = 行全体を選択
settings-ui-single-click-open = シングルクリックで開く
settings-ui-underline-titles = アイコンのタイトルに下線を表示
settings-ui-row-density = 結果の表示密度
settings-ui-row-density-compact = コンパクト（32 px）
settings-ui-row-density-comfortable = ゆったり（44 px）
settings-ui-show-timing-badges = レンズごとに処理時間バッジを表示
settings-ui-anim-crossfade = テーマ切り替え時にクロスフェードアニメーション

# §8.3 General → Home.
settings-home-match-case = 大文字と小文字を区別
settings-home-match-whole-word = 単語全体に一致
settings-home-match-path = パスに一致
settings-home-match-diacritics = ダイアクリティカルマークを区別
settings-home-match-regex = 正規表現に一致
settings-home-search = 検索（既定のカスタムクエリ）
settings-home-filter = フィルター
settings-home-sort = 並べ替え
settings-home-view = 表示
settings-home-index = インデックス
settings-home-default-lens-visibility = レンズの既定の表示状態
settings-home-default-lens-result-limits = レンズの既定の結果上限

# §8.4 General → Search.
settings-search-fast-ascii = 高速 ASCII 検索
settings-search-mp-sep = 検索語にパス区切り文字が含まれる場合はパスに一致
settings-search-mw-fn = ワイルドカード使用時はファイル名全体に一致
settings-search-lit-ops = 演算子をリテラルとして許可
settings-search-paren = 丸括弧によるグループ化を許可
settings-search-env = 環境変数を展開
settings-search-fwd-slash = スラッシュをバックスラッシュに置換
settings-search-precedence = 演算子の優先順位
settings-search-strict-everything = 厳格な Everything 構文モード
settings-search-auto-regex = 正規表現を自動検出
settings-search-mod-comp = 修飾子の補完
settings-search-parse-tree = ホバー時に構文ツリーを表示

# §8.5 General → Results.
settings-results-hide-empty = 検索が空のときは結果を非表示
settings-results-clear-on-search = 検索時に選択を解除
settings-results-close-on-execute = 実行時にウィンドウを閉じる
settings-results-dbl-path = パス列のダブルクリックでパスを開く
settings-results-auto-scroll = ビューを自動的にスクロール
settings-results-dquote-copy = ダブルクォートでパスとしてコピー
settings-results-no-ext-rename = 名前の変更時に拡張子を選択しない
settings-results-sort-date-desc = 日付は最初に降順で並べ替え
settings-results-sort-size-desc = サイズは最初に降順で並べ替え
settings-results-list-focus = 結果リストのフォーカス
settings-results-icon-prio = アイコン読み込みの優先度
settings-results-thumb-prio = サムネイル読み込みの優先度
settings-results-ext-prio = 拡張情報読み込みの優先度
settings-results-group-by-lens = 結果をレンズごとにグループ化
settings-results-snippet-inline = スニペットのプレビューをインライン表示

# §8.6 General → View.
settings-view-double-buffer = ダブルバッファリング
settings-view-alt-rows = 行の色を交互に表示
settings-view-row-mouseover = 行のマウスオーバーを表示
settings-view-highlight-terms = 検索語をハイライト表示
settings-view-status-show-selected = ステータスバーに選択項目を表示
settings-view-rc-with-sel = 結果件数と選択件数を併せて表示
settings-view-status-show-size = ステータスバーにサイズを表示
settings-view-tooltips = ツールチップを表示
settings-view-update-on-scroll = スクロール後すぐに表示を更新
settings-view-size-format = サイズの表示形式
settings-view-selection-rect = 選択矩形
settings-view-audio-badges = オーディオ行に LUFS／コーデック／長さのバッジを表示
settings-view-similarity-score = 類似度行に類似度スコアを表示
settings-view-preview-pane = プレビューペイン
settings-view-hover-preview = ホバーでプレビューを表示
settings-view-hover-delay = ホバープレビューが開くまで
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } 秒
settings-view-hover-sound = ホバープレビューで音声を再生

# §8.7 General → Context Menu.
settings-context-menu-visibility = 表示状態
settings-context-menu-show = 表示
settings-context-menu-shift = Shift キー押下時のみ表示
settings-context-menu-hide = 非表示
settings-context-menu-command = コマンドマクロ
settings-context-menu-open-folders = 開く（フォルダー）
settings-context-menu-open-files = 開く（ファイル）
settings-context-menu-open-path = パスを開く
settings-context-menu-explore = エクスプローラーで開く
settings-context-menu-explore-path = パスをエクスプローラーで開く
settings-context-menu-copy-name = 名前をクリップボードにコピー
settings-context-menu-copy-path = パスをクリップボードにコピー
settings-context-menu-copy-full-name = フルネームをクリップボードにコピー
settings-context-menu-reveal = Freally Sourcerer で表示
settings-context-menu-send-to = Freally Sourcerer に送る（パス）

# §8.8 General → Fonts & Colors.
settings-fc-font = フォント
settings-fc-size = サイズ
settings-fc-state-normal = 通常
settings-fc-state-highlighted = ハイライト
settings-fc-state-current-sort = 現在の並べ替え
settings-fc-state-current-sort-h = 現在の並べ替え（ハイライト）
settings-fc-state-selected = 選択中
settings-fc-state-selected-h = 選択中（ハイライト）
settings-fc-state-inactive-selected = 非アクティブな選択
settings-fc-state-inactive-selected-h = 非アクティブな選択（ハイライト）
settings-fc-foreground = 前景色
settings-fc-background = 背景色
settings-fc-bold = 太字
settings-fc-italic = 斜体
settings-fc-default = 既定
settings-fc-per-lens-accent = レンズごとのアクセント
settings-fc-theme-inherit = テーマ切り替え時にカスタム色を自動反転

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = グローバルホットキー
settings-keyboard-hotkey-unavailable = { $chord } は使用できません。別のプログラムまたはシステムがすでに使用しています。
settings-keyboard-new-window = 新しいウィンドウのホットキー
settings-keyboard-show-window = ウィンドウ表示のホットキー
settings-keyboard-toggle-window = ウィンドウ切り替えのホットキー
settings-keyboard-show-commands = 次を含むコマンドを表示
settings-keyboard-add-chord = + コードを追加
settings-keyboard-remove-chord = 削除

# §8.10 History.
settings-history-search-enable = 検索履歴を有効化
settings-history-search-keep = 検索履歴を { $days } 日間保持
settings-history-run-enable = 実行履歴を有効化
settings-history-run-keep = 実行履歴を { $days } 日間保持
settings-history-clear-now = 今すぐ消去
settings-history-privacy-mode = プライバシーモード
settings-history-per-lens = レンズごとの履歴

# §8.11 Indexes (top-level).
settings-ix-database-location = データベースの場所
settings-ix-multiuser = マルチユーザーデータベースのファイル名
settings-ix-compress = データベースを圧縮
settings-ix-recent-changes = 最近の変更をインデックス化
settings-ix-file-size = ファイルサイズをインデックス化
settings-ix-fast-size-sort = 高速サイズ並べ替え
settings-ix-folder-size = フォルダーサイズをインデックス化
settings-ix-fast-folder-size-sort = 高速フォルダーサイズ並べ替え
settings-ix-date-created = 作成日時をインデックス化
settings-ix-fast-date-created = 高速作成日時並べ替え
settings-ix-date-modified = 更新日時をインデックス化
settings-ix-fast-date-modified = 高速更新日時並べ替え
settings-ix-date-accessed = アクセス日時をインデックス化
settings-ix-fast-date-accessed = 高速アクセス日時並べ替え
settings-ix-attributes = 属性をインデックス化
settings-ix-fast-attributes = 高速属性並べ替え
settings-ix-fast-path-sort = 高速パス並べ替え
settings-ix-fast-extension-sort = 高速拡張子並べ替え
settings-ix-force-rebuild = 強制再構築
settings-ix-compact = インデックスを最適化
settings-ix-verify = インデックスを検証
settings-ix-integrity-policy = インデックス整合性ポリシー
settings-ix-memory-budget = インデクサーのメモリ上限
settings-ix-throttle = バックグラウンドインデックス作成の制限

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = 新しい固定ボリュームを自動的に追加
settings-vol-auto-removable = 新しいリムーバブルボリュームを自動的に追加
settings-vol-detected = 検出されたボリューム
settings-vol-include = インデックスに含める
settings-vol-include-only = 次のみを含める（glob／正規表現）
settings-vol-enable-usn = USN ジャーナルを有効化
settings-vol-enable-fsevents = FSEvents ストリームを有効化
settings-vol-enable-inotify = inotify を有効化（昇格時は fanotify）
settings-vol-buffer = ジャーナルバッファサイズ（KB）
settings-vol-allocation-delta = 割り当てデルタ（KB）
settings-vol-load-recent = 起動時にジャーナルから最近の変更を読み込む
settings-vol-monitor = 変更を監視
settings-vol-recreate-journal = ジャーナルを再作成
settings-vol-reset-stream = FSEvents ストリームをリセット
settings-vol-upgrade-fanotify = fanotify にアップグレード（polkit）
settings-vol-remove = 削除

# §8.13 Indexes → Folders.
settings-folders-watched = 監視対象フォルダー
settings-folders-add = 追加…
settings-folders-rescan-now = 今すぐ再スキャン
settings-folders-rescan-all = すべて今すぐ再スキャン
settings-folders-monitor = 変更の監視を試みる
settings-folders-buffer = バッファサイズ
settings-folders-rescan-on-full = バッファが満杯になったら再スキャン

# §8.14 Indexes → File Lists.
settings-flists-add = 追加…
settings-flists-monitor = 変更を監視
settings-flists-editor = ファイルリストエディター…
settings-flists-format = ファイルリストの形式
settings-flists-format-text = テキスト（1 行に 1 パス）
settings-flists-format-json = JSON（メタデータ付き）
settings-flists-format-srcb = Freally バンドル（.srcb）

# §8.15 Indexes → Exclude.
settings-exclude-hidden = 隠しファイルとフォルダーを除外
settings-exclude-system = システムファイルとフォルダーを除外
settings-exclude-list-en = 除外リストを有効化
settings-exclude-folders = フォルダーを除外
settings-exclude-include-only-files = 次のファイルのみを含める（glob）
settings-exclude-files = ファイルを除外（glob）
settings-exclude-os-recommended = OS 推奨の除外を適用
settings-exclude-by-class = 拡張子クラスで除外

# §8.16 Lenses → Filename.
settings-lf-trigram = トライグラム事前フィルターの強度
settings-lf-suffix-mem = 接尾辞配列のメモリ上限
settings-lf-wildcard-limit = ワイルドカード展開の上限
settings-lf-regex-timeout = 正規表現のタイムアウト

# §8.17 Lenses → Content.
settings-lc-enable = コンテンツレンズを有効化
settings-lc-time-budget = ドキュメントあたりの時間上限
settings-lc-mem-ceiling = ドキュメントあたりのメモリ上限
settings-lc-snippet-len = スニペットの長さ
settings-lc-stop-words = ストップワードの言語
settings-lc-re-extract = 設定変更時に再抽出
settings-lc-verify-blobs = 読み込み時に抽出テキストブロブのチェックサムを検証

# §8.18 Lenses → Audio.
settings-la-enable = オーディオレンズを有効化
settings-la-lufs-ref = LUFS 基準規格
settings-la-peak-compute = ピークの算出方法
settings-la-silence-thresh = 無音のしきい値
settings-la-re-extract-modify = 変更イベント時に再抽出

# §8.19 Lenses → Similarity.
settings-ls-enable = 類似度レンズを有効化
settings-ls-sig-size = MinHash シグネチャサイズ（k）
settings-ls-bands = LSH バンド数
settings-ls-recall = 再現率のしきい値
settings-ls-result-cap = 結果の上限

# §8.20 Lenses → Custom.
settings-custom-registry = レジストリ
settings-custom-trust = 信頼
settings-custom-refresh-hashes = ハッシュを更新

# §8.21-§8.22 Network.
settings-net-bind = 待ち受けアドレス
settings-net-port = 待ち受けポート
settings-net-token-regen = 新しいトークンを作成

# §8.23 Privacy & Updates.
settings-privacy-auto-update = 自動更新
settings-privacy-prerelease = プレリリースチャンネル
settings-privacy-network-policy = ネットワーク通信ポリシー

# §8.24 Logs & Debug.
settings-logs-level = ログレベル
settings-logs-location = ログファイルの場所
settings-logs-retention = ログの保持期間
settings-logs-debug-overlay = デバッグオーバーレイを表示
settings-logs-open-folder = ログフォルダーを開く
settings-logs-export-bundle = 診断バンドルをエクスポート

# §8.25 Backup, Export, Reset.
settings-backup-export = 設定をエクスポート
settings-backup-import = 設定をインポート
settings-backup-export-bookmarks = ブックマークバンドルをエクスポート
settings-backup-import-bookmarks = ブックマークバンドルをインポート
settings-backup-reset-all = すべての設定を既定値にリセット

# §8.26 Locale.
settings-locale-current = 現在のロケール
settings-locale-rtl-preview = RTL プレビュー
settings-locale-date-format = 日付の形式
settings-locale-number-format = 数値の形式

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = ライセンス
settings-about-credits = クレジット
settings-about-notices = オープンソースの告知

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = 初回起動ウィザード
wizard-step-of-total = ステップ { $step } / { $total }
wizard-roots-hint = Freally Sourcerer に監視させるフォルダーやボリュームを追加します。これは後で「インデックス」設定から変更できます。
wizard-browse = 参照…
wizard-roots-placeholder = …またはパスを貼り付け
wizard-roots-add = 追加
wizard-roots-remove = 削除
wizard-roots-empty = ルートはまだ設定されていません。
wizard-locale-hint = Freally Sourcerer は 18 言語に対応しています。後で切り替えられます。
wizard-theme-hint = システムは OS の外観設定に従います。
wizard-back = 戻る
wizard-next = 次へ

# Status bar polish.
statusbar-hotkey-hint = ホットキー: { $hotkey }
statusbar-cycle-theme = テーマを切り替え
statusbar-indexed-suffix = インデックス済み

# Results / lenses.
lens-expand = レンズを展開
lens-collapse = レンズを折りたたむ
lens-no-matches = このレンズに一致するものはありません。

# Preview pane.
preview-header = プレビュー
preview-loading = 読み込み中…
preview-select-file = プレビューするファイルを選択してください。
preview-unavailable = プレビューは利用できません

# Bookmarks.
bookmarks-label = ★ ブックマーク
bookmarks-empty-hint = ブックマークはまだありません。Ctrl+D で現在のクエリを保存できます。
bookmarks-organize-title = ブックマークの整理
bookmarks-organize-empty = ブックマークはまだありません。
bookmarks-rename = 名前を変更
bookmarks-close = 閉じる

# Settings tree extras.
settings-group-history = 履歴
settings-group-privacy = プライバシーと更新
settings-group-logs = ログとデバッグ
settings-group-backup = バックアップ・エクスポート・リセット
settings-tree-custom-lens = カスタム
settings-unsaved-changes = 未保存の変更

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = 閉じる
about-notices = サードパーティの通知

# Connect endpoint dialog.

# UI panel.
ui-hint = テーマ、トレイ／メニューバー統合、入力に合わせた検索、行の表示密度。voidtools-Everything と直接同等の機能に加え、(+) 印の Freally Sourcerer 独自機能を含みます。
ui-section-theme = テーマ
ui-theme-system-default = システム（既定）
ui-section-tray = トレイ／メニューバー
ui-section-search-behavior = 検索の動作
ui-section-result-rows = 結果の行
ui-single-click-system-default = システム設定（既定）
ui-single-click-always = 常にシングルクリック
ui-single-click-always-double = 常にダブルクリック
ui-underline-always = 常に
ui-underline-on-hover = ホバー時
ui-underline-never = しない

# Home panel.
home-hint = アプリ起動時に読み込まれる既定値です。各ドロップダウンは「最後の値を使用」のままにすることも、固定値を指定することもできます。レンズの表示状態／結果上限は Freally Sourcerer 独自の機能です (+)。
home-section-match = 一致の既定値
home-section-search-sort = 検索と並べ替えの既定値
home-search-placeholder = 既定では空
home-section-index = インデックスのソース
home-file-list-path = ファイルリストのパス
home-https-endpoint = HTTPS API エンドポイント URL
home-endpoint-token = トークン（フィンガープリントを表示）

# Backup panel.
backup-section-settings = 設定 (+)
backup-section-bookmarks = ブックマーク＋カスタム抽出ツール (+)
backup-section-reset = リセット
backup-toast-exported = 設定を { $path } にエクスポートしました
backup-toast-export-failed = エクスポートに失敗しました: { $error }
backup-toast-imported = 設定をインポートしました
backup-toast-import-failed = インポートに失敗しました: { $error }
backup-toast-bookmarks-exported = ブックマークをエクスポートしました
backup-toast-bookmarks-export-failed = ブックマークのエクスポートに失敗しました: { $error }
backup-toast-bookmarks-imported = ブックマークをインポートしました
backup-toast-bookmarks-import-failed = ブックマークのインポートに失敗しました: { $error }
backup-confirm-reset = すべての設定を既定値にリセットしますか？この操作は取り消せません（ダイアログは開いたままになります）。
backup-confirm-import-commands = この設定ファイルには、お使いのコンピューター上でプログラムを実行できるカスタムコマンドが含まれています: { $programs }。取り込みますか？
backup-toast-reset = すべての設定をリセットしました

# Keyboard panel.
keyboard-section-global = グローバルホットキー
keyboard-placeholder-example = Super+Space
keyboard-section-commands = コマンド
keyboard-placeholder-command = コマンド ID（例: file.export_results）
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = 検索履歴
history-section-run = 実行履歴
history-section-privacy = プライバシー (+)
history-record-filename = ファイル名レンズの履歴を記録
history-record-content = コンテンツレンズの履歴を記録
history-record-audio = オーディオレンズの履歴を記録
history-record-similarity = 類似度レンズの履歴を記録

# Locale panel.
locale-section-language = 言語 (+)
locale-section-time-date = 時刻／日付 (+)
locale-date-os = OS の既定
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = カスタム
locale-date-custom-format = カスタム形式
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = 数値 (+)
locale-number-os = OS の既定
locale-number-custom = カスタム
locale-thousands-sep = 桁区切り文字
locale-decimal-sep = 小数点記号

# Folders panel.
folders-hint = 既定のボリュームに加えて監視する追加のフォルダーです。
folders-list-title = 監視対象フォルダー
folders-empty = フォルダーはまだ追加されていません。
folders-remove = 削除
folders-section-title-dynamic = { $path } の設定
folders-section-schedule = 再スキャンのスケジュール
folders-schedule-daily = 毎日 HH:MM に
folders-schedule-hours = N 時間ごと
folders-schedule-minutes = N 分ごと
folders-minutes = 分
folders-network-note = 別のマシン上のフォルダーです。このPCが読める変更ジャーナルがないため、監視はせず、スケジュールに従って再スキャンします（変更しない限り30分ごと）。
folders-schedule-never = しない
folders-hour = 時
folders-minute = 分
folders-hours = 時間
folders-id-label = フォルダー ID（読み取り専用）
folders-select-prompt = 設定するフォルダーを選択してください。
folders-section-extras = Freally Sourcerer 独自機能 (+)
folders-extras-note = スリープからの復帰時の再スキャンは、このビルドでは既定で有効です。このトグルは Phase 13 の調整でフォルダーレベルのコントロールに加わります。

# Volumes panel.
volumes-hint = voidtools-Everything の NTFS／ReFS パネルに相当するクロスプラットフォーム機能です。NTFS／ReFS／exFAT／FAT32（Win）、APFS／HFS+（macOS）、ext4／Btrfs／ZFS／XFS／F2FS（Linux）を自動検出します。
volumes-section-auto-include = 自動追加
volumes-list-title = 検出されたボリューム
volumes-detecting = 検出中…
volumes-empty = ボリュームは検出されませんでした。
volumes-select-prompt = 設定するボリュームを選択してください。

# About panel polish.
about-section-version = バージョン (+)
about-section-license = ライセンス (+)
about-license-text = GNU AGPL バージョン 3 のフリーソフトウェアです。商用ライセンスはご要望に応じて提供します。
about-license-spdx = SPDX: { $spdx }
about-section-credits = クレジット (+)
about-credits-inspired = voidtools の Everything に着想を得ています。
about-credits-voidtools = voidtools.com
about-credits-repo = プロジェクトリポジトリ

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Freally Sourcerer を操作するためのコマンドが含まれます。
menu-file-new-window = 新しい検索ウィンドウ
menu-file-open-list = ファイルリストを開く…
menu-file-close-list = ファイルリストを閉じる
menu-file-close = 閉じる
menu-file-export-results = 結果をエクスポート…
menu-file-exit = 終了

# Edit menu.
menu-edit-hint = 検索結果を編集するためのコマンドが含まれます。
menu-edit-cut = 切り取り
menu-edit-copy = コピー
menu-edit-paste = 貼り付け
menu-edit-copy-to-folder = フォルダーにコピー…
menu-edit-move-to-folder = フォルダーに移動…
menu-edit-select-all = すべて選択
menu-edit-invert-selection = 選択を反転
menu-edit-delete = 削除…
menu-edit-select-dupes = 重複を選択
menu-edit-keep-oldest = 最も古いものを残す
menu-edit-keep-newest = 最も新しいものを残す
menu-edit-keep-shortest = パスが最も短いものを残す
delete-confirm-bin-one = このファイルをごみ箱に移動しますか?
delete-confirm-bin-many = これらの { $count } 個のファイルをごみ箱に移動しますか?
delete-confirm-trash-one = このファイルをゴミ箱に移動しますか?
delete-confirm-trash-many = これらの { $count } 個のファイルをゴミ箱に移動しますか?
menu-edit-advanced = 詳細
menu-edit-copy-full-name = フルネームをコピー
menu-edit-copy-path = パスをコピー
menu-edit-copy-filename = ファイル名をコピー
menu-edit-copy-as-json = JSON としてコピー
menu-edit-copy-with-metadata = メタデータ付きでコピー

# View menu.
menu-view-hint = 表示を操作するためのコマンドが含まれます。
menu-view-filters = フィルター
menu-view-preview = プレビュー
menu-view-status-bar = ステータスバー
menu-view-thumbs-xl = 特大サムネイル
menu-view-thumbs-l = 大サムネイル
menu-view-thumbs-m = 中サムネイル
menu-view-details = 詳細
menu-view-window-size = ウィンドウサイズ
menu-view-window-size-hint = ウィンドウのサイズを調整するためのコマンドが含まれます。
menu-view-window-small = 小
menu-view-window-medium = 中
menu-view-window-large = 大
menu-view-window-auto = 自動調整
menu-view-zoom = ズーム
menu-view-zoom-hint = フォントとアイコンのサイズを調整するためのコマンドが含まれます。
menu-view-zoom-in = 拡大
menu-view-zoom-out = 縮小
menu-view-zoom-reset = リセット
menu-view-sort-by = 並べ替え
menu-view-sort-by-hint = 結果リストを並べ替えるためのコマンドが含まれます。
menu-view-sort-name = 名前
menu-view-sort-path = パス
menu-view-sort-size = サイズ
menu-view-sort-ext = 拡張子
menu-view-sort-type = 種類
menu-view-sort-modified = 更新日時
menu-view-sort-attributes = 属性
menu-view-sort-run-count = 実行回数
menu-view-sort-run-date = 実行日時
menu-view-sort-length = 長さ
menu-view-sort-similarity = 類似度スコア
menu-view-sort-asc = 昇順
menu-view-sort-desc = 降順
menu-view-go-to = 移動
menu-view-refresh = 更新
menu-view-theme = テーマ
menu-view-theme-hint = システム・ライト・ダークのテーマを切り替えます。
menu-view-lenses = レンズ
menu-view-lenses-hint = 結果リスト内の各レンズの表示を切り替えます。
menu-view-on-top = 最前面
menu-view-on-top-hint = このウィンドウを他のウィンドウより前面に保つためのコマンドが含まれます。
menu-view-on-top-never = しない
menu-view-on-top-always = 常に
menu-view-on-top-while-searching = 検索中

# Search menu.
menu-search-hint = 検索の切り替えが含まれます。
menu-search-match-case = 大文字と小文字を区別
menu-search-match-whole-word = 単語全体に一致
menu-search-match-path = パスに一致
menu-search-match-diacritics = ダイアクリティカルマークを区別
menu-search-enable-regex = 正規表現を有効化
menu-search-advanced = 詳細検索…
menu-search-add-to-filters = フィルターに追加…
menu-search-organize-filters = フィルターの整理…
menu-search-filter-everything = すべて
menu-search-filter-archive = 圧縮（アーカイブ）
menu-search-filter-folder = フォルダー
menu-search-filter-custom = カスタムフィルター…

# Bookmarks menu.
menu-bookmarks-hint = ブックマークを操作するためのコマンドが含まれます。
menu-bookmarks-add = ブックマークに追加
menu-bookmarks-organize = ブックマークの整理…

# Tools menu.
menu-tools-hint = ツールのコマンドが含まれます。
menu-tools-connect = 別のSourcererに接続…
menu-tools-disconnect = 別のSourcererから切断
menu-tools-file-list-editor = ファイルリストエディター…
menu-tools-index-maintenance = インデックスのメンテナンス
menu-tools-index-maintenance-hint = インデックスのメンテナンスツール。
menu-tools-verify-index = インデックスを検証…
menu-tools-compact-index = インデックスを最適化…
menu-tools-rebuild-index = インデックスを強制再構築…
menu-tools-custom-extractor = カスタム抽出ツールマネージャー…
menu-tools-custom-extractor-hint = Wasm サンドボックス化されたカスタム抽出ツールを管理します。
menu-tools-options = オプション…

# Help menu.
menu-help-hint = ヘルプのコマンドが含まれます。
menu-help-help = Freally Sourcerer ヘルプ
menu-help-search-syntax = 検索構文
menu-help-regex-syntax = 正規表現の構文
menu-help-audio-ref = オーディオ修飾子リファレンス
menu-help-similarity-ref = 類似度修飾子リファレンス
menu-help-cli-options = コマンドラインオプション
menu-help-website = Freally Sourcerer ウェブサイト
menu-help-check-updates = 更新を確認…
menu-help-sponsor = スポンサー／寄付
menu-help-about = Freally Sourcerer について…

# Result column headers (short forms used in the table header row).
column-name = 名前
column-path = パス
column-size = サイズ
column-modified = 更新日時
column-type = 種類
column-ext = 拡張子
column-sort-by = { $name } で並べ替え
column-resize = { $name } 列のサイズを変更

# Section subtitle bars used inside multiple settings panels.
section-behavior = 動作
section-rendering = レンダリング
section-status-bar = ステータスバー
section-display-format = 表示形式
section-loading-priority = 読み込みの優先度
section-compatibility = 互換性
section-storage = ストレージ
section-index-fields = インデックスフィールド
section-maintenance = メンテナンス
section-logging = ログ記録
section-tools = ツール
section-privacy = プライバシー
section-auto-update = 自動更新 (+)
section-bind = サーバー
section-lens = レンズ
section-budgets = 上限
section-other = その他
section-per-format-mode = 形式ごとのモード
section-loudness = ラウドネス
section-tuning = チューニング (+)
section-minhash-lsh = MinHash + LSH パラメーター (+)
section-top-level = 最上位
section-file-globs = ファイルの glob
section-file-list-settings = 選択したファイルリストの設定
section-editor-format = エディター＋形式 (E + +)
section-api-server = 接続したPC
section-freally-extras = Freally Sourcerer 独自機能 (+)
section-freally-additions = Freally Sourcerer 追加機能 (+)
section-freally-extensions = Freally Sourcerer 拡張機能 (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = 最後の値を使用
opt-use-last-value-default = 最後の値を使用（既定）
opt-low = 低
opt-normal-default = 標準（既定）
opt-high = 高
opt-disabled = 無効
opt-off = オフ
opt-on-battery = バッテリー駆動時
opt-always = 常に
opt-clamp-default = クランプ（既定）
opt-wrap = ラップ
opt-none = なし
opt-strict-refuse = 厳格（破損時はクエリを拒否）
opt-lenient-warn = 寛容（警告するがクエリは実行）
opt-system-default = システム既定
opt-drag-select = ドラッグ選択
opt-auto-binary = 自動（2 進）
opt-auto-decimal = 自動（10 進）

# Unit suffixes shown next to number inputs.
unit-days = 日
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = 先読み
opt-lazy-default = 遅延（既定）
opt-on = オン
opt-on-default = オン（既定）
opt-all = すべて
opt-weekly = 毎週
opt-monthly = 毎月
opt-name-asc = 名前 昇順
opt-name-desc = 名前 降順
opt-size-asc = サイズ 昇順
opt-size-desc = サイズ 降順
opt-modified-asc = 更新日時 昇順
opt-modified-desc = 更新日時 降順
opt-compact = コンパクト
opt-comfortable = ゆったり
opt-details = 詳細
opt-thumbnails = サムネイル
opt-local-db-default = ローカルデータベース（既定）
opt-file-list = ファイルリスト
opt-https-endpoint = HTTPS API エンドポイント
opt-right-default = 右（既定）
opt-bottom = 下
opt-or-and-default = OR > AND（既定）
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128（既定）
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = トゥルーピーク（4× オーバーサンプリング、既定）
opt-sample-peak = サンプルピーク
opt-auto-per-doc = 自動（ドキュメントごと）
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info（既定）
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } 件のコピー · { $bytes }
dupe-group-same-contents = 内容が同じ · { $size }
status-comparing-contents = 内容を比較中: { $total } 件中 { $done } 件
status-file-list = ファイルリスト: { $name }
status-file-list-truncated = 先頭 5,000 件を表示しています
refine-label = 結果内
refine-input-label = 現在の結果を絞り込む
refine-placeholder = 入力して絞り込み、Enter で追加
refine-count = { $total } 件中 { $shown } 件
refine-remove-chip = 絞り込み { $term } を削除
refine-clear = クリア
refine-close = 絞り込みバーを閉じる
menu-search-within-results = 結果内を検索
ctx-menu-label = 結果の操作
ctx-open = 開く
ctx-reveal = ファイルマネージャーで表示
ctx-view-hits = 一致箇所を文脈で表示
ctx-open-with = アプリケーションから開く
ctx-open-with-none = 登録されたアプリケーションがありません
ctx-loading = 読み込み中…
ctx-copy-contents = 内容をコピー
ctx-copy-as-file = ファイルとしてコピー
ctx-copy-path-list = パス一覧をコピー
ctx-quote-lines = 1 行に 1 件
ctx-quote-quoted = 引用符付き
ctx-quote-space = スペース区切り
ctx-quote-escaped = シェル用にエスケープ
ctx-terminal-here = ここでターミナルを開く
ctx-delete = 削除…
verb-failed = { $verb } に失敗しました: { $error }
hitviewer-title = { $name } の一致箇所
hitviewer-no-matches = 一致なし
hitviewer-match-position = { $total } 件中 { $current } 件目
hitviewer-prev = 前へ
hitviewer-next = 次へ
hitviewer-loading = 抽出中…
hitviewer-extractor = { $id } により抽出
hitviewer-truncated = 表示のため文書を切り詰めました
hitviewer-keys = F3 次へ · Shift+F3 前へ · Esc 閉じる
close = 閉じる
toast-dismiss = 閉じる
toast-file-list-opened = { $name } を開きました — { $count } 件
toast-file-list-open-failed = ファイルリストを開けませんでした: { $error }
toast-export-done = { $written } 件の結果を { $format } として書き出しました
toast-export-lossy = { $total } 件中 { $written } 件の結果を { $format } として書き出しました
toast-export-failed = 書き出しに失敗しました: { $error }
toast-search-failed = 検索に失敗しました: { $error }
toast-new-window-failed = 新しい検索ウィンドウを開けませんでした: { $error }
toast-settings-save-failed = 設定を保存できませんでした: { $error }
toast-settings-reset-failed = 既定値に戻せませんでした: { $error }
toast-index-root-failed = { $path } をインデックスに追加できませんでした: { $error }
report-button = 報告
report-unavailable = 報告ページを開けませんでした。
report-crashed = 前回、Freally Sourcerer が予期せず終了しました。
report-dismiss = 閉じる
settings-privacy-reports = バグレポートは、Freally Sourcerer でエラーやクラッシュが起きたときにだけ表示されます。「報告」を押すと、ブラウザーで freallyproducts.com のレポートページが開き、レポートに含まれる内容がそのまま表示されます。含まれるのは、アプリ内でエラーが起きた場所、アプリのバージョン、OS で、ファイルのパスはファイル名だけに短縮されます。そのページでご自身が送信しない限り、何も送信されません。
logs-crash-drills = クラッシュレポートの動作確認
logs-simulate-crash = クラッシュレポートをシミュレート
logs-force-crash = テスト用にクラッシュさせて終了
updates-check-now = 今すぐ更新を確認
updates-checking = 確認中…
updates-last-checked = 最終確認
updates-never-checked = 未確認
updates-current = 最新リリース ({ $current }) を使用中です。
updates-available = バージョン { $version } が利用できます。現在は { $current } です。
updates-confirm-title = 更新をインストール
updates-confirm-body = Freally Sourcerer { $version } が利用できます。\n\n現在は { $current } です。Freally Sourcerer を閉じて新しいバージョンを今すぐインストールしますか？
updates-confirm-yes = はい、インストールします
updates-confirm-no = 後で
updates-installing = { $version } をダウンロードしてインストールしています… Freally Sourcerer は終了します。
updates-failed = 更新に失敗しました: { $error }
updates-notes-heading = 変更点
toast-copied-paths = { $count } 件のパスをコピーしました
toast-copied-contents = { $name } の内容をコピーしました
toast-copied-files = { $count } 件のファイルをコピーしました
settings-node-custom-commands = カスタムコマンド
settings-custom-commands-hint = ここで追加したコマンドは結果の右クリックメニューに表示されます。引数では { "{" }path{ "}" }、{ "{" }dir{ "}" }、{ "{" }name{ "}" }、{ "{" }stem{ "}" }、{ "{" }ext{ "}" } を使えます。
settings-custom-commands-empty = カスタムコマンドはまだありません。
settings-custom-commands-unnamed = 名称未設定のコマンド
settings-custom-commands-name = 名前
settings-custom-commands-program = プログラム
settings-custom-commands-args = 引数
settings-custom-commands-extensions = 対象の拡張子
settings-custom-commands-add = コマンドを追加
did-you-mean-label = もしかして
menu-search-match-phonetic = CJK 読みで一致

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = インデックスの状態…
health-title = インデックスの状態
health-loading = インデックスの状態を読み込み中…
health-all-good = 監視中のすべての場所は最新です。
health-no-watched-roots = まだインデックス対象のフォルダーがありません。
health-col-volume = 場所
health-col-status = 状態
health-col-lag = 遅延
health-col-last-event = 最終変更
health-col-applied = 適用
health-col-dropped = 破棄
health-col-queue = キュー
health-status-live = ライブ
health-status-scan-only = スキャンのみ
health-lag-value = { $last } ms（最大 { $max } ms）
health-no-events-yet = 変更はまだありません
health-never = なし
health-ago = { $secs } 秒前
health-legend = 遅延は、ディスク上の変更が結果に現れるまでの時間です。「適用」はインデックスされたイベント数で、括弧内は統合されたイベント数です。
health-extraction-untracked = コンテンツ抽出の滞留はまだ計測していません。
health-extraction-backlog = コンテンツ抽出の滞留: { $count }
health-fix-rebuild = インデックスを再構築
health-advice-journal-stream-reset = OS が { $root } の変更ストリームを破棄しました。その間の変更はインデックスにありません。再構築すると復元されます。
health-advice-events-dropped = { $root } の変更 { $count } 件がインデックス処理に追いつかず破棄されました。再構築すると復元されます。
health-advice-not-monitoring = { $root } の変更は追跡されていないため、結果はフォルダーを再スキャンしたときにのみ更新されます。
health-advice-high-lag = { $root } の変更が結果に現れるまで最大 { $count } ms かかっています。
health-advice-queue-saturated = { $root } の変更キューがほぼ満杯です（{ $count } 件待機）。変更が破棄され始める可能性があります。

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = オフライン — { $name }
results-similarity-score = 類似度 { $score }
results-offline-badge-title = このファイルがあるドライブは接続されていません。この項目は Freally Sourcerer が保持しているそのデバイスのカタログによるものです。

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = 元に戻す
menu-edit-redo = やり直す
menu-edit-bulk-rename = 名前を変更…
rename-title = 選択した { $count } 件の名前を変更
rename-find = 検索
rename-replace = 置換後
rename-use-regex = 正規表現
rename-ignore-case = 大文字と小文字を区別しない
rename-part = 適用対象
rename-part-stem = 拡張子を除く名前
rename-part-full = ファイル名全体
rename-case = 大文字・小文字
rename-case-none = 変更しない
rename-case-lower = 小文字
rename-case-upper = 大文字
rename-case-title = 各単語の先頭を大文字
rename-counter-start = 連番の開始
rename-hint = { "{" }n{ "}" } で連番、{ "{" }n:03{ "}" } で桁揃えします。正規表現では $1 でキャプチャを挿入できます。
rename-col-before = 変更前
rename-col-after = 変更後
rename-col-status = 状態
rename-status-ok = 変更されます
rename-status-unchanged = 変更なし
rename-status-invalid = 無効な名前
rename-status-collision = 2 つのファイルが同じ名前になります
rename-status-exists = 同名のファイルが既にあります
rename-invalid-empty = 名前が空になります
rename-invalid-path-separator = 名前にフォルダー区切り文字は使えません
rename-invalid-dot-name = 名前を . や .. にはできません
rename-invalid-forbidden-character = 使用できない文字が含まれています
rename-invalid-reserved-name = OS が予約している名前です
rename-invalid-bad-pattern = 検索パターンが正しくありません
rename-summary = { $count } 件のファイル名を変更します。
rename-blocked = 強調された行を修正してください。それまで何も変更されません。
rename-apply = 名前を変更
rename-toast-done = { $count } 件の名前を変更しました
rename-nothing-selected = 先に結果を選択してください。
ops-toast-undone = 元に戻しました — { $count } 件を復元
ops-toast-redone = やり直しました — { $count } 件を再度変更
about-portable-on = ポータブルモードが有効です
about-portable-hint = インデックス、設定、ブックマークはこのフォルダーに保存されます。このコンピューターには何も書き込まれません。
settings-results-natural-sort = 自然順ソート（file10 より file2 が先）
menu-search-ignore-punctuation = 句読点を無視
menu-search-ignore-whitespace = 空白を無視
regex-builder-title = 正規表現ビルダー
regex-builder-placeholder = パターンを入力（例: ^report-\d+）
regex-builder-match-count = 表示中の { $total } 件のうち { $matched } 件が一致
regex-builder-no-results = 先に検索してください。ビルダーは画面上の名前でパターンを試します。
regex-builder-cheatsheet = チートシート
regex-builder-flavor-note = Rust の構文です。後方参照と先読み・後読みは使えません（検索エンジンが対応していません）。
regex-builder-use = このパターンを使う
regex-cheat-any = 任意の 1 文字
regex-cheat-classes = 数字、単語構成文字、空白
regex-cheat-set = 集合のいずれか、または集合以外
regex-cheat-repeat = 0 回以上、1 回以上、省略可
regex-cheat-count = ちょうど、以上、または範囲
regex-cheat-anchor = 名前の先頭と末尾
regex-cheat-alt = どちらか一方
regex-cheat-inline-flag = ここ以降は大文字小文字を無視
regex-cheat-noncapturing = キャプチャせずにグループ化
regex-cheat-escape = 特殊文字をエスケープ
quicklook-title = 大きなプレビュー
quicklook-position = { $total } 件中 { $at } 件目
quicklook-hint = 矢印キーで結果を移動 · スペースまたは Esc で閉じる
quicklook-open-native = macOS のクイックルックで開く
menu-view-sidebar = サイドバー
sidebar-title = サイドバー
sidebar-bookmarks = ブックマーク
sidebar-filters = フィルター
sidebar-volumes = ボリューム
sidebar-recent = 最近の検索
sidebar-no-bookmarks = ブックマークはまだありません
sidebar-no-volumes = インデックス済みのボリュームがありません
sidebar-no-recent = まだありません
sidebar-clear-recent = 消去
menu-tools-permission-health = アクセス権の状態…
permissions-title = アクセス権の状態
permissions-all-clear = インデックス対象として指定したものはすべて読み取れました。
permissions-summary = アクセスが拒否されたため { $denied } 個のフォルダーを読み取れず、{ $other } 個は別の理由で失敗しました。その中のファイルはインデックスに含まれず、検索結果にも表示されません。
permissions-truncated = ほかに { $dropped } 件を数えましたが、一覧には含めていません。
permissions-how-to-fix = 対処方法
permissions-by-volume = 場所
permissions-group-counts = 拒否 { $denied } 件 · その他 { $other } 件
permissions-macos-granted = Freally Sourcerer にはすでにフルディスクアクセスがあります。以下のフォルダーは別の仕組みで保護されています。所有者とアクセス権を確認してください。
permissions-macos-steps = フルディスクアクセスを許可するまで、macOS はこれらのフォルダーを保護します。「プライバシーとセキュリティ」→「フルディスクアクセス」を開いて Freally Sourcerer をオンにし、Freally Sourcerer を終了して開き直してから再スキャンしてください。
permissions-macos-open-settings = フルディスクアクセスの設定を開く
permissions-macos-undetermined = フルディスクアクセスがすでに許可されているかを判定できませんでした。原因は別かもしれません。
permissions-linux-steps = お使いのユーザーではこれらのパスを読み取れません。フォルダーの所有者とモードを確認するか、アカウントが辿れる権限でファイルシステムをマウントしてください。システム全体のパスをインデックスするには、デーモンを昇格した権限で実行する必要がある場合があります。
permissions-windows-steps = Windows のアクセス規則がこのアカウントを拒否しています。フォルダーの「プロパティ」→「セキュリティ」で適用中の規則を確認するか、読み取れるユーザーでインデックスサービスを実行してください。
permissions-generic-steps = OS がこれらのパスの読み取りを拒否しました。アクセス権を確認してください。
status-paths-skipped = { $count } 個のフォルダーをスキップ
media-open-externally = システムのプレーヤーで開く
media-play-pause = 再生／一時停止
media-seek = シーク
media-loop = ループ
media-volume = 音量

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — プロパティレンズ。プロパティ名はレジストリキーから生成され、翻訳されません。
lens-property = プロパティ
settings-lp-blurb = 画像の寸法、EXIF、文書の作成者、バイナリのアーキテクチャなど、コンテナのヘッダーを検索が最初に必要としたときに読み取り、ファイルが変わるまで結果をキャッシュします。
settings-lp-enable = プロパティレンズを有効にする
settings-lp-budget = ファイルごとの抽出時間の上限
section-lp-groups = プロパティのグループ
section-lp-columns = 列
settings-lp-auto-layouts = 種類フィルターを 1 つだけ選んだときに列を自動で切り替える
section-lp-sqlite = SQLite データベース
settings-lp-sqlite-blurb = テーブル名と列名は常にインデックスされます。行の内容は、これを有効にしない限りインデックスされません — ダウンロードフォルダーのデータベースは誰かのアプリのデータです。
settings-lp-sqlite-rows = テキスト列の先頭行をインデックスする
column-add = 列を追加
column-remove = { $name } 列を削除
stats-title = 結果の統計
stats-open-hint = この結果の統計を表示
stats-loading = 集計中…
stats-failed = この結果を集計できませんでした: { $error }
stats-truncated = 最初の 200,000 件を数えました。以下の数値はすべて下限です。
stats-files = ファイル
stats-folders = フォルダー
stats-total-bytes = 合計サイズ
stats-dupe-groups = 重複グループ
stats-dupe-freed = 各グループで 1 つ残した場合に空く容量
stats-extremes = 最大・最小
stats-largest = 最大
stats-oldest = 最古
stats-newest = 最新
stats-by-kind = 種類別
stats-by-extension = 拡張子別
yes = はい
no = いいえ

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = 幅
property-height = 高さ
property-dimensions = 寸法
property-aspect-ratio = 縦横比
property-orientation = 向き
property-megapixels = メガピクセル
property-bit-depth = ビット深度
property-color-space = 色空間
property-has-alpha = 透明度あり
property-animated = アニメーション
property-frame-count = フレーム数
property-progressive = プログレッシブ
property-icc-profile = ICC プロファイル
property-date-taken = 撮影日時
property-camera-make = カメラのメーカー
property-camera-model = カメラのモデル
property-iso = ISO
property-aperture = 絞り値
property-focal-length = 焦点距離
property-flash = フラッシュ
property-has-gps = GPS あり
property-video-codec = ビデオ コーデック
property-container = コンテナー
property-duration = 再生時間
property-resolution = 解像度
property-framerate = フレーム レート
property-video-bitrate = ビデオのビットレート
property-audio-tracks = 音声トラック
property-subtitle-tracks = 字幕トラック
property-author = 作成者
property-title = タイトル
property-subject = 件名
property-keywords = キーワード
property-page-count = ページ数
property-word-count = 単語数
property-created-with = 作成アプリ
property-binary-type = バイナリの種類
property-product-name = 製品名
property-company = 会社名
property-file-version = ファイル バージョン
property-product-version = 製品バージョン
property-signature = 署名
property-publisher = 発行元
property-package-name = パッケージ名
property-package-version = パッケージのバージョン
property-package-arch = パッケージのアーキテクチャ
property-package-vendor = パッケージのベンダー
property-package-format = パッケージ形式
property-bundle-id = バンドル ID
property-link-target = リンク先
property-link-args = リンクの引数
property-link-type = リンクの種類
property-broken-link = 壊れたリンク
property-entry-count = エントリ数
property-compression-ratio = 圧縮率
property-encrypted-archive = 暗号化されたアーカイブ
property-multi-volume = 分割アーカイブ
property-uncompressed-size = 展開後のサイズ
property-font-family = フォント ファミリ
property-font-style = フォント スタイル
property-font-weight = フォントの太さ
property-glyph-count = グリフ数
property-font-scripts = 用字系
property-font-embedding = 埋め込み
property-from = 差出人
property-mail-to = 宛先
property-mail-date = 送信日時
property-attachment-count = 添付ファイル数
property-message-count = メッセージ数
property-table-count = テーブル数
property-table-names = テーブル名
property-column-names = 列名
property-row-count = 行数
property-artist = アーティスト
property-album-artist = アルバムアーティスト
property-album = アルバム
property-genre = ジャンル
property-year = 年
property-track = トラック番号
property-composer = 作曲者
property-loop = ループ
property-root-note = ルート音
property-tempo = テンポ
property-beats = 拍数

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = エンドユーザーライセンス契約
eula-version = バージョン { $version }
eula-intro = 以下の契約をご確認ください。Freally Sourcerer を使用する前に同意が必要です。
eula-scroll-hint = 最後までスクロールすると「同意する」が有効になります。
eula-thanks = お読みいただきありがとうございます。
eula-agree = 同意する
eula-decline = 同意せず終了
eula-error = 同意を保存できませんでした: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = 最小化
titlebar-maximize = 最大化
titlebar-restore = 元に戻す (縮小)
titlebar-close = 閉じる

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = { $name } のプレビュー
peek-play = 再生

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = タグ…
ctx-note = メモ…
ctx-add-to-collection = コレクションに追加
ctx-new-collection = 新しいコレクション…
ctx-remove-from-collection = コレクションから外す
tags-title-one = { $name } のタグ
tags-title-many = { $count } 個のファイルのタグ
tags-none = タグはまだありません。
tags-remove = { $tag } を外す
tags-keep = { $tag } を残す
tags-add-label = タグを追加
tags-add-placeholder = 仕事, 至急
tags-hint = タグはカンマで区切ります。タグはインデックスの横に保存され、ファイルの中には書き込まれません。
note-title = { $name } のメモ
note-label = メモ
note-hint = メモを空にするとメモが消えます。
collection-new-title = 新しいコレクション
collection-rename-title = { $name } の名前を変更
collection-name-label = 名前
collection-name-quote = 名前に二重引用符は使えません。
collection-delete-confirm = コレクション { $name } を削除しますか？ ファイルはそのまま残ります。
sidebar-collections = コレクション
sidebar-no-collections = まだありません: 結果を右クリックして「コレクションに追加」を選んでください。
sidebar-collection-rename = { $name } の名前を変更
sidebar-collection-delete = { $name } を削除
annotation-failed = 保存されませんでした: { $error }
toast-tags-saved-one = タグを保存しました
toast-tags-saved-many = { $count } 個のファイルのタグを保存しました
toast-note-saved = メモを保存しました
toast-note-removed = メモを消しました
toast-added-to-collection = { $name } に { $count } 個追加しました
toast-removed-from-collection = { $name } から { $count } 個外しました
toast-collection-renamed = 新しい名前: { $name }
toast-collection-deleted = { $name } を削除しました

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = マクロの整理…
macros-title = マクロ
macros-hint = マクロは検索の代わりになります。ここで名前を付け、検索でその名前とコロンを入力します（例: work:）。値を 1 つ受け取るには、検索に $1$ と書きます（例: by:lovelace）。
macros-empty = マクロはまだありません。
macros-name = 名前
macros-add = 追加
macros-save = 保存
macros-edit = 編集
macros-refused = 保存されませんでした: { $reason }
macros-query = 検索

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = スナップショットを保存…
menu-search-snapshots = スナップショット…
snapshots-title = スナップショット
snapshots-save-label = 画面の検索を次の名前で保存
snapshots-save = スナップショットを保存
snapshots-empty = スナップショットはまだありません。
snapshots-meta = ファイル: { $count } · 取得 { $date }
snapshots-compare = 現在と比較
snapshots-since = 「{ $name }」以降
snapshots-added = 追加: { $count }
snapshots-gone = 消えた: { $count }
snapshots-changed = 変更: { $count }
snapshots-unchanged = それ以降、何も変わっていません。
snapshots-refused = 実行できませんでした: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = この検索を監視…
monitors-title = 監視
monitors-add-label = 画面の検索を次の名前で監視
monitors-add = 監視
monitors-empty = 監視はまだありません。
monitors-new-count = 新規: { $count }
monitors-paused = プライバシーモードがオンの間は一時停止
monitors-open = 開く
monitors-opened = 前回見てからの新規: { $count }
monitors-none-new = 前回見てから新しいものはありません。
monitors-refused = 実行できませんでした: { $reason }
monitors-toast = { $name }: 新規 { $count }
sidebar-monitors = 監視
sidebar-no-monitors = 監視なし

## Build 9 (TASK-053): file hashes
checksum-ask = このチェックサムを探すには { $files } 個のファイル ({ $size }) を読みます。今すぐ読みますか？

# The terminal interface (`freally tui`, Build 12).
tui-prompt = 検索
tui-hint = ↑↓ 移動 · Tab 次のレンズ · Enter パスを出力 · Esc 終了
tui-type-to-search = 入力して検索
tui-searching = 検索中…
tui-no-matches = 一致なし
tui-error = インデクサーが応答しませんでした: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = カタログ
catalogues-hint = Sourcerer がインデックスしたすべてのドライブです。接続の有無は問いません。取り外したドライブのファイルも見つけられます。ドライブを見分けるにはカタログの名前を変え、もう接続しないものは忘れます。
catalogues-empty = まだインデックスされたドライブはありません。
catalogues-online = 接続中
catalogues-offline = 未接続
catalogues-name = 名前
catalogues-rename = 名前を変更
catalogues-mount = マウント先
catalogues-last-seen = 最後に確認
catalogues-holds = 内容
catalogues-totals = ファイル: { $files } · { $size }
catalogues-forget = 忘れる…
catalogues-forget-plugged-in = 接続中のドライブは忘れられません。
catalogues-forget-confirm = 「{ $name }」を忘れますか? そのファイルは Sourcerer のインデックスから外れます (ファイル: { $files }、{ $size })。ドライブ上のファイルには触れません。再び接続すると、改めてインデックスされます。
catalogues-forgotten = 「{ $name }」を忘れました (ファイル: { $files })。
catalogues-failed = カタログを変更できませんでした: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = アクセシビリティ
a11y-hint = 意味を持つ色は選んだモードに合わせて塗り直されます。どの意味にも言葉か記号が添えられます。
a11y-color-vision = 色覚
a11y-color-vision-none = 標準
a11y-color-vision-red-green = 赤緑
a11y-color-vision-blue-yellow = 青黄
a11y-color-vision-mono = モノクロ
a11y-contrast = コントラスト
a11y-contrast-system = システムに従う
a11y-contrast-normal = 通常
a11y-contrast-high = 高
a11y-motion = 動き
a11y-motion-system = システムに従う
a11y-motion-on = 減らす
a11y-motion-off = すべて
a11y-text-size = 文字サイズ

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = 同じ家庭内ネットワークにあるほかのPCから、このPCのインデックスを検索できるようにします。見えるのはファイルとフォルダーの名前、場所、サイズ、日付だけで、ファイルの中身は決して見えません。入れるのは、トークンを持つプライベートネットワークアドレスのPCだけです。オンにするまで何も待ち受けず、ネットワークに何も通知しません。
lan-enable = ほかのPCからこのPCを検索できるようにする
lan-listening = { $address } で待ち受け中。
lan-not-listening = 待ち受けていません: { $error }
lan-off = オフ: 何も待ち受けていません。
lan-started = ほかのPCからこのPCを検索できるようになりました。
lan-fingerprint = このPCの証明書（相手のPCは最初の接続時に同じものを表示します）:
lan-token-section = トークン
lan-token-once = トークンは今回だけ表示されます。相手のPCにコピーしてください:
lan-token-copy = トークンをコピー
lan-token-copied = トークンをコピーしました。
lan-token-kept = トークンは設定済みです。表示されるのは作成したときだけです。もう一度必要なら新しく作成してください（古いトークンは使えなくなります）。
lan-token-none = 最初にオンにしたときにトークンが作成されます。
lan-token-made = 新しいトークンを作成しました。古いトークンは使えません。
lan-failed = 失敗しました: { $error }
lan-remotes-intro = このPCが接続したPCと、それぞれが最初に示した証明書です。相手が新しい証明書を作成したら、そのPCを忘れてから接続し直してください。
lan-remotes-none = まだありません。ツール › 別のSourcererに接続… で接続します。
lan-remotes-forget = 忘れる
lan-remotes-forget-named = { $name } を忘れる
lan-remotes-searched = 検索中
connect-title = 別のSourcererに接続
connect-address = アドレス:
connect-token = トークン:
connect-hint = 家庭内ネットワーク上の相手のPCのアドレス（例: 192.168.1.20、7437以外なら :ポート を付ける）と、相手の オプション › 別のPCから検索 に表示されたトークンです。以前に接続したPCならトークンは空のままでかまいません。
connect-go = 接続
connect-trust-question = この証明書が応答しました。そのPCの オプション › 別のPCから検索 にある証明書と比べ、一致する場合だけ接続してください:
connect-trust = 一致しています: 接続
connect-connected = { $name } を検索しています。
connect-error-address = アドレスではありません。
connect-error-unreachable = 接続できませんでした: { $error }
connect-error-changed = 前回の接続から証明書が変わっています。そのPCが新しい証明書を作成したなら、オプション › ほかのPC で忘れてから接続し直してください。
connect-error-token = トークンが拒否されました。
connect-error-tries = 誤ったトークンが多すぎます。1分後にもう一度お試しください。
connect-error-not-connected = ほかのPCに接続していません。
connect-error-refused = 拒否されました: { $error }
results-remote-badge = { $name } 上
results-remote-badge-title = ほかのPCで見つかりました。このPCではなく、そのPCで開きます
remote-open-there = { $name } は { $pc } にあります。そのPCで開いてください。
