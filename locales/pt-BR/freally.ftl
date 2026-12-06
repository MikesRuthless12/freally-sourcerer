# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Uma busca. Todas as fontes. Todos os sistemas.
window-title = Freally Sourcerer
search-placeholder = Pesquisar…
about-version = Versão { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Pronto
status-indexed = Indexado ({ $count } arquivos)
status-indexing = Indexando… { $done }/{ $total }
status-paused = Pausado
status-error = Erro
status-result-count-one = { $count } resultado
status-result-count-many = { $count } resultados
status-selection = · { $count } selecionado(s)
status-selection-size = Selecionado: { $size }
status-query-timing = Consulta: { $ms } ms
status-endpoint-local = Banco de dados local
status-endpoint-remote = Pesquisando em { $name }

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-search = Pesquisar
menu-bookmarks = Favoritos
menu-tools = Ferramentas
menu-help = Ajuda

theme-system = Sistema
theme-light = Claro
theme-dark = Escuro

lens-filename = Nome do arquivo
lens-content = Conteúdo
lens-audio = Áudio
lens-similarity = Similaridade
lens-similarity-section = Talvez você procure

parse-error-empty = Digite uma consulta para começar.
parse-error-unknown = Sintaxe não reconhecida aqui.

action-open = Abrir
action-reveal = Mostrar na pasta
action-copy-path = Copiar caminho
action-copy-name = Copiar nome
action-delete = Excluir

quick-filter-audio = Áudio
quick-filter-video = Vídeo
quick-filter-image = Imagem
quick-filter-document = Documento
quick-filter-executable = Executável
quick-filter-archive = Compactado

wizard-title = Bem-vindo ao Freally Sourcerer
wizard-step-roots = Escolha o que indexar
wizard-step-hotkey = Escolha uma tecla de atalho global
wizard-step-locale = Escolha seu idioma
wizard-step-theme = Escolha um tema
wizard-finish = Concluir

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Opções
settings-search-placeholder = Pesquisar opções…
settings-restore-defaults = Restaurar padrões
settings-ok = OK
settings-cancel = Cancelar
settings-apply = Aplicar

# Tree nav groups (PRD §8.1.1).
settings-group-general = Geral
settings-group-indexes = Índices
settings-group-lenses = Lentes
settings-group-network = Rede

# Tree nav leaves.
settings-node-ui = Interface
settings-node-home = Início
settings-node-search = Pesquisa
settings-node-results = Resultados
settings-node-view = Exibição
settings-node-context-menu = Menu de contexto
settings-node-fonts-colors = Fontes e cores
settings-node-keyboard = Teclado
settings-node-history = Histórico
settings-node-indexes-top = (nível superior)
settings-node-volumes = Volumes
settings-node-folders = Pastas
settings-node-file-lists = Listas de arquivos
settings-node-exclude = Excluir
settings-node-https-server = Pesquisar de outro PC
settings-node-etp-api = Outros PCs
settings-node-privacy = Privacidade e atualizações
settings-node-logs = Logs e depuração
settings-node-backup = Backup, exportação, redefinição
settings-node-locale = Idioma
settings-node-about = Sobre

# §8.2 General → UI.
settings-ui-theme = Tema
settings-ui-run-bg = Executar em segundo plano
settings-ui-run-bg-hint = Fechar a janela mantém o Sourcerer rodando na bandeja (é preciso o ícone da bandeja para voltar); Arquivo › Sair o encerra.
settings-ui-show-tray = Mostrar ícone na bandeja / barra de menus
settings-ui-single-click-tray = Clique único na bandeja / barra de menus
settings-ui-new-window-from-tray = Abrir nova janela pelo ícone da bandeja
tray-show = Mostrar Freally Sourcerer
settings-ui-new-window-on-launch = Abrir nova janela ao iniciar o Freally Sourcerer
settings-ui-search-as-you-type = Pesquisar enquanto digita
settings-ui-select-on-mouse-click = Selecionar pesquisa ao clicar com o mouse
settings-ui-focus-on-activate = Focar na pesquisa ao ativar
settings-ui-full-row-select = Selecionar linha inteira
settings-ui-single-click-open = Abrir com clique único
settings-ui-underline-titles = Sublinhar títulos dos ícones
settings-ui-row-density = Densidade dos resultados
settings-ui-row-density-compact = Compacta (32 px)
settings-ui-row-density-comfortable = Confortável (44 px)
settings-ui-show-timing-badges = Mostrar selos de tempo por lente
settings-ui-anim-crossfade = Transição animada entre temas

# §8.3 General → Home.
settings-home-match-case = Diferenciar maiúsculas de minúsculas
settings-home-match-whole-word = Coincidir palavra inteira
settings-home-match-path = Coincidir caminho
settings-home-match-diacritics = Coincidir acentos
settings-home-match-regex = Coincidir regex
settings-home-search = Pesquisar (consulta padrão personalizada)
settings-home-filter = Filtrar
settings-home-sort = Ordenar
settings-home-view = Exibir
settings-home-index = Indexar
settings-home-default-lens-visibility = Visibilidade padrão das lentes
settings-home-default-lens-result-limits = Limites padrão de resultados por lente

# §8.4 General → Search.
settings-search-fast-ascii = Pesquisa ASCII rápida
settings-search-mp-sep = Coincidir caminho quando um termo contém um separador de caminho
settings-search-mw-fn = Coincidir nome de arquivo inteiro ao usar curingas
settings-search-lit-ops = Permitir operadores literais
settings-search-paren = Permitir agrupamento com parênteses
settings-search-env = Expandir variáveis de ambiente
settings-search-fwd-slash = Substituir barras por contrabarras
settings-search-precedence = Precedência de operadores
settings-search-strict-everything = Modo de sintaxe estrita do Everything
settings-search-auto-regex = Detectar regex automaticamente
settings-search-mod-comp = Conclusão de modificadores
settings-search-parse-tree = Mostrar árvore de análise ao passar o mouse

# §8.5 General → Results.
settings-results-hide-empty = Ocultar resultados quando a pesquisa estiver vazia
settings-results-clear-on-search = Limpar seleção ao pesquisar
settings-results-close-on-execute = Fechar janela ao executar
settings-results-dbl-path = Abrir caminho com clique duplo na coluna de caminho
settings-results-auto-scroll = Rolar a exibição automaticamente
settings-results-dquote-copy = Copiar entre aspas duplas como caminho
settings-results-no-ext-rename = Não selecionar a extensão ao renomear
settings-results-sort-date-desc = Ordenar por data decrescente primeiro
settings-results-sort-size-desc = Ordenar por tamanho decrescente primeiro
settings-results-list-focus = Foco na lista de resultados
settings-results-icon-prio = Prioridade de carregamento de ícones
settings-results-thumb-prio = Prioridade de carregamento de miniaturas
settings-results-ext-prio = Prioridade de carregamento de informações estendidas
settings-results-group-by-lens = Agrupar resultados por lente
settings-results-snippet-inline = Mostrar prévia do trecho em linha

# §8.6 General → View.
settings-view-double-buffer = Buffer duplo
settings-view-alt-rows = Cor alternada das linhas
settings-view-row-mouseover = Destacar linha ao passar o mouse
settings-view-highlight-terms = Destacar termos pesquisados
settings-view-status-show-selected = Mostrar item selecionado na barra de status
settings-view-rc-with-sel = Mostrar a contagem de resultados com a contagem da seleção
settings-view-status-show-size = Mostrar tamanho na barra de status
settings-view-tooltips = Mostrar dicas de ferramenta
settings-view-update-on-scroll = Atualizar a exibição imediatamente após rolar
settings-view-size-format = Formato de tamanho
settings-view-selection-rect = Retângulo de seleção
settings-view-audio-badges = Mostrar selos de LUFS / codec / duração nas linhas de áudio
settings-view-similarity-score = Mostrar pontuação de similaridade nas linhas de similaridade
settings-view-preview-pane = Painel de prévia
settings-view-hover-preview = Mostrar uma prévia ao passar o mouse
settings-view-hover-delay = A prévia ao passar o mouse abre após
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = A prévia ao passar o mouse toca o som

# §8.7 General → Context Menu.
settings-context-menu-visibility = Visibilidade
settings-context-menu-show = Mostrar
settings-context-menu-shift = Mostrar apenas com Shift pressionado
settings-context-menu-hide = Ocultar
settings-context-menu-command = Macro de comando
settings-context-menu-open-folders = Abrir (pastas)
settings-context-menu-open-files = Abrir (arquivos)
settings-context-menu-open-path = Abrir caminho
settings-context-menu-explore = Explorar
settings-context-menu-explore-path = Explorar caminho
settings-context-menu-copy-name = Copiar nome para a área de transferência
settings-context-menu-copy-path = Copiar caminho para a área de transferência
settings-context-menu-copy-full-name = Copiar nome completo para a área de transferência
settings-context-menu-reveal = Mostrar no Freally Sourcerer
settings-context-menu-send-to = Enviar para o Freally Sourcerer (caminho)

# §8.8 General → Fonts & Colors.
settings-fc-font = Fonte
settings-fc-size = Tamanho
settings-fc-state-normal = Normal
settings-fc-state-highlighted = Destacado
settings-fc-state-current-sort = Ordenação atual
settings-fc-state-current-sort-h = Ordenação atual (destacada)
settings-fc-state-selected = Selecionado
settings-fc-state-selected-h = Selecionado (destacado)
settings-fc-state-inactive-selected = Selecionado inativo
settings-fc-state-inactive-selected-h = Selecionado inativo (destacado)
settings-fc-foreground = Primeiro plano
settings-fc-background = Plano de fundo
settings-fc-bold = Negrito
settings-fc-italic = Itálico
settings-fc-default = Padrão
settings-fc-per-lens-accent = Cor de destaque por lente
settings-fc-theme-inherit = Inverter cores personalizadas automaticamente ao trocar de tema

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Tecla de atalho global
settings-keyboard-hotkey-unavailable = { $chord } não pode ser usado: outro programa ou o sistema já o usa.
settings-keyboard-new-window = Tecla de atalho para nova janela
settings-keyboard-show-window = Tecla de atalho para mostrar janela
settings-keyboard-toggle-window = Tecla de atalho para alternar janela
settings-keyboard-show-commands = Mostrar comandos contendo
settings-keyboard-add-chord = + Adicionar combinação
settings-keyboard-remove-chord = Remover

# §8.10 History.
settings-history-search-enable = Ativar histórico de pesquisa
settings-history-search-keep = Manter histórico de pesquisa por { $days } dias
settings-history-run-enable = Ativar histórico de execução
settings-history-run-keep = Manter histórico de execução por { $days } dias
settings-history-clear-now = Limpar agora
settings-history-privacy-mode = Modo de privacidade
settings-history-per-lens = Histórico por lente

# §8.11 Indexes (top-level).
settings-ix-database-location = Local do banco de dados
settings-ix-multiuser = Nome do arquivo do banco de dados multiusuário
settings-ix-compress = Compactar banco de dados
settings-ix-recent-changes = Indexar alterações recentes
settings-ix-file-size = Indexar tamanho do arquivo
settings-ix-fast-size-sort = Ordenação rápida por tamanho
settings-ix-folder-size = Indexar tamanho da pasta
settings-ix-fast-folder-size-sort = Ordenação rápida por tamanho da pasta
settings-ix-date-created = Indexar data de criação
settings-ix-fast-date-created = Ordenação rápida por data de criação
settings-ix-date-modified = Indexar data de modificação
settings-ix-fast-date-modified = Ordenação rápida por data de modificação
settings-ix-date-accessed = Indexar data de acesso
settings-ix-fast-date-accessed = Ordenação rápida por data de acesso
settings-ix-attributes = Indexar atributos
settings-ix-fast-attributes = Ordenação rápida por atributos
settings-ix-fast-path-sort = Ordenação rápida por caminho
settings-ix-fast-extension-sort = Ordenação rápida por extensão
settings-ix-force-rebuild = Forçar reconstrução
settings-ix-compact = Compactar índice
settings-ix-verify = Verificar índice
settings-ix-integrity-policy = Política de integridade do índice
settings-ix-memory-budget = Orçamento de memória do indexador
settings-ix-throttle = Limitação da indexação em segundo plano

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Incluir automaticamente novos volumes fixos
settings-vol-auto-removable = Incluir automaticamente novos volumes removíveis
settings-vol-detected = Volumes detectados
settings-vol-include = Incluir no índice
settings-vol-include-only = Incluir apenas (glob/regex)
settings-vol-enable-usn = Ativar diário USN
settings-vol-enable-fsevents = Ativar fluxo FSEvents
settings-vol-enable-inotify = Ativar inotify (ou fanotify se elevado)
settings-vol-buffer = Tamanho do buffer do diário (KB)
settings-vol-allocation-delta = Delta de alocação (KB)
settings-vol-load-recent = Carregar alterações recentes do diário ao iniciar
settings-vol-monitor = Monitorar alterações
settings-vol-recreate-journal = Recriar diário
settings-vol-reset-stream = Redefinir fluxo FSEvents
settings-vol-upgrade-fanotify = Atualizar para fanotify (polkit)
settings-vol-remove = Remover

# §8.13 Indexes → Folders.
settings-folders-watched = Pastas monitoradas
settings-folders-add = Adicionar…
settings-folders-rescan-now = Reverificar agora
settings-folders-rescan-all = Reverificar tudo agora
settings-folders-monitor = Tentar monitorar alterações
settings-folders-buffer = Tamanho do buffer
settings-folders-rescan-on-full = Reverificar quando o buffer encher

# §8.14 Indexes → File Lists.
settings-flists-add = Adicionar…
settings-flists-monitor = Monitorar alterações
settings-flists-editor = Editor de listas de arquivos…
settings-flists-format = Formato da lista de arquivos
settings-flists-format-text = Texto (um caminho por linha)
settings-flists-format-json = JSON (com metadados)
settings-flists-format-srcb = Pacote do Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Excluir arquivos e pastas ocultos
settings-exclude-system = Excluir arquivos e pastas do sistema
settings-exclude-list-en = Ativar lista de exclusão
settings-exclude-folders = Excluir pastas
settings-exclude-include-only-files = Incluir apenas arquivos (glob)
settings-exclude-files = Excluir arquivos (glob)
settings-exclude-os-recommended = Aplicar exclusões recomendadas pelo sistema
settings-exclude-by-class = Excluir por classe de extensão

# §8.16 Lenses → Filename.
settings-lf-trigram = Agressividade do pré-filtro de trigramas
settings-lf-suffix-mem = Orçamento de memória do vetor de sufixos
settings-lf-wildcard-limit = Limite de expansão de curingas
settings-lf-regex-timeout = Tempo limite do regex

# §8.17 Lenses → Content.
settings-lc-enable = Ativar lente de conteúdo
settings-lc-time-budget = Orçamento de tempo por documento
settings-lc-mem-ceiling = Limite de memória por documento
settings-lc-snippet-len = Tamanho do trecho
settings-lc-stop-words = Idioma das palavras vazias
settings-lc-re-extract = Reextrair ao alterar configurações
settings-lc-verify-blobs = Verificar checksums dos blobs de texto extraído na leitura

# §8.18 Lenses → Audio.
settings-la-enable = Ativar lente de áudio
settings-la-lufs-ref = Padrão de referência LUFS
settings-la-peak-compute = Calcular pico via
settings-la-silence-thresh = Limiar de silêncio
settings-la-re-extract-modify = Reextrair no evento de modificação

# §8.19 Lenses → Similarity.
settings-ls-enable = Ativar lente de similaridade
settings-ls-sig-size = Tamanho da assinatura MinHash (k)
settings-ls-bands = Bandas LSH
settings-ls-recall = Limiar de recall
settings-ls-result-cap = Limite de resultados

# §8.20 Lenses → Custom.
settings-custom-registry = Registro
settings-custom-trust = Confiança
settings-custom-refresh-hashes = Atualizar hashes

# §8.21-§8.22 Network.
settings-net-bind = Escutar no endereço
settings-net-port = Escutar na porta
settings-net-token-regen = Criar um novo token

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Atualização automática
settings-privacy-prerelease = Canal de pré-lançamento
settings-privacy-network-policy = Política de chamadas de rede

# §8.24 Logs & Debug.
settings-logs-level = Nível de log
settings-logs-location = Local do arquivo de log
settings-logs-retention = Retenção de logs
settings-logs-debug-overlay = Mostrar sobreposição de depuração
settings-logs-open-folder = Abrir pasta de logs
settings-logs-export-bundle = Exportar pacote de diagnóstico

# §8.25 Backup, Export, Reset.
settings-backup-export = Exportar configurações
settings-backup-import = Importar configurações
settings-backup-export-bookmarks = Exportar pacote de favoritos
settings-backup-import-bookmarks = Importar pacote de favoritos
settings-backup-reset-all = Redefinir todas as configurações para os padrões

# §8.26 Locale.
settings-locale-current = Idioma atual
settings-locale-rtl-preview = Prévia da direita para a esquerda
settings-locale-date-format = Formato de data
settings-locale-number-format = Formato de número

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Licença
settings-about-credits = Créditos
settings-about-notices = Avisos de código aberto

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Assistente de primeira execução
wizard-step-of-total = Etapa { $step } de { $total }
wizard-roots-hint = Adicione as pastas ou volumes que você quer que o Freally Sourcerer monitore. Você pode alterar isso depois nas configurações de Índices.
wizard-browse = Procurar…
wizard-roots-placeholder = …ou cole um caminho
wizard-roots-add = Adicionar
wizard-roots-remove = Remover
wizard-roots-empty = Nenhuma raiz configurada ainda.
wizard-locale-hint = O Freally Sourcerer está disponível em 18 idiomas. Você pode trocar depois.
wizard-theme-hint = O sistema segue a configuração de aparência do seu sistema operacional.
wizard-back = Voltar
wizard-next = Avançar

# Status bar polish.
statusbar-hotkey-hint = Tecla de atalho: { $hotkey }
statusbar-cycle-theme = Alternar tema
statusbar-indexed-suffix = indexado(s)

# Results / lenses.
lens-expand = Expandir lente
lens-collapse = Recolher lente
lens-no-matches = Nenhuma correspondência nesta lente.

# Preview pane.
preview-header = Prévia
preview-loading = Carregando…
preview-select-file = Selecione um arquivo para visualizar.
preview-unavailable = Nenhuma prévia disponível

# Bookmarks.
bookmarks-label = ★ Favoritos
bookmarks-empty-hint = Nenhum favorito ainda. Pressione Ctrl+D para salvar a consulta atual.
bookmarks-organize-title = Organizar favoritos
bookmarks-organize-empty = Nenhum favorito ainda.
bookmarks-rename = Renomear
bookmarks-close = Fechar

# Settings tree extras.
settings-group-history = Histórico
settings-group-privacy = Privacidade e atualizações
settings-group-logs = Logs e depuração
settings-group-backup = Backup, exportação, redefinição
settings-tree-custom-lens = Personalizada
settings-unsaved-changes = alterações não salvas

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Fechar
about-notices = Avisos de terceiros

# Connect endpoint dialog.

# UI panel.
ui-hint = Tema, integração com bandeja / barra de menus, pesquisa enquanto digita, densidade das linhas. Paridade direta com o Everything da voidtools, mais adições do Freally Sourcerer marcadas com (+).
ui-section-theme = Tema
ui-theme-system-default = Sistema (padrão)
ui-section-tray = Bandeja / barra de menus
ui-section-search-behavior = Comportamento da pesquisa
ui-section-result-rows = Linhas de resultado
ui-single-click-system-default = Configurações do sistema (padrão)
ui-single-click-always = Sempre clique único
ui-single-click-always-double = Sempre clique duplo
ui-underline-always = Sempre
ui-underline-on-hover = Ao passar o mouse
ui-underline-never = Nunca

# Home panel.
home-hint = Padrões carregados ao iniciar o app — cada lista suspensa pode manter "Usar último valor" ou fixar um valor. Visibilidade das lentes / limites de resultados são adições do Freally Sourcerer (+).
home-section-match = Padrões de correspondência
home-section-search-sort = Padrões de pesquisa e ordenação
home-search-placeholder = Vazio por padrão
home-section-index = Fonte do índice
home-file-list-path = Caminho da lista de arquivos
home-https-endpoint = URL do endpoint da API HTTPS
home-endpoint-token = Token (impressão digital exibida)

# Backup panel.
backup-section-settings = Configurações (+)
backup-section-bookmarks = Favoritos + extratores personalizados (+)
backup-section-reset = Redefinir
backup-toast-exported = Configurações exportadas para { $path }
backup-toast-export-failed = Falha na exportação: { $error }
backup-toast-imported = Configurações importadas
backup-toast-import-failed = Falha na importação: { $error }
backup-toast-bookmarks-exported = Favoritos exportados
backup-toast-bookmarks-export-failed = Falha na exportação dos favoritos: { $error }
backup-toast-bookmarks-imported = Favoritos importados
backup-toast-bookmarks-import-failed = Falha na importação dos favoritos: { $error }
backup-confirm-reset = Redefinir todas as configurações para os padrões? Isso não pode ser desfeito (a caixa de diálogo permanece aberta).
backup-confirm-import-commands = Este arquivo de configurações adiciona comandos personalizados que podem executar programas no seu computador: { $programs }. Importar?
backup-toast-reset = Todas as configurações redefinidas

# Keyboard panel.
keyboard-section-global = Teclas de atalho globais
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Comandos
keyboard-placeholder-command = id do comando (ex.: file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Histórico de pesquisa
history-section-run = Histórico de execução
history-section-privacy = Privacidade (+)
history-record-filename = Registrar histórico da lente de nome de arquivo
history-record-content = Registrar histórico da lente de conteúdo
history-record-audio = Registrar histórico da lente de áudio
history-record-similarity = Registrar histórico da lente de similaridade

# Locale panel.
locale-section-language = Idioma (+)
locale-section-time-date = Hora / data (+)
locale-date-os = Padrão do sistema
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Personalizado
locale-date-custom-format = Formato personalizado
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Números (+)
locale-number-os = Padrão do sistema
locale-number-custom = Personalizado
locale-thousands-sep = Separador de milhares
locale-decimal-sep = Separador decimal

# Folders panel.
folders-hint = Pastas monitoradas adicionais além dos volumes padrão.
folders-list-title = Pastas monitoradas
folders-empty = Nenhuma pasta adicionada ainda.
folders-remove = Remover
folders-section-title-dynamic = Configurações de { $path }
folders-section-schedule = Agendamento de reverificação
folders-schedule-daily = Todos os dias às HH:MM
folders-schedule-hours = A cada N horas
folders-schedule-minutes = A cada N minutos
folders-minutes = Minutos
folders-network-note = Uma pasta em outra máquina: ela não tem um diário de alterações que este PC consiga ler, então é examinada de novo conforme a programação (a cada 30 minutos, a menos que você mude), nunca monitorada.
folders-schedule-never = Nunca
folders-hour = Hora
folders-minute = Minuto
folders-hours = Horas
folders-id-label = ID da pasta (somente leitura)
folders-select-prompt = Selecione uma pasta para configurá-la.
folders-section-extras = Extras do Freally Sourcerer (+)
folders-extras-note = A reverificação ao retomar do modo de suspensão está ativada por padrão nesta versão; a opção se juntará aos controles de pasta no ajuste de refinamento da Fase 13.

# Volumes panel.
volumes-hint = Equivalente multiplataforma dos painéis NTFS / ReFS do Everything da voidtools. Detecta automaticamente NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Inclusão automática
volumes-list-title = Volumes detectados
volumes-detecting = Detectando…
volumes-empty = Nenhum volume detectado.
volumes-select-prompt = Selecione um volume para configurá-lo.

# About panel polish.
about-section-version = Versão (+)
about-section-license = Licença (+)
about-license-text = Software livre sob a GNU AGPL, versão 3. Uma licença comercial está disponível sob pedido.
about-license-spdx = SPDX: { $spdx }
about-section-credits = Créditos (+)
about-credits-inspired = Inspirado no Everything da voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Repositório do projeto

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Contém comandos para trabalhar com o Freally Sourcerer.
menu-file-new-window = Nova janela de pesquisa
menu-file-open-list = Abrir lista de arquivos…
menu-file-close-list = Fechar lista de arquivos
menu-file-close = Fechar
menu-file-export-results = Exportar resultados…
menu-file-exit = Sair

# Edit menu.
menu-edit-hint = Contém comandos para editar os resultados da pesquisa.
menu-edit-cut = Recortar
menu-edit-copy = Copiar
menu-edit-paste = Colar
menu-edit-copy-to-folder = Copiar para pasta…
menu-edit-move-to-folder = Mover para pasta…
menu-edit-select-all = Selecionar tudo
menu-edit-invert-selection = Inverter seleção
menu-edit-delete = Excluir…
menu-edit-select-dupes = Selecionar duplicatas
menu-edit-keep-oldest = Manter o mais antigo
menu-edit-keep-newest = Manter o mais recente
menu-edit-keep-shortest = Manter o caminho mais curto
delete-confirm-bin-one = Mover este arquivo para a Lixeira?
delete-confirm-bin-many = Mover estes { $count } arquivos para a Lixeira?
delete-confirm-trash-one = Mover este arquivo para a Lixeira?
delete-confirm-trash-many = Mover estes { $count } arquivos para a Lixeira?
menu-edit-advanced = Avançado
menu-edit-copy-full-name = Copiar nome completo
menu-edit-copy-path = Copiar caminho
menu-edit-copy-filename = Copiar nome do arquivo
menu-edit-copy-as-json = Copiar como JSON
menu-edit-copy-with-metadata = Copiar com metadados

# View menu.
menu-view-hint = Contém comandos para manipular a exibição.
menu-view-filters = Filtros
menu-view-preview = Prévia
menu-view-status-bar = Barra de status
menu-view-thumbs-xl = Miniaturas extragrandes
menu-view-thumbs-l = Miniaturas grandes
menu-view-thumbs-m = Miniaturas médias
menu-view-details = Detalhes
menu-view-window-size = Tamanho da janela
menu-view-window-size-hint = Contém comandos para ajustar o tamanho da janela.
menu-view-window-small = Pequena
menu-view-window-medium = Média
menu-view-window-large = Grande
menu-view-window-auto = Ajuste automático
menu-view-zoom = Zoom
menu-view-zoom-hint = Contém comandos para ajustar o tamanho da fonte e dos ícones.
menu-view-zoom-in = Mais zoom
menu-view-zoom-out = Menos zoom
menu-view-zoom-reset = Redefinir
menu-view-sort-by = Ordenar por
menu-view-sort-by-hint = Contém comandos para ordenar a lista de resultados.
menu-view-sort-name = Nome
menu-view-sort-path = Caminho
menu-view-sort-size = Tamanho
menu-view-sort-ext = Extensão
menu-view-sort-type = Tipo
menu-view-sort-modified = Data de modificação
menu-view-sort-attributes = Atributos
menu-view-sort-run-count = Contagem de execuções
menu-view-sort-run-date = Data de execução
menu-view-sort-length = Duração
menu-view-sort-similarity = Pontuação de similaridade
menu-view-sort-asc = Crescente
menu-view-sort-desc = Decrescente
menu-view-go-to = Ir para
menu-view-refresh = Atualizar
menu-view-theme = Tema
menu-view-theme-hint = Alterne entre os temas do sistema, claro ou escuro.
menu-view-lenses = Lentes
menu-view-lenses-hint = Alternar a visibilidade de cada lente na lista de resultados.
menu-view-on-top = No topo
menu-view-on-top-hint = Contém comandos para manter esta janela sobre as outras.
menu-view-on-top-never = Nunca
menu-view-on-top-always = Sempre
menu-view-on-top-while-searching = Durante a pesquisa

# Search menu.
menu-search-hint = Contém opções de pesquisa.
menu-search-match-case = Diferenciar maiúsculas de minúsculas
menu-search-match-whole-word = Coincidir palavra inteira
menu-search-match-path = Coincidir caminho
menu-search-match-diacritics = Coincidir acentos
menu-search-enable-regex = Ativar regex
menu-search-advanced = Pesquisa avançada…
menu-search-add-to-filters = Adicionar aos filtros…
menu-search-organize-filters = Organizar filtros…
menu-search-filter-everything = Tudo
menu-search-filter-archive = Compactado (arquivo)
menu-search-filter-folder = Pasta
menu-search-filter-custom = Filtro personalizado…

# Bookmarks menu.
menu-bookmarks-hint = Contém comandos para trabalhar com favoritos.
menu-bookmarks-add = Adicionar aos favoritos
menu-bookmarks-organize = Organizar favoritos…

# Tools menu.
menu-tools-hint = Contém comandos de ferramentas.
menu-tools-connect = Conectar a outro Sourcerer…
menu-tools-disconnect = Desconectar do outro Sourcerer
menu-tools-file-list-editor = Editor de listas de arquivos…
menu-tools-index-maintenance = Manutenção do índice
menu-tools-index-maintenance-hint = Ferramentas de manutenção do índice.
menu-tools-verify-index = Verificar índice…
menu-tools-compact-index = Compactar índice…
menu-tools-rebuild-index = Forçar reconstrução do índice…
menu-tools-custom-extractor = Gerenciador de extratores personalizados…
menu-tools-custom-extractor-hint = Gerencie extratores personalizados isolados em sandbox Wasm.
menu-tools-options = Opções…

# Help menu.
menu-help-hint = Contém comandos de ajuda.
menu-help-help = Ajuda do Freally Sourcerer
menu-help-search-syntax = Sintaxe de pesquisa
menu-help-regex-syntax = Sintaxe de regex
menu-help-audio-ref = Referência de modificadores de áudio
menu-help-similarity-ref = Referência de modificadores de similaridade
menu-help-cli-options = Opções de linha de comando
menu-help-website = Site do Freally Sourcerer
menu-help-check-updates = Verificar atualizações…
menu-help-sponsor = Patrocinar / doar
menu-help-about = Sobre o Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Nome
column-path = Caminho
column-size = Tamanho
column-modified = Modificado
column-type = Tipo
column-ext = Ext
column-sort-by = Ordenar por { $name }
column-resize = Redimensionar coluna { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Comportamento
section-rendering = Renderização
section-status-bar = Barra de status
section-display-format = Formato de exibição
section-loading-priority = Prioridade de carregamento
section-compatibility = Compatibilidade
section-storage = Armazenamento
section-index-fields = Campos do índice
section-maintenance = Manutenção
section-logging = Registro em log
section-tools = Ferramentas
section-privacy = Privacidade
section-auto-update = Atualização automática (+)
section-bind = Servidor
section-lens = Lente
section-budgets = Orçamentos
section-other = Outros
section-per-format-mode = Modo por formato
section-loudness = Volume
section-tuning = Ajuste (+)
section-minhash-lsh = Parâmetros MinHash + LSH (+)
section-top-level = Nível superior
section-file-globs = Globs de arquivos
section-file-list-settings = Configurações da lista de arquivos selecionada
section-editor-format = Editor + formato (E + +)
section-api-server = PCs conectados
section-freally-extras = Extras do Freally Sourcerer (+)
section-freally-additions = Adições do Freally Sourcerer (+)
section-freally-extensions = Extensões do Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Usar último valor
opt-use-last-value-default = Usar último valor (padrão)
opt-low = Baixa
opt-normal-default = Normal (padrão)
opt-high = Alta
opt-disabled = Desativado
opt-off = Desligado
opt-on-battery = Quando na bateria
opt-always = Sempre
opt-clamp-default = Limitar (padrão)
opt-wrap = Quebrar
opt-none = Nenhum
opt-strict-refuse = Estrito (recusar consultas em caso de corrupção)
opt-lenient-warn = Tolerante (avisar mas consultar)
opt-system-default = Padrão do sistema
opt-drag-select = Seleção por arraste
opt-auto-binary = Automático (binário)
opt-auto-decimal = Automático (decimal)

# Unit suffixes shown next to number inputs.
unit-days = dias
unit-b = B
unit-kb = KB
unit-mb = MB
unit-gb = GB
unit-tb = TB

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Ávido
opt-lazy-default = Preguiçoso (padrão)
opt-on = Ligado
opt-on-default = Ligado (padrão)
opt-all = Todos
opt-weekly = Semanal
opt-monthly = Mensal
opt-name-asc = Nome cresc.
opt-name-desc = Nome decresc.
opt-size-asc = Tamanho cresc.
opt-size-desc = Tamanho decresc.
opt-modified-asc = Data de modificação cresc.
opt-modified-desc = Data de modificação decresc.
opt-compact = Compacta
opt-comfortable = Confortável
opt-details = Detalhes
opt-thumbnails = Miniaturas
opt-local-db-default = Banco de dados local (padrão)
opt-file-list = Lista de arquivos
opt-https-endpoint = Endpoint da API HTTPS
opt-right-default = Direita (padrão)
opt-bottom = Inferior
opt-or-and-default = OR > AND (padrão)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (padrão)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Broadcast film (-23)
opt-true-peak = Pico real (sobreamostragem 4×, padrão)
opt-sample-peak = Pico de amostra
opt-auto-per-doc = Automático (por documento)
opt-log-error = Erro
opt-log-warn = Aviso
opt-log-info-default = Info (padrão)
opt-log-debug = Depuração
opt-log-trace = Rastreamento


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } cópias · { $bytes }
dupe-group-same-contents = Mesmo conteúdo · { $size }
status-comparing-contents = Comparando conteúdos: { $done } de { $total } arquivos
status-file-list = Lista de arquivos: { $name }
status-file-list-truncated = Mostrando as primeiras 5.000 entradas
refine-label = Nos resultados
refine-input-label = Restringir os resultados atuais
refine-placeholder = Digite para restringir, Enter para adicionar
refine-count = { $shown } de { $total }
refine-remove-chip = Remover o filtro { $term }
refine-clear = Limpar
refine-close = Fechar a barra de refinamento
menu-search-within-results = Pesquisar nos resultados
ctx-menu-label = Ações do resultado
ctx-open = Abrir
ctx-reveal = Mostrar no gerenciador de arquivos
ctx-view-hits = Ver ocorrências em contexto
ctx-open-with = Abrir com
ctx-open-with-none = Nenhum aplicativo registrado
ctx-loading = Carregando…
ctx-copy-contents = Copiar conteúdo
ctx-copy-as-file = Copiar como arquivo
ctx-copy-path-list = Copiar lista de caminhos
ctx-quote-lines = Um por linha
ctx-quote-quoted = Entre aspas
ctx-quote-space = Separados por espaços
ctx-quote-escaped = Escapados para shell
ctx-terminal-here = Abrir terminal aqui
ctx-delete = Excluir…
verb-failed = Falha em { $verb }: { $error }
hitviewer-title = Ocorrências em { $name }
hitviewer-no-matches = Nenhuma ocorrência
hitviewer-match-position = Ocorrência { $current } de { $total }
hitviewer-prev = Anterior
hitviewer-next = Próxima
hitviewer-loading = Extraindo…
hitviewer-extractor = Extraído por { $id }
hitviewer-truncated = Documento truncado para exibição
hitviewer-keys = F3 próxima · Shift+F3 anterior · Esc fechar
close = Fechar
toast-dismiss = Dispensar
toast-file-list-opened = { $name } aberto — { $count } entradas
toast-file-list-open-failed = Não foi possível abrir a lista de arquivos: { $error }
toast-export-done = { $written } resultados exportados como { $format }
toast-export-lossy = { $written } de { $total } resultados exportados como { $format }
toast-export-failed = Falha na exportação: { $error }
toast-search-failed = Falha na busca: { $error }
toast-new-window-failed = Não foi possível abrir uma nova janela de busca: { $error }
toast-settings-save-failed = Não foi possível salvar as configurações: { $error }
toast-settings-reset-failed = Não foi possível restaurar os padrões: { $error }
toast-index-root-failed = Não foi possível adicionar { $path } ao índice: { $error }
report-button = Relatar
report-unavailable = Não foi possível abrir a página de relato.
report-crashed = O Freally Sourcerer parou inesperadamente da última vez.
report-dismiss = Dispensar
settings-privacy-reports = Relatos de erro são oferecidos apenas quando o Freally Sourcerer falha ou para inesperadamente. “Relatar” abre a página de relato em freallyproducts.com no seu navegador e mostra exatamente o que o relato contém: onde no app a falha ocorreu, a versão do app e o seu sistema operacional, e de cada caminho de arquivo fica só o nome do arquivo. Nada é enviado a menos que você mesmo o envie por essa página.
logs-crash-drills = Testes de relatório de falha
logs-simulate-crash = Simular um relatório de falha
logs-force-crash = Forçar uma falha de teste e sair
updates-check-now = Procurar atualizações agora
updates-checking = Verificando…
updates-last-checked = Última verificação
updates-never-checked = Nunca
updates-current = Você está usando a versão mais recente ({ $current }).
updates-available = A versão { $version } está disponível. Você está usando { $current }.
updates-confirm-title = Instalar atualização
updates-confirm-body = O Freally Sourcerer { $version } está disponível.\n\nVocê está usando { $current }. Deseja fechar o Freally Sourcerer e instalar a nova versão agora?
updates-confirm-yes = Sim, instalar
updates-confirm-no = Agora não
updates-installing = Baixando e instalando { $version }… O Freally Sourcerer será fechado.
updates-failed = Falha na atualização: { $error }
updates-notes-heading = Novidades
toast-copied-paths = { $count } caminhos copiados
toast-copied-contents = Conteúdo de { $name } copiado
toast-copied-files = { $count } arquivos copiados
settings-node-custom-commands = Comandos personalizados
settings-custom-commands-hint = Os comandos adicionados aqui aparecem no menu de contexto dos resultados. Use { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } e { "{" }ext{ "}" } nos argumentos.
settings-custom-commands-empty = Ainda não há comandos personalizados.
settings-custom-commands-unnamed = Comando sem nome
settings-custom-commands-name = Nome
settings-custom-commands-program = Programa
settings-custom-commands-args = Argumentos
settings-custom-commands-extensions = Apenas para as extensões
settings-custom-commands-add = Adicionar comando
did-you-mean-label = Você quis dizer
menu-search-match-phonetic = Corresponder fonética CJK

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = Saúde do índice…
health-title = Saúde do índice
health-loading = Lendo a saúde do índice…
health-all-good = Todos os locais monitorados estão atualizados.
health-no-watched-roots = Nenhuma pasta está sendo indexada ainda.
health-col-volume = Local
health-col-status = Status
health-col-lag = Atraso
health-col-last-event = Última alteração
health-col-applied = Aplicados
health-col-dropped = Descartados
health-col-queue = Fila
health-status-live = Ao vivo
health-status-scan-only = Somente varredura
health-lag-value = { $last } ms (pico { $max } ms)
health-no-events-yet = Nenhuma alteração ainda
health-never = Nunca
health-ago = há { $secs } s
health-legend = O atraso é o tempo entre uma alteração no disco e sua aparição nos resultados. “Aplicados” conta os eventos indexados, com os eventos mesclados entre parênteses.
health-extraction-untracked = A fila de extração de conteúdo ainda não é monitorada.
health-extraction-backlog = Fila de extração de conteúdo: { $count }
health-fix-rebuild = Reconstruir índice
health-advice-journal-stream-reset = O sistema operacional descartou o fluxo de alterações em { $root }. As alterações feitas nesse intervalo faltam no índice — uma reconstrução as restaura.
health-advice-events-dropped = { $count } alterações em { $root } chegaram mais rápido do que podiam ser indexadas e foram descartadas. Uma reconstrução as restaura.
health-advice-not-monitoring = As alterações em { $root } não estão sendo monitoradas, então os resultados só são atualizados quando a pasta é varrida novamente.
health-advice-high-lag = As alterações em { $root } estão levando até { $count } ms para aparecer nos resultados.
health-advice-queue-saturated = A fila de alterações de { $root } está quase cheia ({ $count } aguardando); alterações podem começar a ser descartadas.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = off-line — { $name }
results-similarity-score = semelhança { $score }
results-offline-badge-title = A unidade onde este arquivo está não está conectada. A entrada vem do catálogo que o Freally Sourcerer mantém desse dispositivo.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Desfazer
menu-edit-redo = Refazer
menu-edit-bulk-rename = Renomear…
rename-title = Renomear { $count } selecionados
rename-find = Localizar
rename-replace = Substituir por
rename-use-regex = Expressão regular
rename-ignore-case = Ignorar maiúsculas
rename-part = Aplicar a
rename-part-stem = Nome sem extensão
rename-part-full = Nome completo
rename-case = Maiúsculas
rename-case-none = Sem alteração
rename-case-lower = minúsculas
rename-case-upper = MAIÚSCULAS
rename-case-title = Iniciais Maiúsculas
rename-counter-start = Contador a partir de
rename-hint = Use { "{" }n{ "}" } para um contador e { "{" }n:03{ "}" } para preenchê-lo. Com expressões regulares, $1 insere um grupo.
rename-col-before = Antes
rename-col-after = Depois
rename-col-status = Status
rename-status-ok = Será renomeado
rename-status-unchanged = Sem alteração
rename-status-invalid = Nome inválido
rename-status-collision = Dois arquivos ficariam com o mesmo nome
rename-status-exists = Já existe um arquivo com esse nome
rename-invalid-empty = O nome ficaria vazio
rename-invalid-path-separator = O nome não pode conter separador de pasta
rename-invalid-dot-name = O nome não pode ser . ou ..
rename-invalid-forbidden-character = O nome contém um caractere não permitido
rename-invalid-reserved-name = O nome é reservado pelo sistema operacional
rename-invalid-bad-pattern = O padrão de busca não é válido
rename-summary = { $count } arquivos serão renomeados.
rename-blocked = Corrija as linhas destacadas antes de renomear. Até lá, nada é alterado.
rename-apply = Renomear
rename-toast-done = { $count } arquivos renomeados
rename-nothing-selected = Selecione alguns resultados primeiro.
ops-toast-undone = Desfeito — { $count } arquivos restaurados
ops-toast-redone = Refeito — { $count } arquivos renomeados novamente
about-portable-on = O modo portátil está ativado
about-portable-hint = Seu índice, configurações e favoritos ficam nesta pasta. Nada é gravado neste computador.
settings-results-natural-sort = Ordenação natural (file2 antes de file10)
menu-search-ignore-punctuation = Ignorar pontuação
menu-search-ignore-whitespace = Ignorar espaços
regex-builder-title = Construtor de expressões regulares
regex-builder-placeholder = Digite um padrão, ex. ^relatorio-\d+
regex-builder-match-count = { $matched } de { $total } nomes exibidos correspondem
regex-builder-no-results = Faça uma busca primeiro — o construtor testa seu padrão nos nomes na tela.
regex-builder-cheatsheet = Referência rápida
regex-builder-flavor-note = Sintaxe Rust. Sem retrorreferências e sem lookaround — o motor de busca não os suporta.
regex-builder-use = Usar este padrão
regex-cheat-any = Qualquer caractere
regex-cheat-classes = Dígito, caractere de palavra, espaço
regex-cheat-set = Um do conjunto, ou nenhum do conjunto
regex-cheat-repeat = Zero ou mais, um ou mais, opcional
regex-cheat-count = Exatamente, no mínimo, ou um intervalo
regex-cheat-anchor = Início e fim do nome
regex-cheat-alt = Um ou outro
regex-cheat-inline-flag = Ignorar maiúsculas a partir daqui
regex-cheat-noncapturing = Agrupar sem capturar
regex-cheat-escape = Escapar um caractere especial
quicklook-title = Visualização rápida
quicklook-position = { $at } de { $total }
quicklook-hint = As setas percorrem os resultados · Espaço ou Esc fecha
quicklook-open-native = Abrir na Visualização rápida do macOS
menu-view-sidebar = Barra lateral
sidebar-title = Barra lateral
sidebar-bookmarks = Favoritos
sidebar-filters = Filtros
sidebar-volumes = Volumes
sidebar-recent = Buscas recentes
sidebar-no-bookmarks = Nenhum favorito ainda
sidebar-no-volumes = Nenhum volume indexado
sidebar-no-recent = Nada ainda
sidebar-clear-recent = Limpar
menu-tools-permission-health = Estado das permissões…
permissions-title = Estado das permissões
permissions-all-clear = Tudo o que você pediu para indexar pôde ser lido.
permissions-summary = { $denied } pastas não puderam ser lidas por acesso negado e { $other } falharam por outros motivos. Os arquivos dentro delas não estão no índice e não aparecerão nos resultados.
permissions-truncated = Mais { $dropped } foram contadas, mas não listadas.
permissions-how-to-fix = Como resolver
permissions-by-volume = Onde
permissions-group-counts = { $denied } negadas · { $other } outras
permissions-macos-granted = O Freally Sourcerer já tem Acesso Total ao Disco. As pastas abaixo estão protegidas por outra coisa — verifique o proprietário e as permissões.
permissions-macos-steps = O macOS protege estas pastas até você conceder Acesso Total ao Disco. Abra Privacidade e Segurança → Acesso Total ao Disco, ative o Freally Sourcerer, feche e reabra o Freally Sourcerer e faça uma nova varredura.
permissions-macos-open-settings = Abrir ajustes de Acesso Total ao Disco
permissions-macos-undetermined = O Freally Sourcerer não conseguiu determinar se o Acesso Total ao Disco já foi concedido, então talvez o problema seja outro.
permissions-linux-steps = Seu usuário não consegue ler estes caminhos. Verifique o proprietário e o modo da pasta, ou monte o sistema de arquivos com permissões que sua conta possa percorrer. Indexar caminhos do sistema pode exigir que o daemon seja executado com privilégios elevados.
permissions-windows-steps = Uma regra de acesso do Windows nega sua conta. Abra Propriedades → Segurança da pasta para ver a regra aplicada, ou execute o serviço de índice como um usuário que possa lê-la.
permissions-generic-steps = O sistema operacional recusou-se a ler estes caminhos. Verifique as permissões.
status-paths-skipped = { $count } pastas ignoradas
media-open-externally = Abrir no reprodutor do sistema
media-play-pause = Reproduzir ou pausar
media-seek = Avançar
media-loop = Repetir
media-volume = Volume

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — a lente de propriedades. Os nomes das propriedades vêm da chave do registro e não são traduzidos.
lens-property = Propriedades
settings-lp-blurb = Lê os cabeçalhos dos arquivos — dimensões de imagem, EXIF, autores de documentos, arquitetura de binários — na primeira vez que uma busca pergunta, e guarda a resposta até o arquivo mudar.
settings-lp-enable = Ativar a lente de propriedades
settings-lp-budget = Tempo máximo de extração por arquivo
section-lp-groups = Grupos de propriedades
section-lp-columns = Colunas
settings-lp-auto-layouts = Trocar as colunas automaticamente ao escolher um único tipo
section-lp-sqlite = Bancos SQLite
settings-lp-sqlite-blurb = Nomes de tabelas e colunas são sempre indexados. O conteúdo das linhas não, a menos que você ative isto — um banco na pasta de downloads são os dados de aplicativo de alguém.
settings-lp-sqlite-rows = Indexar as primeiras linhas das colunas de texto
column-add = Adicionar coluna
column-remove = Remover a coluna { $name }
stats-title = Estatísticas dos resultados
stats-open-hint = Mostrar estatísticas destes resultados
stats-loading = Resumindo…
stats-failed = Não foi possível resumir estes resultados: { $error }
stats-truncated = As primeiras 200.000 correspondências foram contadas; cada número abaixo é um piso.
stats-files = Arquivos
stats-folders = Pastas
stats-total-bytes = Tamanho total
stats-dupe-groups = Grupos de duplicatas
stats-dupe-freed = Liberado ao manter um de cada
stats-extremes = Extremos
stats-largest = Maior
stats-oldest = Mais antigo
stats-newest = Mais recente
stats-by-kind = Por tipo
stats-by-extension = Por extensão
yes = Sim
no = Não

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Largura
property-height = Altura
property-dimensions = Dimensões
property-aspect-ratio = Proporção
property-orientation = Orientação
property-megapixels = Megapixels
property-bit-depth = Profundidade de bits
property-color-space = Espaço de cores
property-has-alpha = Com transparência
property-animated = Animado
property-frame-count = Número de quadros
property-progressive = Progressivo
property-icc-profile = Perfil ICC
property-date-taken = Data da foto
property-camera-make = Fabricante da câmera
property-camera-model = Modelo da câmera
property-iso = ISO
property-aperture = Abertura
property-focal-length = Distância focal
property-flash = Flash
property-has-gps = Com GPS
property-video-codec = Codec de vídeo
property-container = Contêiner
property-duration = Duração
property-resolution = Resolução
property-framerate = Taxa de quadros
property-video-bitrate = Taxa de bits do vídeo
property-audio-tracks = Faixas de áudio
property-subtitle-tracks = Faixas de legenda
property-author = Autor
property-title = Título
property-subject = Assunto
property-keywords = Palavras-chave
property-page-count = Número de páginas
property-word-count = Número de palavras
property-created-with = Criado com
property-binary-type = Tipo de binário
property-product-name = Nome do produto
property-company = Empresa
property-file-version = Versão do arquivo
property-product-version = Versão do produto
property-signature = Assinatura
property-publisher = Editor
property-package-name = Nome do pacote
property-package-version = Versão do pacote
property-package-arch = Arquitetura do pacote
property-package-vendor = Fornecedor do pacote
property-package-format = Formato do pacote
property-bundle-id = ID do pacote
property-link-target = Destino do atalho
property-link-args = Argumentos do atalho
property-link-type = Tipo de atalho
property-broken-link = Atalho quebrado
property-entry-count = Número de entradas
property-compression-ratio = Taxa de compressão
property-encrypted-archive = Arquivo criptografado
property-multi-volume = Multivolume
property-uncompressed-size = Tamanho descompactado
property-font-family = Família da fonte
property-font-style = Estilo da fonte
property-font-weight = Peso da fonte
property-glyph-count = Número de glifos
property-font-scripts = Sistemas de escrita
property-font-embedding = Incorporação
property-from = De
property-mail-to = Para
property-mail-date = Data de envio
property-attachment-count = Número de anexos
property-message-count = Número de mensagens
property-table-count = Número de tabelas
property-table-names = Nomes das tabelas
property-column-names = Nomes das colunas
property-row-count = Número de linhas
property-artist = Artista
property-album-artist = Artista do álbum
property-album = Álbum
property-genre = Gênero
property-year = Ano
property-track = Faixa
property-composer = Compositor
property-loop = Loop
property-root-note = Nota raiz
property-tempo = Andamento
property-beats = Batidas

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Contrato de Licença de Usuário Final
eula-version = Versão { $version }
eula-intro = Leia o contrato abaixo. Você precisa aceitá-lo antes de usar o Freally Sourcerer.
eula-scroll-hint = Role até o fim para habilitar "Aceito".
eula-thanks = Obrigado pela leitura.
eula-agree = Aceito
eula-decline = Recusar e sair
eula-error = Não foi possível registrar a aceitação: { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Minimizar
titlebar-maximize = Maximizar
titlebar-restore = Restaurar Tamanho
titlebar-close = Fechar

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Prévia de { $name }
peek-play = Reproduzir

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Tags…
ctx-note = Nota…
ctx-add-to-collection = Adicionar à coleção
ctx-new-collection = Nova coleção…
ctx-remove-from-collection = Remover da coleção
tags-title-one = Tags de { $name }
tags-title-many = Tags de { $count } arquivos
tags-none = Ainda sem tags.
tags-remove = Remover { $tag }
tags-keep = Manter { $tag }
tags-add-label = Adicionar tags
tags-add-placeholder = trabalho, urgente
tags-hint = Separe as tags com vírgulas. As tags ficam ao lado do índice, nunca no arquivo.
note-title = Nota de { $name }
note-label = Nota
note-hint = Uma nota vazia remove a nota.
collection-new-title = Nova coleção
collection-rename-title = Renomear { $name }
collection-name-label = Nome
collection-name-quote = Um nome não pode conter aspas duplas.
collection-delete-confirm = Excluir a coleção { $name }? Os arquivos dela ficam onde estão.
sidebar-collections = Coleções
sidebar-no-collections = Nenhuma ainda: clique com o botão direito em um resultado e escolha Adicionar à coleção.
sidebar-collection-rename = Renomear { $name }
sidebar-collection-delete = Excluir { $name }
annotation-failed = Não salvo: { $error }
toast-tags-saved-one = Tags salvas
toast-tags-saved-many = Tags salvas em { $count } arquivos
toast-note-saved = Nota salva
toast-note-removed = Nota removida
toast-added-to-collection = { $count } adicionados a { $name }
toast-removed-from-collection = { $count } removidos de { $name }
toast-collection-renamed = Renomeada para { $name }
toast-collection-deleted = { $name } excluída

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Organizar macros…
macros-title = Macros
macros-hint = Uma macro representa uma pesquisa: dê um nome a ela aqui e depois digite o nome seguido de dois-pontos em uma pesquisa, como work:. Escreva $1$ na pesquisa dela para que aceite um valor, como by:lovelace.
macros-empty = Nenhuma macro ainda.
macros-name = Nome
macros-add = Adicionar
macros-save = Salvar
macros-edit = Editar
macros-refused = Não foi salva: { $reason }
macros-query = Pesquisar

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Salvar instantâneo…
menu-search-snapshots = Instantâneos…
snapshots-title = Instantâneos
snapshots-save-label = Salvar a pesquisa na tela como
snapshots-save = Salvar instantâneo
snapshots-empty = Nenhum instantâneo ainda.
snapshots-meta = Arquivos: { $count } · feito em { $date }
snapshots-compare = Comparar com agora
snapshots-since = Desde “{ $name }”
snapshots-added = Adicionados: { $count }
snapshots-gone = Sumiram: { $count }
snapshots-changed = Alterados: { $count }
snapshots-unchanged = Nada mudou desde então.
snapshots-refused = Não foi feito: { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Monitorar esta pesquisa…
monitors-title = Monitores
monitors-add-label = Monitorar a pesquisa na tela como
monitors-add = Monitorar
monitors-empty = Nenhum monitor ainda.
monitors-new-count = Novos: { $count }
monitors-paused = Pausado enquanto o modo de privacidade estiver ativado
monitors-open = Abrir
monitors-opened = Novos desde a última vez: { $count }
monitors-none-new = Nada de novo desde a última vez.
monitors-refused = Não foi feito: { $reason }
monitors-toast = { $name }: { $count } novos
sidebar-monitors = Monitores
sidebar-no-monitors = Nenhum monitor

## Build 9 (TASK-053): file hashes
checksum-ask = Encontrar esta soma de verificação lê { $files } arquivos ({ $size }). Ler agora?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Pesquisar
tui-hint = ↑↓ mover · Tab próxima lente · Enter imprimir o caminho · Esc sair
tui-type-to-search = Digite para pesquisar
tui-searching = Pesquisando…
tui-no-matches = Nenhum resultado
tui-error = O indexador não respondeu: { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Catálogos
catalogues-hint = Cada unidade que o Sourcerer indexou, conectada ou não. Os arquivos de uma unidade desconectada continuam encontráveis; renomeie um catálogo para distinguir as unidades, ou esqueça uma que você não vai reconectar.
catalogues-empty = Nenhuma unidade foi indexada ainda.
catalogues-online = Conectada
catalogues-offline = Desconectada
catalogues-name = Nome
catalogues-rename = Renomear
catalogues-mount = Montada em
catalogues-last-seen = Vista pela última vez
catalogues-holds = Contém
catalogues-totals = Arquivos: { $files } · { $size }
catalogues-forget = Esquecer…
catalogues-forget-plugged-in = Uma unidade conectada não pode ser esquecida.
catalogues-forget-confirm = Esquecer “{ $name }”? Os arquivos dela saem do índice do Sourcerer (arquivos: { $files }, { $size }); os arquivos na unidade não são tocados. Reconectada, ela é indexada de novo.
catalogues-forgotten = “{ $name }” esquecida (arquivos: { $files }).
catalogues-failed = Não foi possível alterar os catálogos: { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Acessibilidade
a11y-hint = As cores que têm um significado são repintadas para o modo escolhido; todo significado também tem uma palavra ou um sinal.
a11y-color-vision = Visão de cores
a11y-color-vision-none = Padrão
a11y-color-vision-red-green = Vermelho-verde
a11y-color-vision-blue-yellow = Azul-amarelo
a11y-color-vision-mono = Monocromático
a11y-contrast = Contraste
a11y-contrast-system = Seguir o sistema
a11y-contrast-normal = Normal
a11y-contrast-high = Alto
a11y-motion = Movimento
a11y-motion-system = Seguir o sistema
a11y-motion-on = Reduzido
a11y-motion-off = Completo
a11y-text-size = Tamanho do texto

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Deixe seus outros PCs na mesma rede doméstica pesquisarem o índice deste PC. Eles veem os nomes de arquivos e pastas, onde estão, seus tamanhos e datas, nunca o que há dentro de um arquivo. Só entra um PC com um endereço de rede privado que tenha o token. Nada escuta até você ativar, e nada é anunciado na rede.
lan-enable = Deixar outros PCs pesquisarem este
lan-listening = Escutando em { $address }.
lan-not-listening = Não está escutando: { $error }
lan-off = Desligado: nada escuta.
lan-started = Agora outros PCs podem pesquisar este.
lan-fingerprint = O certificado deste PC (o outro PC mostra o mesmo ao se conectar pela primeira vez):
lan-token-section = Token
lan-token-once = O token, mostrado só desta vez. Copie-o para o outro PC:
lan-token-copy = Copiar o token
lan-token-copied = Token copiado.
lan-token-kept = Há um token definido. Ele só aparece quando é criado: crie um novo se precisar dele de novo (o antigo deixa de funcionar).
lan-token-none = Um token é criado na primeira vez que você ativar.
lan-token-made = Novo token criado; o antigo não funciona mais.
lan-failed = Falhou: { $error }
lan-remotes-intro = Os PCs a que este se conectou e o certificado que cada um mostrou na primeira vez. Esqueça um para se conectar de novo depois que ele criar um novo certificado.
lan-remotes-none = Nenhum ainda. Ferramentas › Conectar a outro Sourcerer… conecta a um.
lan-remotes-forget = Esquecer
lan-remotes-forget-named = Esquecer { $name }
lan-remotes-searched = pesquisado agora
connect-title = Conectar a outro Sourcerer
connect-address = Endereço:
connect-token = Token:
connect-hint = O endereço do outro PC na sua rede doméstica, como 192.168.1.20 (adicione :porta se não for 7437), e o token mostrado em Opções › Pesquisar de outro PC nele. Deixe o token vazio para um PC a que você já se conectou.
connect-go = Conectar
connect-trust-question = Este certificado respondeu. Compare-o com o de Opções › Pesquisar de outro PC naquele PC e conecte só se forem iguais:
connect-trust = São iguais: conectar
connect-connected = Pesquisando agora em { $name }.
connect-error-address = Isso não é um endereço.
connect-error-unreachable = Não foi possível alcançá-lo: { $error }
connect-error-changed = O certificado dele mudou desde a última conexão. Se aquele PC criou um novo, esqueça-o em Opções › Outros PCs e conecte de novo.
connect-error-token = O token foi recusado.
connect-error-tries = Tokens errados demais: tente de novo em um minuto.
connect-error-not-connected = Não está conectado a outro PC.
connect-error-refused = Recusou: { $error }
results-remote-badge = em { $name }
results-remote-badge-title = Encontrado em outro PC: abre naquele PC, não neste
remote-open-there = { $name } está em { $pc }: abra naquele PC.
