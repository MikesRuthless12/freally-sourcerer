# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = 한 번의 검색으로. 모든 소스를. 모든 OS에서.
window-title = Freally Sourcerer
search-placeholder = 검색…
about-version = 버전 { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = 준비됨
status-indexed = 색인 완료(파일 { $count }개)
status-indexing = 색인 중… { $done }/{ $total }
status-paused = 일시 중지됨
status-error = 오류
status-result-count-one = 결과 { $count }개
status-result-count-many = 결과 { $count }개
status-selection = · { $count }개 선택됨
status-selection-size = 선택됨: { $size }
status-query-timing = 쿼리: { $ms } ms
status-endpoint-local = 로컬 DB
status-endpoint-remote = { $name } 검색 중

menu-file = 파일
menu-edit = 편집
menu-view = 보기
menu-search = 검색
menu-bookmarks = 북마크
menu-tools = 도구
menu-help = 도움말

theme-system = 시스템
theme-light = 라이트
theme-dark = 다크

lens-filename = 파일 이름
lens-content = 내용
lens-audio = 오디오
lens-similarity = 유사도
lens-similarity-section = 이것을 찾으셨을 수도 있습니다

parse-error-empty = 쿼리를 입력해 시작하세요.
parse-error-unknown = 이 부근의 구문을 인식할 수 없습니다.

action-open = 열기
action-reveal = 폴더에서 보기
action-copy-path = 경로 복사
action-copy-name = 이름 복사
action-delete = 삭제

quick-filter-audio = 오디오
quick-filter-video = 비디오
quick-filter-image = 이미지
quick-filter-document = 문서
quick-filter-executable = 실행 파일
quick-filter-archive = 압축 파일

wizard-title = Freally Sourcerer에 오신 것을 환영합니다
wizard-step-roots = 색인할 대상 선택
wizard-step-hotkey = 전역 단축키 선택
wizard-step-locale = 언어 선택
wizard-step-theme = 테마 선택
wizard-finish = 완료

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = 옵션
settings-search-placeholder = 옵션 검색…
settings-restore-defaults = 기본값 복원
settings-ok = 확인
settings-cancel = 취소
settings-apply = 적용

# Tree nav groups (PRD §8.1.1).
settings-group-general = 일반
settings-group-indexes = 색인
settings-group-lenses = 렌즈
settings-group-network = 네트워크

# Tree nav leaves.
settings-node-ui = UI
settings-node-home = 홈
settings-node-search = 검색
settings-node-results = 결과
settings-node-view = 보기
settings-node-context-menu = 컨텍스트 메뉴
settings-node-fonts-colors = 글꼴 및 색상
settings-node-keyboard = 키보드
settings-node-history = 기록
settings-node-indexes-top = (최상위)
settings-node-volumes = 볼륨
settings-node-folders = 폴더
settings-node-file-lists = 파일 목록
settings-node-exclude = 제외
settings-node-https-server = 다른 PC에서 검색
settings-node-etp-api = 다른 PC
settings-node-privacy = 개인정보 및 업데이트
settings-node-logs = 로그 및 디버그
settings-node-backup = 백업, 내보내기, 초기화
settings-node-locale = 로캘
settings-node-about = 정보

# §8.2 General → UI.
settings-ui-theme = 테마
settings-ui-run-bg = 백그라운드에서 실행
settings-ui-run-bg-hint = 창을 닫아도 Sourcerer는 알림 영역에서 계속 실행됩니다 (돌아오려면 알림 영역 아이콘이 필요합니다). 파일 › 종료로 끝냅니다.
settings-ui-show-tray = 트레이 / 메뉴 막대 아이콘 표시
settings-ui-single-click-tray = 트레이 / 메뉴 막대 한 번 클릭
settings-ui-new-window-from-tray = 트레이 아이콘에서 새 창 열기
tray-show = Freally Sourcerer 표시
settings-ui-new-window-on-launch = Freally Sourcerer 실행 시 새 창 열기
settings-ui-search-as-you-type = 입력하는 대로 검색
settings-ui-select-on-mouse-click = 마우스 클릭 시 검색어 선택
settings-ui-focus-on-activate = 활성화 시 검색에 포커스
settings-ui-full-row-select = 전체 행 선택
settings-ui-single-click-open = 한 번 클릭으로 열기
settings-ui-underline-titles = 아이콘 제목에 밑줄
settings-ui-row-density = 결과 밀도
settings-ui-row-density-compact = 좁게(32 px)
settings-ui-row-density-comfortable = 넉넉하게(44 px)
settings-ui-show-timing-badges = 렌즈별 처리 시간 배지 표시
settings-ui-anim-crossfade = 테마 전환 애니메이션

# §8.3 General → Home.
settings-home-match-case = 대/소문자 구분
settings-home-match-whole-word = 단어 단위로 일치
settings-home-match-path = 경로 일치
settings-home-match-diacritics = 발음 구별 기호 일치
settings-home-match-regex = 정규식 일치
settings-home-search = 검색(사용자 지정 기본 쿼리)
settings-home-filter = 필터
settings-home-sort = 정렬
settings-home-view = 보기
settings-home-index = 색인
settings-home-default-lens-visibility = 기본 렌즈 표시 여부
settings-home-default-lens-result-limits = 기본 렌즈 결과 제한

# §8.4 General → Search.
settings-search-fast-ascii = 빠른 ASCII 검색
settings-search-mp-sep = 검색어에 경로 구분 기호가 있으면 경로 일치
settings-search-mw-fn = 와일드카드 사용 시 전체 파일 이름 일치
settings-search-lit-ops = 리터럴 연산자 허용
settings-search-paren = 소괄호 그룹화 허용
settings-search-env = 환경 변수 확장
settings-search-fwd-slash = 슬래시를 역슬래시로 대체
settings-search-precedence = 연산자 우선순위
settings-search-strict-everything = 엄격한 Everything 구문 모드
settings-search-auto-regex = 정규식 자동 감지
settings-search-mod-comp = 한정자 자동 완성
settings-search-parse-tree = 마우스를 올리면 구문 분석 트리 표시

# §8.5 General → Results.
settings-results-hide-empty = 검색어가 비어 있으면 결과 숨기기
settings-results-clear-on-search = 검색 시 선택 해제
settings-results-close-on-execute = 실행 시 창 닫기
settings-results-dbl-path = 경로 열에서 두 번 클릭으로 경로 열기
settings-results-auto-scroll = 자동으로 화면 스크롤
settings-results-dquote-copy = 큰따옴표로 묶어 경로 복사
settings-results-no-ext-rename = 이름 변경 시 확장자 선택 안 함
settings-results-sort-date-desc = 날짜 내림차순 우선 정렬
settings-results-sort-size-desc = 크기 내림차순 우선 정렬
settings-results-list-focus = 결과 목록 포커스
settings-results-icon-prio = 아이콘 로드 우선순위
settings-results-thumb-prio = 썸네일 로드 우선순위
settings-results-ext-prio = 확장 정보 로드 우선순위
settings-results-group-by-lens = 렌즈별로 결과 그룹화
settings-results-snippet-inline = 스니펫 미리보기 인라인 표시

# §8.6 General → View.
settings-view-double-buffer = 이중 버퍼링
settings-view-alt-rows = 행 색상 교차
settings-view-row-mouseover = 행 마우스오버 표시
settings-view-highlight-terms = 검색어 강조 표시
settings-view-status-show-selected = 상태 표시줄에 선택 항목 표시
settings-view-rc-with-sel = 결과 개수와 선택 개수 함께 표시
settings-view-status-show-size = 상태 표시줄에 크기 표시
settings-view-tooltips = 툴팁 표시
settings-view-update-on-scroll = 스크롤 직후 화면 즉시 갱신
settings-view-size-format = 크기 형식
settings-view-selection-rect = 선택 사각형
settings-view-audio-badges = 오디오 행에 LUFS / 코덱 / 길이 배지 표시
settings-view-similarity-score = 유사도 행에 유사도 점수 표시
settings-view-preview-pane = 미리보기 창
settings-view-hover-preview = 마우스를 올리면 미리보기 표시
settings-view-hover-delay = 호버 미리보기가 열리기까지
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) }초
settings-view-hover-sound = 호버 미리보기에서 소리 재생

# §8.7 General → Context Menu.
settings-context-menu-visibility = 표시 여부
settings-context-menu-show = 표시
settings-context-menu-shift = Shift를 누른 경우에만 표시
settings-context-menu-hide = 숨기기
settings-context-menu-command = 명령 매크로
settings-context-menu-open-folders = 열기(폴더)
settings-context-menu-open-files = 열기(파일)
settings-context-menu-open-path = 경로 열기
settings-context-menu-explore = 탐색
settings-context-menu-explore-path = 경로 탐색
settings-context-menu-copy-name = 이름을 클립보드에 복사
settings-context-menu-copy-path = 경로를 클립보드에 복사
settings-context-menu-copy-full-name = 전체 이름을 클립보드에 복사
settings-context-menu-reveal = Freally Sourcerer에서 보기
settings-context-menu-send-to = Freally Sourcerer로 보내기(경로)

# §8.8 General → Fonts & Colors.
settings-fc-font = 글꼴
settings-fc-size = 크기
settings-fc-state-normal = 일반
settings-fc-state-highlighted = 강조됨
settings-fc-state-current-sort = 현재 정렬
settings-fc-state-current-sort-h = 현재 정렬(강조됨)
settings-fc-state-selected = 선택됨
settings-fc-state-selected-h = 선택됨(강조됨)
settings-fc-state-inactive-selected = 비활성 선택됨
settings-fc-state-inactive-selected-h = 비활성 선택됨(강조됨)
settings-fc-foreground = 전경색
settings-fc-background = 배경색
settings-fc-bold = 굵게
settings-fc-italic = 기울임꼴
settings-fc-default = 기본값
settings-fc-per-lens-accent = 렌즈별 강조색
settings-fc-theme-inherit = 테마 전환 시 사용자 지정 색상 자동 반전

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = 전역 단축키
settings-keyboard-hotkey-unavailable = { $chord }을(를) 사용할 수 없습니다. 다른 프로그램이나 시스템이 이미 사용 중입니다.
settings-keyboard-new-window = 새 창 단축키
settings-keyboard-show-window = 창 표시 단축키
settings-keyboard-toggle-window = 창 토글 단축키
settings-keyboard-show-commands = 다음을 포함하는 명령 표시
settings-keyboard-add-chord = + 코드 추가
settings-keyboard-remove-chord = 제거

# §8.10 History.
settings-history-search-enable = 검색 기록 사용
settings-history-search-keep = 검색 기록을 { $days }일 동안 보관
settings-history-run-enable = 실행 기록 사용
settings-history-run-keep = 실행 기록을 { $days }일 동안 보관
settings-history-clear-now = 지금 지우기
settings-history-privacy-mode = 개인정보 보호 모드
settings-history-per-lens = 렌즈별 기록

# §8.11 Indexes (top-level).
settings-ix-database-location = 데이터베이스 위치
settings-ix-multiuser = 다중 사용자 데이터베이스 파일 이름
settings-ix-compress = 데이터베이스 압축
settings-ix-recent-changes = 최근 변경 사항 색인
settings-ix-file-size = 파일 크기 색인
settings-ix-fast-size-sort = 빠른 크기 정렬
settings-ix-folder-size = 폴더 크기 색인
settings-ix-fast-folder-size-sort = 빠른 폴더 크기 정렬
settings-ix-date-created = 생성 날짜 색인
settings-ix-fast-date-created = 빠른 생성 날짜 정렬
settings-ix-date-modified = 수정 날짜 색인
settings-ix-fast-date-modified = 빠른 수정 날짜 정렬
settings-ix-date-accessed = 접근 날짜 색인
settings-ix-fast-date-accessed = 빠른 접근 날짜 정렬
settings-ix-attributes = 특성 색인
settings-ix-fast-attributes = 빠른 특성 정렬
settings-ix-fast-path-sort = 빠른 경로 정렬
settings-ix-fast-extension-sort = 빠른 확장자 정렬
settings-ix-force-rebuild = 강제 재구축
settings-ix-compact = 색인 압축
settings-ix-verify = 색인 검증
settings-ix-integrity-policy = 색인 무결성 정책
settings-ix-memory-budget = 색인기 메모리 예산
settings-ix-throttle = 백그라운드 색인 제한

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = 새 고정 볼륨 자동 포함
settings-vol-auto-removable = 새 이동식 볼륨 자동 포함
settings-vol-detected = 감지된 볼륨
settings-vol-include = 색인에 포함
settings-vol-include-only = 포함만(glob/regex)
settings-vol-enable-usn = USN Journal 사용
settings-vol-enable-fsevents = FSEvents 스트림 사용
settings-vol-enable-inotify = inotify 사용(권한 상승 시 fanotify)
settings-vol-buffer = 저널 버퍼 크기(KB)
settings-vol-allocation-delta = 할당 델타(KB)
settings-vol-load-recent = 시작 시 저널에서 최근 변경 사항 불러오기
settings-vol-monitor = 변경 사항 모니터링
settings-vol-recreate-journal = 저널 다시 만들기
settings-vol-reset-stream = FSEvents 스트림 초기화
settings-vol-upgrade-fanotify = fanotify로 업그레이드(polkit)
settings-vol-remove = 제거

# §8.13 Indexes → Folders.
settings-folders-watched = 감시 폴더
settings-folders-add = 추가…
settings-folders-rescan-now = 지금 다시 스캔
settings-folders-rescan-all = 지금 모두 다시 스캔
settings-folders-monitor = 변경 사항 모니터링 시도
settings-folders-buffer = 버퍼 크기
settings-folders-rescan-on-full = 버퍼가 가득 차면 다시 스캔

# §8.14 Indexes → File Lists.
settings-flists-add = 추가…
settings-flists-monitor = 변경 사항 모니터링
settings-flists-editor = 파일 목록 편집기…
settings-flists-format = 파일 목록 형식
settings-flists-format-text = 텍스트(한 줄에 경로 하나)
settings-flists-format-json = JSON(메타데이터 포함)
settings-flists-format-srcb = Freally 번들(.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = 숨김 파일 및 폴더 제외
settings-exclude-system = 시스템 파일 및 폴더 제외
settings-exclude-list-en = 제외 목록 사용
settings-exclude-folders = 폴더 제외
settings-exclude-include-only-files = 파일만 포함(glob)
settings-exclude-files = 파일 제외(glob)
settings-exclude-os-recommended = OS 권장 제외 항목 적용
settings-exclude-by-class = 확장자 종류별 제외

# §8.16 Lenses → Filename.
settings-lf-trigram = 트라이그램 사전 필터 적극성
settings-lf-suffix-mem = 접미사 배열 메모리 예산
settings-lf-wildcard-limit = 와일드카드 확장 한도
settings-lf-regex-timeout = 정규식 시간 제한

# §8.17 Lenses → Content.
settings-lc-enable = 내용 렌즈 사용
settings-lc-time-budget = 문서당 시간 예산
settings-lc-mem-ceiling = 문서당 메모리 상한
settings-lc-snippet-len = 스니펫 길이
settings-lc-stop-words = 불용어 언어
settings-lc-re-extract = 설정 변경 시 다시 추출
settings-lc-verify-blobs = 읽을 때 추출된 텍스트 blob 체크섬 검증

# §8.18 Lenses → Audio.
settings-la-enable = 오디오 렌즈 사용
settings-la-lufs-ref = LUFS 기준 표준
settings-la-peak-compute = 피크 계산 방식
settings-la-silence-thresh = 무음 임계값
settings-la-re-extract-modify = 수정 이벤트 시 다시 추출

# §8.19 Lenses → Similarity.
settings-ls-enable = 유사도 렌즈 사용
settings-ls-sig-size = MinHash 시그니처 크기(k)
settings-ls-bands = LSH 밴드
settings-ls-recall = 재현율 임계값
settings-ls-result-cap = 결과 상한

# §8.20 Lenses → Custom.
settings-custom-registry = 레지스트리
settings-custom-trust = 신뢰
settings-custom-refresh-hashes = 해시 새로 고침

# §8.21-§8.22 Network.
settings-net-bind = 수신 주소
settings-net-port = 수신 포트
settings-net-token-regen = 새 토큰 만들기

# §8.23 Privacy & Updates.
settings-privacy-auto-update = 자동 업데이트
settings-privacy-prerelease = 사전 릴리스 채널
settings-privacy-network-policy = 네트워크 호출 정책

# §8.24 Logs & Debug.
settings-logs-level = 로그 수준
settings-logs-location = 로그 파일 위치
settings-logs-retention = 로그 보관 기간
settings-logs-debug-overlay = 디버그 오버레이 표시
settings-logs-open-folder = 로그 폴더 열기
settings-logs-export-bundle = 진단 번들 내보내기

# §8.25 Backup, Export, Reset.
settings-backup-export = 설정 내보내기
settings-backup-import = 설정 가져오기
settings-backup-export-bookmarks = 북마크 번들 내보내기
settings-backup-import-bookmarks = 북마크 번들 가져오기
settings-backup-reset-all = 모든 설정을 기본값으로 초기화

# §8.26 Locale.
settings-locale-current = 현재 로캘
settings-locale-rtl-preview = RTL 미리보기
settings-locale-date-format = 날짜 형식
settings-locale-number-format = 숫자 형식

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = 라이선스
settings-about-credits = 크레딧
settings-about-notices = 오픈 소스 고지

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = 최초 실행 마법사
wizard-step-of-total = { $total }단계 중 { $step }단계
wizard-roots-hint = Freally Sourcerer가 감시할 폴더나 볼륨을 추가하세요. 나중에 색인 설정에서 변경할 수 있습니다.
wizard-browse = 찾아보기…
wizard-roots-placeholder = …또는 경로 붙여넣기
wizard-roots-add = 추가
wizard-roots-remove = 제거
wizard-roots-empty = 아직 구성된 루트가 없습니다.
wizard-locale-hint = Freally Sourcerer는 18개 언어로 제공됩니다. 나중에 바꿀 수 있습니다.
wizard-theme-hint = 시스템은 OS 모양 설정을 따릅니다.
wizard-back = 뒤로
wizard-next = 다음

# Status bar polish.
statusbar-hotkey-hint = 단축키: { $hotkey }
statusbar-cycle-theme = 테마 순환
statusbar-indexed-suffix = 색인됨

# Results / lenses.
lens-expand = 렌즈 펼치기
lens-collapse = 렌즈 접기
lens-no-matches = 이 렌즈에 일치하는 항목이 없습니다.

# Preview pane.
preview-header = 미리보기
preview-loading = 불러오는 중…
preview-select-file = 미리 볼 파일을 선택하세요.
preview-unavailable = 미리보기를 사용할 수 없음

# Bookmarks.
bookmarks-label = ★ 북마크
bookmarks-empty-hint = 아직 북마크가 없습니다. Ctrl+D를 눌러 현재 쿼리를 저장하세요.
bookmarks-organize-title = 북마크 정리
bookmarks-organize-empty = 아직 북마크가 없습니다.
bookmarks-rename = 이름 변경
bookmarks-close = 닫기

# Settings tree extras.
settings-group-history = 기록
settings-group-privacy = 개인정보 및 업데이트
settings-group-logs = 로그 및 디버그
settings-group-backup = 백업, 내보내기, 초기화
settings-tree-custom-lens = 사용자 지정
settings-unsaved-changes = 저장되지 않은 변경 사항

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = 닫기
about-notices = 타사 고지

# Connect endpoint dialog.

# UI panel.
ui-hint = 테마, 트레이 / 메뉴 막대 통합, 입력하는 대로 검색, 행 밀도. voidtools-Everything와 동일한 기능에 Freally Sourcerer 추가 항목은 (+)로 표시됩니다.
ui-section-theme = 테마
ui-theme-system-default = 시스템(기본값)
ui-section-tray = 트레이 / 메뉴 막대
ui-section-search-behavior = 검색 동작
ui-section-result-rows = 결과 행
ui-single-click-system-default = 시스템 설정(기본값)
ui-single-click-always = 항상 한 번 클릭
ui-single-click-always-double = 항상 두 번 클릭
ui-underline-always = 항상
ui-underline-on-hover = 마우스를 올렸을 때
ui-underline-never = 사용 안 함

# Home panel.
home-hint = 앱 실행 시 불러오는 기본값 — 모든 드롭다운은 "마지막 값 사용"을 유지하거나 고정 값을 지정할 수 있습니다. 렌즈 표시 여부 / 결과 제한은 Freally Sourcerer 추가 항목입니다 (+).
home-section-match = 일치 기본값
home-section-search-sort = 검색 및 정렬 기본값
home-search-placeholder = 기본적으로 비어 있음
home-section-index = 색인 소스
home-file-list-path = 파일 목록 경로
home-https-endpoint = HTTPS API 엔드포인트 URL
home-endpoint-token = 토큰(지문 표시됨)

# Backup panel.
backup-section-settings = 설정 (+)
backup-section-bookmarks = 북마크 + 사용자 지정 추출기 (+)
backup-section-reset = 초기화
backup-toast-exported = { $path }에 설정을 내보냈습니다
backup-toast-export-failed = 내보내기 실패: { $error }
backup-toast-imported = 설정을 가져왔습니다
backup-toast-import-failed = 가져오기 실패: { $error }
backup-toast-bookmarks-exported = 북마크를 내보냈습니다
backup-toast-bookmarks-export-failed = 북마크 내보내기 실패: { $error }
backup-toast-bookmarks-imported = 북마크를 가져왔습니다
backup-toast-bookmarks-import-failed = 북마크 가져오기 실패: { $error }
backup-confirm-reset = 모든 설정을 기본값으로 초기화할까요? 이 작업은 되돌릴 수 없습니다(대화 상자는 계속 열려 있습니다).
backup-confirm-import-commands = 이 설정 파일에는 컴퓨터에서 프로그램을 실행할 수 있는 사용자 지정 명령이 포함되어 있습니다: { $programs }. 가져올까요?
backup-toast-reset = 모든 설정이 초기화되었습니다

# Keyboard panel.
keyboard-section-global = 전역 단축키
keyboard-placeholder-example = Super+Space
keyboard-section-commands = 명령
keyboard-placeholder-command = 명령 id(예: file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = 검색 기록
history-section-run = 실행 기록
history-section-privacy = 개인정보 (+)
history-record-filename = 파일 이름 렌즈 기록 저장
history-record-content = 내용 렌즈 기록 저장
history-record-audio = 오디오 렌즈 기록 저장
history-record-similarity = 유사도 렌즈 기록 저장

# Locale panel.
locale-section-language = 언어 (+)
locale-section-time-date = 시간 / 날짜 (+)
locale-date-os = OS 기본값
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = 사용자 지정
locale-date-custom-format = 사용자 지정 형식
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = 숫자 (+)
locale-number-os = OS 기본값
locale-number-custom = 사용자 지정
locale-thousands-sep = 천 단위 구분 기호
locale-decimal-sep = 소수점 구분 기호

# Folders panel.
folders-hint = 기본 볼륨 외에 추가로 감시할 폴더입니다.
folders-list-title = 감시 폴더
folders-empty = 아직 추가된 폴더가 없습니다.
folders-remove = 제거
folders-section-title-dynamic = { $path } 설정
folders-section-schedule = 다시 스캔 일정
folders-schedule-daily = 매일 HH:MM에
folders-schedule-hours = N시간마다
folders-schedule-minutes = N분마다
folders-minutes = 분
folders-network-note = 다른 컴퓨터에 있는 폴더입니다. 이 PC가 읽을 수 있는 변경 저널이 없으므로 감시하지 않고 일정에 따라 다시 검사합니다 (바꾸지 않으면 30분마다).
folders-schedule-never = 안 함
folders-hour = 시
folders-minute = 분
folders-hours = 시간
folders-id-label = 폴더 ID(읽기 전용)
folders-select-prompt = 구성할 폴더를 선택하세요.
folders-section-extras = Freally Sourcerer 추가 기능 (+)
folders-extras-note = 이 빌드에서는 절전 모드 해제 시 다시 스캔이 기본으로 사용됩니다. 이 토글은 Phase 13 다듬기 단계에서 폴더 단위 컨트롤에 합류합니다.

# Volumes panel.
volumes-hint = voidtools-Everything의 NTFS / ReFS 패널에 해당하는 크로스 플랫폼 기능입니다. NTFS / ReFS / exFAT / FAT32(Win), APFS / HFS+(macOS), ext4 / Btrfs / ZFS / XFS / F2FS(Linux)를 자동 감지합니다.
volumes-section-auto-include = 자동 포함
volumes-list-title = 감지된 볼륨
volumes-detecting = 감지 중…
volumes-empty = 감지된 볼륨이 없습니다.
volumes-select-prompt = 구성할 볼륨을 선택하세요.

# About panel polish.
about-section-version = 버전 (+)
about-section-license = 라이선스 (+)
about-license-text = GNU AGPL 버전 3에 따른 자유 소프트웨어입니다. 요청 시 상용 라이선스를 제공합니다.
about-license-spdx = SPDX: { $spdx }
about-section-credits = 크레딧 (+)
about-credits-inspired = voidtools의 Everything에서 영감을 받았습니다.
about-credits-voidtools = voidtools.com
about-credits-repo = 프로젝트 저장소

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Freally Sourcerer 작업용 명령이 들어 있습니다.
menu-file-new-window = 새 검색 창
menu-file-open-list = 파일 목록 열기…
menu-file-close-list = 파일 목록 닫기
menu-file-close = 닫기
menu-file-export-results = 결과 내보내기…
menu-file-exit = 종료

# Edit menu.
menu-edit-hint = 검색 결과 편집용 명령이 들어 있습니다.
menu-edit-cut = 잘라내기
menu-edit-copy = 복사
menu-edit-paste = 붙여넣기
menu-edit-copy-to-folder = 폴더로 복사…
menu-edit-move-to-folder = 폴더로 이동…
menu-edit-select-all = 모두 선택
menu-edit-invert-selection = 선택 반전
menu-edit-delete = 삭제…
menu-edit-select-dupes = 중복 항목 선택
menu-edit-keep-oldest = 가장 오래된 항목 유지
menu-edit-keep-newest = 가장 최근 항목 유지
menu-edit-keep-shortest = 가장 짧은 경로 유지
delete-confirm-bin-one = 이 파일을 휴지통으로 이동할까요?
delete-confirm-bin-many = 이 파일 { $count }개를 휴지통으로 이동할까요?
delete-confirm-trash-one = 이 파일을 휴지통으로 이동할까요?
delete-confirm-trash-many = 이 파일 { $count }개를 휴지통으로 이동할까요?
menu-edit-advanced = 고급
menu-edit-copy-full-name = 전체 이름 복사
menu-edit-copy-path = 경로 복사
menu-edit-copy-filename = 파일 이름 복사
menu-edit-copy-as-json = JSON으로 복사
menu-edit-copy-with-metadata = 메타데이터와 함께 복사

# View menu.
menu-view-hint = 보기 조작용 명령이 들어 있습니다.
menu-view-filters = 필터
menu-view-preview = 미리보기
menu-view-status-bar = 상태 표시줄
menu-view-thumbs-xl = 아주 큰 썸네일
menu-view-thumbs-l = 큰 썸네일
menu-view-thumbs-m = 중간 썸네일
menu-view-details = 자세히
menu-view-window-size = 창 크기
menu-view-window-size-hint = 창 크기 조정용 명령이 들어 있습니다.
menu-view-window-small = 작게
menu-view-window-medium = 중간
menu-view-window-large = 크게
menu-view-window-auto = 자동 맞춤
menu-view-zoom = 확대/축소
menu-view-zoom-hint = 글꼴 및 아이콘 크기 조정용 명령이 들어 있습니다.
menu-view-zoom-in = 확대
menu-view-zoom-out = 축소
menu-view-zoom-reset = 초기화
menu-view-sort-by = 정렬 기준
menu-view-sort-by-hint = 결과 목록 정렬용 명령이 들어 있습니다.
menu-view-sort-name = 이름
menu-view-sort-path = 경로
menu-view-sort-size = 크기
menu-view-sort-ext = 확장자
menu-view-sort-type = 유형
menu-view-sort-modified = 수정 날짜
menu-view-sort-attributes = 특성
menu-view-sort-run-count = 실행 횟수
menu-view-sort-run-date = 실행 날짜
menu-view-sort-length = 길이
menu-view-sort-similarity = 유사도 점수
menu-view-sort-asc = 오름차순
menu-view-sort-desc = 내림차순
menu-view-go-to = 이동
menu-view-refresh = 새로 고침
menu-view-theme = 테마
menu-view-theme-hint = 시스템, 라이트, 다크 테마 간 전환합니다.
menu-view-lenses = 렌즈
menu-view-lenses-hint = 결과 목록에서 각 렌즈의 표시 여부를 전환합니다.
menu-view-on-top = 항상 위
menu-view-on-top-hint = 이 창을 다른 창 위에 유지하는 명령이 들어 있습니다.
menu-view-on-top-never = 안 함
menu-view-on-top-always = 항상
menu-view-on-top-while-searching = 검색하는 동안

# Search menu.
menu-search-hint = 검색 토글이 들어 있습니다.
menu-search-match-case = 대/소문자 구분
menu-search-match-whole-word = 단어 단위로 일치
menu-search-match-path = 경로 일치
menu-search-match-diacritics = 발음 구별 기호 일치
menu-search-enable-regex = 정규식 사용
menu-search-advanced = 고급 검색…
menu-search-add-to-filters = 필터에 추가…
menu-search-organize-filters = 필터 정리…
menu-search-filter-everything = Everything
menu-search-filter-archive = 압축됨(아카이브)
menu-search-filter-folder = 폴더
menu-search-filter-custom = 사용자 지정 필터…

# Bookmarks menu.
menu-bookmarks-hint = 북마크 작업용 명령이 들어 있습니다.
menu-bookmarks-add = 북마크에 추가
menu-bookmarks-organize = 북마크 정리…

# Tools menu.
menu-tools-hint = 도구 명령이 들어 있습니다.
menu-tools-connect = 다른 Sourcerer에 연결…
menu-tools-disconnect = 다른 Sourcerer에서 연결 끊기
menu-tools-file-list-editor = 파일 목록 편집기…
menu-tools-index-maintenance = 색인 유지 관리
menu-tools-index-maintenance-hint = 색인 유지 관리 도구입니다.
menu-tools-verify-index = 색인 검증…
menu-tools-compact-index = 색인 압축…
menu-tools-rebuild-index = 색인 강제 재구축…
menu-tools-custom-extractor = 사용자 지정 추출기 관리자…
menu-tools-custom-extractor-hint = Wasm 샌드박스 사용자 지정 추출기를 관리합니다.
menu-tools-options = 옵션…

# Help menu.
menu-help-hint = 도움말 명령이 들어 있습니다.
menu-help-help = Freally Sourcerer 도움말
menu-help-search-syntax = 검색 구문
menu-help-regex-syntax = 정규식 구문
menu-help-audio-ref = 오디오 한정자 참조
menu-help-similarity-ref = 유사도 한정자 참조
menu-help-cli-options = 명령줄 옵션
menu-help-website = Freally Sourcerer 웹사이트
menu-help-check-updates = 업데이트 확인…
menu-help-sponsor = 후원 / 기부
menu-help-about = Freally Sourcerer 정보…

# Result column headers (short forms used in the table header row).
column-name = 이름
column-path = 경로
column-size = 크기
column-modified = 수정 날짜
column-type = 유형
column-ext = 확장자
column-sort-by = { $name } 기준 정렬
column-resize = { $name } 열 크기 조정

# Section subtitle bars used inside multiple settings panels.
section-behavior = 동작
section-rendering = 렌더링
section-status-bar = 상태 표시줄
section-display-format = 표시 형식
section-loading-priority = 로드 우선순위
section-compatibility = 호환성
section-storage = 저장소
section-index-fields = 색인 필드
section-maintenance = 유지 관리
section-logging = 로깅
section-tools = 도구
section-privacy = 개인정보
section-auto-update = 자동 업데이트 (+)
section-bind = 서버
section-lens = 렌즈
section-budgets = 예산
section-other = 기타
section-per-format-mode = 형식별 모드
section-loudness = 음량
section-tuning = 튜닝 (+)
section-minhash-lsh = MinHash + LSH 매개변수 (+)
section-top-level = 최상위
section-file-globs = 파일 glob
section-file-list-settings = 선택한 파일 목록 설정
section-editor-format = 편집기 + 형식 (E + +)
section-api-server = 연결한 PC
section-freally-extras = Freally Sourcerer 추가 기능 (+)
section-freally-additions = Freally Sourcerer 추가 항목 (+)
section-freally-extensions = Freally Sourcerer 확장 (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = 마지막 값 사용
opt-use-last-value-default = 마지막 값 사용(기본값)
opt-low = 낮음
opt-normal-default = 보통(기본값)
opt-high = 높음
opt-disabled = 사용 안 함
opt-off = 끄기
opt-on-battery = 배터리 사용 시
opt-always = 항상
opt-clamp-default = 고정(기본값)
opt-wrap = 줄 바꿈
opt-none = 없음
opt-strict-refuse = 엄격(손상 시 쿼리 거부)
opt-lenient-warn = 관대(경고하되 쿼리 실행)
opt-system-default = 시스템 기본값
opt-drag-select = 드래그 선택
opt-auto-binary = 자동(2진)
opt-auto-decimal = 자동(10진)

# Unit suffixes shown next to number inputs.
unit-days = 일
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = 즉시
opt-lazy-default = 지연(기본값)
opt-on = 켜기
opt-on-default = 켜기(기본값)
opt-all = 모두
opt-weekly = 매주
opt-monthly = 매월
opt-name-asc = 이름 오름차순
opt-name-desc = 이름 내림차순
opt-size-asc = 크기 오름차순
opt-size-desc = 크기 내림차순
opt-modified-asc = 수정 날짜 오름차순
opt-modified-desc = 수정 날짜 내림차순
opt-compact = 좁게
opt-comfortable = 넉넉하게
opt-details = 자세히
opt-thumbnails = 썸네일
opt-local-db-default = 로컬 데이터베이스(기본값)
opt-file-list = 파일 목록
opt-https-endpoint = HTTPS API 엔드포인트
opt-right-default = 오른쪽(기본값)
opt-bottom = 아래쪽
opt-or-and-default = OR > AND(기본값)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128(기본값)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = 트루 피크(4배 오버샘플링, 기본값)
opt-sample-peak = 샘플 피크
opt-auto-per-doc = 자동(문서별)
opt-log-error = Error
opt-log-warn = Warn
opt-log-info-default = Info(기본값)
opt-log-debug = Debug
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = 사본 { $count }개 · { $bytes }
dupe-group-same-contents = 내용 동일 · { $size }
status-comparing-contents = 내용 비교 중: { $total }개 중 { $done }개
status-file-list = 파일 목록: { $name }
status-file-list-truncated = 처음 5,000개 항목만 표시
refine-label = 결과 내
refine-input-label = 현재 결과 좁히기
refine-placeholder = 입력해 좁히고 Enter로 추가
refine-count = { $total }개 중 { $shown }개
refine-remove-chip = { $term } 필터 제거
refine-clear = 지우기
refine-close = 좁히기 막대 닫기
menu-search-within-results = 결과 내 검색
ctx-menu-label = 결과 동작
ctx-open = 열기
ctx-reveal = 파일 관리자에서 보기
ctx-view-hits = 문맥에서 일치 항목 보기
ctx-open-with = 연결 프로그램
ctx-open-with-none = 등록된 애플리케이션 없음
ctx-loading = 불러오는 중…
ctx-copy-contents = 내용 복사
ctx-copy-as-file = 파일로 복사
ctx-copy-path-list = 경로 목록 복사
ctx-quote-lines = 한 줄에 하나
ctx-quote-quoted = 따옴표로 감싸기
ctx-quote-space = 공백으로 구분
ctx-quote-escaped = 셸 이스케이프
ctx-terminal-here = 여기서 터미널 열기
ctx-delete = 삭제…
verb-failed = { $verb } 실패: { $error }
hitviewer-title = { $name }의 일치 항목
hitviewer-no-matches = 일치 항목 없음
hitviewer-match-position = { $total }개 중 { $current }번째
hitviewer-prev = 이전
hitviewer-next = 다음
hitviewer-loading = 추출 중…
hitviewer-extractor = { $id }(으)로 추출됨
hitviewer-truncated = 표시를 위해 문서를 잘랐습니다
hitviewer-keys = F3 다음 · Shift+F3 이전 · Esc 닫기
close = 닫기
toast-dismiss = 닫기
toast-file-list-opened = { $name } 열림 — 항목 { $count }개
toast-file-list-open-failed = 파일 목록을 열 수 없습니다: { $error }
toast-export-done = 결과 { $written }개를 { $format }(으)로 내보냈습니다
toast-export-lossy = 결과 { $total }개 중 { $written }개를 { $format }(으)로 내보냈습니다
toast-export-failed = 내보내기 실패: { $error }
toast-search-failed = 검색 실패: { $error }
toast-new-window-failed = 새 검색 창을 열 수 없습니다: { $error }
toast-settings-save-failed = 설정을 저장할 수 없습니다: { $error }
toast-settings-reset-failed = 기본값을 복원할 수 없습니다: { $error }
toast-index-root-failed = { $path }을(를) 색인에 추가할 수 없습니다: { $error }
report-button = 보고
report-unavailable = 보고 페이지를 열 수 없습니다.
report-crashed = 지난번에 Freally Sourcerer가 예기치 않게 종료되었습니다.
report-dismiss = 닫기
settings-privacy-reports = 버그 보고는 Freally Sourcerer에서 오류나 충돌이 발생했을 때만 제안됩니다. ‘보고’를 누르면 브라우저에서 freallyproducts.com의 보고 페이지가 열리고, 보고서에 담기는 내용이 그대로 표시됩니다. 앱에서 오류가 난 위치, 앱 버전, 운영체제가 담기며 파일 경로는 파일 이름만 남깁니다. 해당 페이지에서 직접 보내지 않는 한 아무것도 전송되지 않습니다.
logs-crash-drills = 충돌 보고서 점검
logs-simulate-crash = 충돌 보고서 시뮬레이션
logs-force-crash = 테스트 충돌 후 종료
updates-check-now = 지금 업데이트 확인
updates-checking = 확인 중…
updates-last-checked = 마지막 확인
updates-never-checked = 없음
updates-current = 최신 릴리스({ $current })를 사용 중입니다.
updates-available = 버전 { $version }을(를) 사용할 수 있습니다. 현재 { $current }입니다.
updates-confirm-title = 업데이트 설치
updates-confirm-body = Freally Sourcerer { $version }을(를) 사용할 수 있습니다.\n\n현재 { $current }입니다. Freally Sourcerer를 닫고 새 버전을 지금 설치할까요?
updates-confirm-yes = 예, 설치합니다
updates-confirm-no = 나중에
updates-installing = { $version }을(를) 내려받아 설치하는 중… Freally Sourcerer가 종료됩니다.
updates-failed = 업데이트 실패: { $error }
updates-notes-heading = 새로운 기능
toast-copied-paths = 경로 { $count }개를 복사했습니다
toast-copied-contents = { $name }의 내용을 복사했습니다
toast-copied-files = 파일 { $count }개를 복사했습니다
settings-node-custom-commands = 사용자 지정 명령
settings-custom-commands-hint = 여기에 추가한 명령은 결과의 오른쪽 클릭 메뉴에 나타납니다. 인수에 { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" }, { "{" }ext{ "}" }를 사용하세요.
settings-custom-commands-empty = 아직 사용자 지정 명령이 없습니다.
settings-custom-commands-unnamed = 이름 없는 명령
settings-custom-commands-name = 이름
settings-custom-commands-program = 프로그램
settings-custom-commands-args = 인수
settings-custom-commands-extensions = 다음 확장자에만
settings-custom-commands-add = 명령 추가
did-you-mean-label = 다음을 찾으셨나요
menu-search-match-phonetic = CJK 발음 일치

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = 색인 상태…
health-title = 색인 상태
health-loading = 색인 상태를 읽는 중…
health-all-good = 감시 중인 모든 위치가 최신입니다.
health-no-watched-roots = 아직 색인 중인 폴더가 없습니다.
health-col-volume = 위치
health-col-status = 상태
health-col-lag = 지연
health-col-last-event = 마지막 변경
health-col-applied = 적용됨
health-col-dropped = 누락됨
health-col-queue = 대기열
health-status-live = 실시간
health-status-scan-only = 검사만
health-lag-value = { $last } ms(최대 { $max } ms)
health-no-events-yet = 아직 변경 없음
health-never = 없음
health-ago = { $secs }초 전
health-legend = 지연은 디스크의 변경이 결과에 나타나기까지 걸리는 시간입니다. ‘적용됨’은 색인된 이벤트 수이며 괄호 안은 병합된 이벤트 수입니다.
health-extraction-untracked = 콘텐츠 추출 대기량은 아직 추적하지 않습니다.
health-extraction-backlog = 콘텐츠 추출 대기량: { $count }
health-fix-rebuild = 색인 다시 만들기
health-advice-journal-stream-reset = 운영체제가 { $root }의 변경 스트림을 버렸습니다. 그 사이의 변경은 색인에 없으며, 다시 만들면 복원됩니다.
health-advice-events-dropped = { $root }의 변경 { $count }건이 색인 속도보다 빠르게 도착해 누락되었습니다. 다시 만들면 복원됩니다.
health-advice-not-monitoring = { $root }의 변경이 추적되지 않아 결과는 폴더를 다시 검사할 때만 갱신됩니다.
health-advice-high-lag = { $root }의 변경이 결과에 나타나기까지 최대 { $count } ms가 걸립니다.
health-advice-queue-saturated = { $root }의 변경 대기열이 거의 가득 찼습니다({ $count }건 대기). 변경이 누락되기 시작할 수 있습니다.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = 오프라인 — { $name }
results-similarity-score = 유사도 { $score }
results-offline-badge-title = 이 파일이 있는 드라이브가 연결되어 있지 않습니다. 이 항목은 Freally Sourcerer가 보관 중인 해당 장치의 카탈로그에서 나온 것입니다.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = 실행 취소
menu-edit-redo = 다시 실행
menu-edit-bulk-rename = 이름 바꾸기…
rename-title = 선택한 { $count }개 이름 바꾸기
rename-find = 찾기
rename-replace = 바꿀 내용
rename-use-regex = 정규식
rename-ignore-case = 대소문자 무시
rename-part = 적용 대상
rename-part-stem = 확장자를 제외한 이름
rename-part-full = 전체 파일 이름
rename-case = 대소문자
rename-case-none = 변경 없음
rename-case-lower = 소문자
rename-case-upper = 대문자
rename-case-title = 단어 첫 글자 대문자
rename-counter-start = 번호 시작
rename-hint = { "{" }n{ "}" }은 번호를, { "{" }n:03{ "}" }은 자릿수를 채웁니다. 정규식에서는 $1로 캡처 그룹을 넣습니다.
rename-col-before = 이전
rename-col-after = 이후
rename-col-status = 상태
rename-status-ok = 이름이 바뀝니다
rename-status-unchanged = 변경 없음
rename-status-invalid = 잘못된 이름
rename-status-collision = 두 파일의 이름이 같아집니다
rename-status-exists = 같은 이름의 파일이 이미 있습니다
rename-invalid-empty = 이름이 비게 됩니다
rename-invalid-path-separator = 이름에 폴더 구분 기호를 쓸 수 없습니다
rename-invalid-dot-name = 이름을 . 또는 ..로 할 수 없습니다
rename-invalid-forbidden-character = 사용할 수 없는 문자가 있습니다
rename-invalid-reserved-name = 운영체제가 예약한 이름입니다
rename-invalid-bad-pattern = 검색 패턴이 올바르지 않습니다
rename-summary = { $count }개 파일의 이름이 바뀝니다.
rename-blocked = 표시된 행을 먼저 수정하세요. 그때까지 아무것도 변경되지 않습니다.
rename-apply = 이름 바꾸기
rename-toast-done = { $count }개 파일의 이름을 바꿨습니다
rename-nothing-selected = 먼저 결과를 선택하세요.
ops-toast-undone = 실행 취소됨 — { $count }개 파일 복원
ops-toast-redone = 다시 실행됨 — { $count }개 파일 이름 재변경
about-portable-on = 휴대용 모드가 켜져 있습니다
about-portable-hint = 색인, 설정, 북마크가 이 폴더에 유지됩니다. 이 컴퓨터에는 아무것도 기록되지 않습니다.
settings-results-natural-sort = 자연 정렬 (file10보다 file2 먼저)
menu-search-ignore-punctuation = 문장 부호 무시
menu-search-ignore-whitespace = 공백 무시
regex-builder-title = 정규식 작성기
regex-builder-placeholder = 패턴을 입력하세요. 예: ^report-\d+
regex-builder-match-count = 표시된 { $total }개 이름 중 { $matched }개 일치
regex-builder-no-results = 먼저 검색하세요 — 작성기는 화면에 보이는 이름으로 패턴을 시험합니다.
regex-builder-cheatsheet = 요약표
regex-builder-flavor-note = Rust 문법입니다. 역참조와 전방·후방 탐색은 검색 엔진이 지원하지 않습니다.
regex-builder-use = 이 패턴 사용
regex-cheat-any = 임의의 한 문자
regex-cheat-classes = 숫자, 단어 문자, 공백
regex-cheat-set = 집합 중 하나, 또는 집합에 없는 것
regex-cheat-repeat = 0회 이상, 1회 이상, 선택
regex-cheat-count = 정확히, 최소, 또는 범위
regex-cheat-anchor = 이름의 시작과 끝
regex-cheat-alt = 둘 중 하나
regex-cheat-inline-flag = 여기서부터 대소문자 무시
regex-cheat-noncapturing = 캡처 없이 묶기
regex-cheat-escape = 특수 문자 이스케이프
quicklook-title = 큰 미리보기
quicklook-position = { $total }개 중 { $at }번째
quicklook-hint = 화살표 키로 결과 이동 · 스페이스 또는 Esc로 닫기
quicklook-open-native = macOS 훑어보기로 열기
menu-view-sidebar = 사이드바
sidebar-title = 사이드바
sidebar-bookmarks = 북마크
sidebar-filters = 필터
sidebar-volumes = 볼륨
sidebar-recent = 최근 검색
sidebar-no-bookmarks = 아직 북마크가 없습니다
sidebar-no-volumes = 색인된 볼륨이 없습니다
sidebar-no-recent = 아직 없습니다
sidebar-clear-recent = 지우기
menu-tools-permission-health = 권한 상태…
permissions-title = 권한 상태
permissions-all-clear = 색인하도록 지정한 항목은 모두 읽을 수 있었습니다.
permissions-summary = 접근이 거부되어 { $denied }개 폴더를 읽지 못했고, { $other }개는 다른 이유로 실패했습니다. 그 안의 파일은 색인에 없으며 결과에도 나타나지 않습니다.
permissions-truncated = { $dropped }개가 더 집계되었지만 목록에는 없습니다.
permissions-how-to-fix = 해결 방법
permissions-by-volume = 위치
permissions-group-counts = 거부 { $denied } · 기타 { $other }
permissions-macos-granted = Freally Sourcerer에는 이미 전체 디스크 접근 권한이 있습니다. 아래 폴더는 다른 이유로 보호되고 있으니 소유자와 권한을 확인하세요.
permissions-macos-steps = 전체 디스크 접근을 허용하기 전까지 macOS가 이 폴더를 보호합니다. 개인정보 보호 및 보안 → 전체 디스크 접근을 열고 Freally Sourcerer를 켠 다음, Freally Sourcerer를 종료했다가 다시 열고 재검색하세요.
permissions-macos-open-settings = 전체 디스크 접근 설정 열기
permissions-macos-undetermined = 전체 디스크 접근이 이미 허용되었는지 확인하지 못했습니다. 원인이 다를 수 있습니다.
permissions-linux-steps = 현재 사용자로는 이 경로를 읽을 수 없습니다. 폴더의 소유자와 모드를 확인하거나, 계정이 통과할 수 있는 권한으로 파일 시스템을 마운트하세요. 시스템 전역 경로를 색인하려면 데몬을 상승된 권한으로 실행해야 할 수 있습니다.
permissions-windows-steps = Windows 접근 규칙이 이 계정을 거부합니다. 폴더의 속성 → 보안에서 어떤 규칙이 적용되는지 확인하거나, 읽을 수 있는 사용자로 색인 서비스를 실행하세요.
permissions-generic-steps = 운영체제가 이 경로 읽기를 거부했습니다. 권한을 확인하세요.
status-paths-skipped = 폴더 { $count }개 건너뜀
media-open-externally = 시스템 재생기로 열기
media-play-pause = 재생 또는 일시정지
media-seek = 탐색
media-loop = 반복
media-volume = 음량

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — 속성 렌즈. 속성 이름은 레지스트리 키에서 파생되며 번역되지 않습니다.
lens-property = 속성
settings-lp-blurb = 이미지 크기, EXIF, 문서 작성자, 바이너리 아키텍처 같은 컨테이너 헤더를 검색이 처음 물어볼 때 읽고, 파일이 바뀔 때까지 답을 캐시합니다.
settings-lp-enable = 속성 렌즈 사용
settings-lp-budget = 파일당 추출 시간 한도
section-lp-groups = 속성 그룹
section-lp-columns = 열
settings-lp-auto-layouts = 유형 필터를 하나만 고르면 열을 자동으로 전환
section-lp-sqlite = SQLite 데이터베이스
settings-lp-sqlite-blurb = 테이블과 열 이름은 항상 색인됩니다. 행 내용은 이 항목을 켜야만 색인됩니다 — 다운로드 폴더의 데이터베이스는 누군가의 앱 데이터입니다.
settings-lp-sqlite-rows = 텍스트 열의 처음 행을 색인
column-add = 열 추가
column-remove = { $name } 열 제거
stats-title = 결과 통계
stats-open-hint = 이 결과의 통계 보기
stats-loading = 요약하는 중…
stats-failed = 이 결과를 요약할 수 없습니다: { $error }
stats-truncated = 처음 200,000개를 셌습니다. 아래 숫자는 모두 최솟값입니다.
stats-files = 파일
stats-folders = 폴더
stats-total-bytes = 전체 크기
stats-dupe-groups = 중복 그룹
stats-dupe-freed = 그룹마다 하나씩 남기면 확보되는 공간
stats-extremes = 최대·최소
stats-largest = 가장 큼
stats-oldest = 가장 오래됨
stats-newest = 가장 최근
stats-by-kind = 종류별
stats-by-extension = 확장자별
yes = 예
no = 아니요

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = 너비
property-height = 높이
property-dimensions = 크기
property-aspect-ratio = 가로세로 비율
property-orientation = 방향
property-megapixels = 메가픽셀
property-bit-depth = 비트 심도
property-color-space = 색 공간
property-has-alpha = 투명도 있음
property-animated = 애니메이션
property-frame-count = 프레임 수
property-progressive = 프로그레시브
property-icc-profile = ICC 프로필
property-date-taken = 촬영 날짜
property-camera-make = 카메라 제조사
property-camera-model = 카메라 모델
property-iso = ISO
property-aperture = 조리개
property-focal-length = 초점 거리
property-flash = 플래시
property-has-gps = GPS 있음
property-video-codec = 비디오 코덱
property-container = 컨테이너
property-duration = 재생 시간
property-resolution = 해상도
property-framerate = 프레임 속도
property-video-bitrate = 비디오 비트레이트
property-audio-tracks = 오디오 트랙
property-subtitle-tracks = 자막 트랙
property-author = 작성자
property-title = 제목
property-subject = 주제
property-keywords = 키워드
property-page-count = 페이지 수
property-word-count = 단어 수
property-created-with = 작성 프로그램
property-binary-type = 바이너리 형식
property-product-name = 제품 이름
property-company = 회사
property-file-version = 파일 버전
property-product-version = 제품 버전
property-signature = 서명
property-publisher = 게시자
property-package-name = 패키지 이름
property-package-version = 패키지 버전
property-package-arch = 패키지 아키텍처
property-package-vendor = 패키지 공급자
property-package-format = 패키지 형식
property-bundle-id = 번들 ID
property-link-target = 바로 가기 대상
property-link-args = 바로 가기 인수
property-link-type = 바로 가기 형식
property-broken-link = 끊어진 바로 가기
property-entry-count = 항목 수
property-compression-ratio = 압축률
property-encrypted-archive = 암호화된 압축 파일
property-multi-volume = 분할 압축
property-uncompressed-size = 압축 해제 크기
property-font-family = 글꼴 패밀리
property-font-style = 글꼴 스타일
property-font-weight = 글꼴 두께
property-glyph-count = 글리프 수
property-font-scripts = 문자 체계
property-font-embedding = 포함
property-from = 보낸 사람
property-mail-to = 받는 사람
property-mail-date = 보낸 날짜
property-attachment-count = 첨부 파일 수
property-message-count = 메시지 수
property-table-count = 테이블 수
property-table-names = 테이블 이름
property-column-names = 열 이름
property-row-count = 행 수
property-artist = 아티스트
property-album-artist = 앨범 아티스트
property-album = 앨범
property-genre = 장르
property-year = 연도
property-track = 트랙 번호
property-composer = 작곡가
property-loop = 루프
property-root-note = 루트 음
property-tempo = 템포
property-beats = 비트 수

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = 최종 사용자 라이선스 계약
eula-version = 버전 { $version }
eula-intro = 아래 계약을 검토하세요. Freally Sourcerer를 사용하려면 먼저 동의해야 합니다.
eula-scroll-hint = 끝까지 스크롤하면 "동의함"이 활성화됩니다.
eula-thanks = 읽어 주셔서 감사합니다.
eula-agree = 동의함
eula-decline = 거부 후 종료
eula-error = 동의를 저장할 수 없습니다: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = 최소화
titlebar-maximize = 최대화
titlebar-restore = 이전 크기로 복원
titlebar-close = 닫기

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = { $name } 미리보기
peek-play = 재생

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = 태그…
ctx-note = 메모…
ctx-add-to-collection = 컬렉션에 추가
ctx-new-collection = 새 컬렉션…
ctx-remove-from-collection = 컬렉션에서 빼기
tags-title-one = { $name } 태그
tags-title-many = 파일 { $count }개의 태그
tags-none = 아직 태그가 없습니다.
tags-remove = { $tag } 빼기
tags-keep = { $tag } 유지
tags-add-label = 태그 추가
tags-add-placeholder = 업무, 긴급
tags-hint = 태그는 쉼표로 구분합니다. 태그는 색인 옆에 보관되며 파일에는 절대 기록되지 않습니다.
note-title = { $name } 메모
note-label = 메모
note-hint = 메모를 비우면 메모가 지워집니다.
collection-new-title = 새 컬렉션
collection-rename-title = { $name } 이름 바꾸기
collection-name-label = 이름
collection-name-quote = 이름에 큰따옴표를 넣을 수 없습니다.
collection-delete-confirm = 컬렉션 { $name }을(를) 삭제할까요? 파일은 그대로 남습니다.
sidebar-collections = 컬렉션
sidebar-no-collections = 아직 없음: 결과를 마우스 오른쪽 버튼으로 클릭한 뒤 컬렉션에 추가를 선택하세요.
sidebar-collection-rename = { $name } 이름 바꾸기
sidebar-collection-delete = { $name } 삭제
annotation-failed = 저장하지 못함: { $error }
toast-tags-saved-one = 태그를 저장했습니다
toast-tags-saved-many = 파일 { $count }개의 태그를 저장했습니다
toast-note-saved = 메모를 저장했습니다
toast-note-removed = 메모를 지웠습니다
toast-added-to-collection = { $name }에 { $count }개 추가
toast-removed-from-collection = { $name }에서 { $count }개 뺌
toast-collection-renamed = 새 이름: { $name }
toast-collection-deleted = { $name } 삭제함

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = 매크로 정리…
macros-title = 매크로
macros-hint = 매크로는 검색을 대신합니다. 여기서 이름을 붙인 뒤 검색에 이름과 콜론을 입력하세요(예: work:). 값을 하나 받으려면 검색에 $1$을 쓰세요(예: by:lovelace).
macros-empty = 아직 매크로가 없습니다.
macros-name = 이름
macros-add = 추가
macros-save = 저장
macros-edit = 편집
macros-refused = 저장되지 않음: { $reason }
macros-query = 검색

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = 스냅샷 저장…
menu-search-snapshots = 스냅샷…
snapshots-title = 스냅샷
snapshots-save-label = 화면의 검색을 다음 이름으로 저장
snapshots-save = 스냅샷 저장
snapshots-empty = 아직 스냅샷이 없습니다.
snapshots-meta = 파일: { $count } · 찍은 날짜 { $date }
snapshots-compare = 현재와 비교
snapshots-since = ‘{ $name }’ 이후
snapshots-added = 추가됨: { $count }
snapshots-gone = 사라짐: { $count }
snapshots-changed = 변경됨: { $count }
snapshots-unchanged = 그 뒤로 바뀐 것이 없습니다.
snapshots-refused = 수행하지 못함: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = 이 검색 감시…
monitors-title = 감시
monitors-add-label = 화면의 검색을 다음 이름으로 감시
monitors-add = 감시
monitors-empty = 아직 감시가 없습니다.
monitors-new-count = 새 항목: { $count }
monitors-paused = 개인정보 보호 모드가 켜져 있는 동안 일시 중지됨
monitors-open = 열기
monitors-opened = 마지막으로 본 뒤 새 항목: { $count }
monitors-none-new = 마지막으로 본 뒤 새로운 것이 없습니다.
monitors-refused = 수행하지 못함: { $reason }
monitors-toast = { $name }: 새 항목 { $count }
sidebar-monitors = 감시
sidebar-no-monitors = 감시 없음

## Build 9 (TASK-053): file hashes
checksum-ask = 이 체크섬을 찾으려면 파일 { $files }개({ $size })를 읽습니다. 지금 읽을까요?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = 검색
tui-hint = ↑↓ 이동 · Tab 다음 렌즈 · Enter 경로 출력 · Esc 종료
tui-type-to-search = 입력하여 검색
tui-searching = 검색 중…
tui-no-matches = 일치 항목 없음
tui-error = 인덱서가 응답하지 않았습니다: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = 카탈로그
catalogues-hint = Sourcerer가 색인한 모든 드라이브입니다. 연결 여부와 관계없습니다. 분리한 드라이브의 파일도 계속 찾을 수 있으며, 드라이브를 구분하려면 카탈로그 이름을 바꾸고, 다시 연결하지 않을 드라이브는 잊습니다.
catalogues-empty = 아직 색인된 드라이브가 없습니다.
catalogues-online = 연결됨
catalogues-offline = 연결 안 됨
catalogues-name = 이름
catalogues-rename = 이름 바꾸기
catalogues-mount = 마운트 위치
catalogues-last-seen = 마지막으로 확인
catalogues-holds = 포함
catalogues-totals = 파일: { $files } · { $size }
catalogues-forget = 잊기…
catalogues-forget-plugged-in = 연결된 드라이브는 잊을 수 없습니다.
catalogues-forget-confirm = “{ $name }”을(를) 잊을까요? 그 파일들이 Sourcerer 색인에서 빠집니다(파일: { $files }, { $size }). 드라이브의 파일은 건드리지 않습니다. 다시 연결하면 새로 색인됩니다.
catalogues-forgotten = “{ $name }”을(를) 잊었습니다(파일: { $files }).
catalogues-failed = 카탈로그를 바꾸지 못했습니다: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = 접근성
a11y-hint = 의미를 담은 색은 선택한 모드에 맞게 다시 칠해지며, 모든 의미에는 단어나 표시도 함께 붙습니다.
a11y-color-vision = 색각
a11y-color-vision-none = 표준
a11y-color-vision-red-green = 적록
a11y-color-vision-blue-yellow = 청황
a11y-color-vision-mono = 흑백
a11y-contrast = 대비
a11y-contrast-system = 시스템 설정 따르기
a11y-contrast-normal = 보통
a11y-contrast-high = 높음
a11y-motion = 움직임
a11y-motion-system = 시스템 설정 따르기
a11y-motion-on = 줄이기
a11y-motion-off = 전체
a11y-text-size = 글자 크기

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = 같은 홈 네트워크에 있는 다른 PC에서 이 PC의 인덱스를 검색하게 합니다. 파일과 폴더의 이름, 위치, 크기, 날짜만 보이며 파일 안의 내용은 절대 보이지 않습니다. 토큰을 가진 사설 네트워크 주소의 PC만 들어올 수 있습니다. 켜기 전까지는 아무것도 수신하지 않으며, 네트워크에 아무것도 알리지 않습니다.
lan-enable = 다른 PC가 이 PC를 검색하도록 허용
lan-listening = { $address }에서 수신 중입니다.
lan-not-listening = 수신하지 않음: { $error }
lan-off = 꺼짐: 아무것도 수신하지 않습니다.
lan-started = 이제 다른 PC가 이 PC를 검색할 수 있습니다.
lan-fingerprint = 이 PC의 인증서 (다른 PC가 처음 연결할 때 같은 인증서를 표시합니다):
lan-token-section = 토큰
lan-token-once = 토큰은 이번 한 번만 표시됩니다. 다른 PC로 복사하세요:
lan-token-copy = 토큰 복사
lan-token-copied = 토큰을 복사했습니다.
lan-token-kept = 토큰이 설정되어 있습니다. 만들 때만 표시됩니다. 다시 필요하면 새로 만드세요 (이전 토큰은 더 이상 작동하지 않습니다).
lan-token-none = 처음 켤 때 토큰이 만들어집니다.
lan-token-made = 새 토큰을 만들었습니다. 이전 토큰은 더 이상 작동하지 않습니다.
lan-failed = 실패: { $error }
lan-remotes-intro = 이 PC가 연결한 PC와 각 PC가 처음 보여 준 인증서입니다. 상대가 새 인증서를 만든 뒤 처음부터 다시 연결하려면 그 PC를 잊으세요.
lan-remotes-none = 아직 없습니다. 도구 › 다른 Sourcerer에 연결…로 연결합니다.
lan-remotes-forget = 잊기
lan-remotes-forget-named = { $name } 잊기
lan-remotes-searched = 지금 검색 중
connect-title = 다른 Sourcerer에 연결
connect-address = 주소:
connect-token = 토큰:
connect-hint = 홈 네트워크에 있는 다른 PC의 주소(예: 192.168.1.20, 7437이 아니면 :포트 추가)와 그 PC의 옵션 › 다른 PC에서 검색에 표시된 토큰입니다. 전에 연결한 PC라면 토큰을 비워 두세요.
connect-go = 연결
connect-trust-question = 이 인증서가 응답했습니다. 그 PC의 옵션 › 다른 PC에서 검색에 있는 인증서와 비교하고, 일치할 때만 연결하세요:
connect-trust = 일치합니다: 연결
connect-connected = 이제 { $name }을(를) 검색합니다.
connect-error-address = 주소가 아닙니다.
connect-error-unreachable = 연결할 수 없습니다: { $error }
connect-error-changed = 지난번 연결 이후 인증서가 바뀌었습니다. 그 PC가 새 인증서를 만들었다면 옵션 › 다른 PC에서 잊은 뒤 다시 연결하세요.
connect-error-token = 토큰이 거부되었습니다.
connect-error-tries = 잘못된 토큰이 너무 많습니다. 1분 뒤에 다시 시도하세요.
connect-error-not-connected = 다른 PC에 연결되어 있지 않습니다.
connect-error-refused = 거부됨: { $error }
results-remote-badge = { $name }에 있음
results-remote-badge-title = 다른 PC에서 찾음: 이 PC가 아니라 그 PC에서 열립니다
remote-open-there = { $name }은(는) { $pc }에 있습니다. 그 PC에서 여세요.
