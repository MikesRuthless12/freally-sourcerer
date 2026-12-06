# Freally — English (source locale).
# Phase 0 surface; new keys land per-phase and propagate to all 18 locales.

app-name = Freally Sourcerer
tagline = Une recherche. Toutes les sources. Tous les OS.
window-title = Freally Sourcerer
search-placeholder = Rechercher…
about-version = Version { $version }

# Phase 11 — UI strings (search bar, menu bar, status bar, wizard, etc.).
status-ready = Prêt
status-indexed = Indexé ({ $count } fichiers)
status-indexing = Indexation… { $done }/{ $total }
status-paused = En pause
status-error = Erreur
status-result-count-one = { $count } résultat
status-result-count-many = { $count } résultats
status-selection = · { $count } sélectionné(s)
status-selection-size = Sélection : { $size }
status-query-timing = Requête : { $ms } ms
status-endpoint-local = Base locale
status-endpoint-remote = Recherche dans { $name }

menu-file = Fichier
menu-edit = Édition
menu-view = Affichage
menu-search = Recherche
menu-bookmarks = Favoris
menu-tools = Outils
menu-help = Aide

theme-system = Système
theme-light = Clair
theme-dark = Sombre

lens-filename = Nom de fichier
lens-content = Contenu
lens-audio = Audio
lens-similarity = Similarité
lens-similarity-section = Vous cherchiez peut-être

parse-error-empty = Saisissez une requête pour commencer.
parse-error-unknown = Syntaxe non reconnue à cet endroit.

action-open = Ouvrir
action-reveal = Afficher dans le dossier
action-copy-path = Copier le chemin
action-copy-name = Copier le nom
action-delete = Supprimer

quick-filter-audio = Audio
quick-filter-video = Vidéo
quick-filter-image = Image
quick-filter-document = Document
quick-filter-executable = Exécutable
quick-filter-archive = Archive

wizard-title = Bienvenue dans Freally Sourcerer
wizard-step-roots = Choisissez ce qu'il faut indexer
wizard-step-hotkey = Choisissez un raccourci global
wizard-step-locale = Choisissez votre langue
wizard-step-theme = Choisissez un thème
wizard-finish = Terminer

# Phase 12 — Settings dialog (PRD §8.1-§8.27).

settings-title = Options
settings-search-placeholder = Rechercher des options…
settings-restore-defaults = Rétablir les valeurs par défaut
settings-ok = OK
settings-cancel = Annuler
settings-apply = Appliquer

# Tree nav groups (PRD §8.1.1).
settings-group-general = Général
settings-group-indexes = Index
settings-group-lenses = Filtres
settings-group-network = Réseau

# Tree nav leaves.
settings-node-ui = Interface
settings-node-home = Accueil
settings-node-search = Recherche
settings-node-results = Résultats
settings-node-view = Affichage
settings-node-context-menu = Menu contextuel
settings-node-fonts-colors = Polices et couleurs
settings-node-keyboard = Clavier
settings-node-history = Historique
settings-node-indexes-top = (niveau supérieur)
settings-node-volumes = Volumes
settings-node-folders = Dossiers
settings-node-file-lists = Listes de fichiers
settings-node-exclude = Exclure
settings-node-https-server = Rechercher depuis un autre PC
settings-node-etp-api = Autres PC
settings-node-privacy = Confidentialité et mises à jour
settings-node-logs = Journaux et débogage
settings-node-backup = Sauvegarde, export, réinitialisation
settings-node-locale = Langue
settings-node-about = À propos

# §8.2 General → UI.
settings-ui-theme = Thème
settings-ui-run-bg = Exécuter en arrière-plan
settings-ui-run-bg-hint = Fermer la fenêtre laisse Sourcerer tourner dans la zone de notification (il faut son icône pour y revenir) ; Fichier › Quitter le ferme.
settings-ui-show-tray = Afficher l'icône dans la zone de notification / barre de menus
settings-ui-single-click-tray = Simple clic dans la zone de notification / barre de menus
settings-ui-new-window-from-tray = Ouvrir une nouvelle fenêtre depuis l'icône de la zone de notification
tray-show = Afficher Freally Sourcerer
settings-ui-new-window-on-launch = Ouvrir une nouvelle fenêtre au lancement de Freally Sourcerer
settings-ui-search-as-you-type = Rechercher à la frappe
settings-ui-select-on-mouse-click = Sélectionner la recherche au clic de souris
settings-ui-focus-on-activate = Activer le focus sur la recherche à l'ouverture
settings-ui-full-row-select = Sélection de la ligne entière
settings-ui-single-click-open = Ouverture en simple clic
settings-ui-underline-titles = Souligner les titres des icônes
settings-ui-row-density = Densité des résultats
settings-ui-row-density-compact = Compacte (32 px)
settings-ui-row-density-comfortable = Confortable (44 px)
settings-ui-show-timing-badges = Afficher les badges de durée par filtre
settings-ui-anim-crossfade = Fondu enchaîné animé du thème

# §8.3 General → Home.
settings-home-match-case = Respecter la casse
settings-home-match-whole-word = Mot entier
settings-home-match-path = Rechercher dans le chemin
settings-home-match-diacritics = Respecter les diacritiques
settings-home-match-regex = Expression régulière
settings-home-search = Recherche (requête par défaut personnalisée)
settings-home-filter = Filtre
settings-home-sort = Tri
settings-home-view = Affichage
settings-home-index = Index
settings-home-default-lens-visibility = Visibilité des filtres par défaut
settings-home-default-lens-result-limits = Limites de résultats des filtres par défaut

# §8.4 General → Search.
settings-search-fast-ascii = Recherche ASCII rapide
settings-search-mp-sep = Rechercher dans le chemin lorsqu'un terme contient un séparateur de chemin
settings-search-mw-fn = Rechercher le nom de fichier entier avec les caractères génériques
settings-search-lit-ops = Autoriser les opérateurs littéraux
settings-search-paren = Autoriser le regroupement par parenthèses
settings-search-env = Développer les variables d'environnement
settings-search-fwd-slash = Remplacer les barres obliques par des barres obliques inverses
settings-search-precedence = Priorité des opérateurs
settings-search-strict-everything = Mode syntaxe stricte Everything
settings-search-auto-regex = Détection automatique des expressions régulières
settings-search-mod-comp = Complétion des modificateurs
settings-search-parse-tree = Afficher l'arbre d'analyse au survol

# §8.5 General → Results.
settings-results-hide-empty = Masquer les résultats lorsque la recherche est vide
settings-results-clear-on-search = Effacer la sélection lors de la recherche
settings-results-close-on-execute = Fermer la fenêtre à l'exécution
settings-results-dbl-path = Ouvrir le chemin par double clic dans la colonne du chemin
settings-results-auto-scroll = Faire défiler automatiquement la vue
settings-results-dquote-copy = Copier entre guillemets comme chemin
settings-results-no-ext-rename = Ne pas sélectionner l'extension lors du renommage
settings-results-sort-date-desc = Trier d'abord par date décroissante
settings-results-sort-size-desc = Trier d'abord par taille décroissante
settings-results-list-focus = Focus sur la liste des résultats
settings-results-icon-prio = Priorité de chargement des icônes
settings-results-thumb-prio = Priorité de chargement des miniatures
settings-results-ext-prio = Priorité de chargement des informations étendues
settings-results-group-by-lens = Grouper les résultats par filtre
settings-results-snippet-inline = Afficher l'aperçu de l'extrait en ligne

# §8.6 General → View.
settings-view-double-buffer = Double mise en mémoire tampon
settings-view-alt-rows = Couleur de ligne alternée
settings-view-row-mouseover = Afficher le survol des lignes
settings-view-highlight-terms = Afficher les termes de recherche en surbrillance
settings-view-status-show-selected = Afficher l'élément sélectionné dans la barre d'état
settings-view-rc-with-sel = Afficher le nombre de résultats avec le nombre d'éléments sélectionnés
settings-view-status-show-size = Afficher la taille dans la barre d'état
settings-view-tooltips = Afficher les info-bulles
settings-view-update-on-scroll = Mettre à jour l'affichage immédiatement après le défilement
settings-view-size-format = Format de taille
settings-view-selection-rect = Rectangle de sélection
settings-view-audio-badges = Afficher les badges LUFS / codec / durée sur les lignes audio
settings-view-similarity-score = Afficher le score de similarité sur les lignes de similarité
settings-view-preview-pane = Volet d'aperçu
settings-view-hover-preview = Afficher un aperçu au survol
settings-view-hover-delay = L’aperçu au survol s’ouvre après
settings-view-hover-delay-option = { NUMBER($seconds, minimumFractionDigits: 2) } s
settings-view-hover-sound = L’aperçu au survol joue le son

# §8.7 General → Context Menu.
settings-context-menu-visibility = Visibilité
settings-context-menu-show = Afficher
settings-context-menu-shift = Afficher uniquement lorsque Maj est enfoncée
settings-context-menu-hide = Masquer
settings-context-menu-command = Macro de commande
settings-context-menu-open-folders = Ouvrir (dossiers)
settings-context-menu-open-files = Ouvrir (fichiers)
settings-context-menu-open-path = Ouvrir le chemin
settings-context-menu-explore = Explorer
settings-context-menu-explore-path = Explorer le chemin
settings-context-menu-copy-name = Copier le nom dans le presse-papiers
settings-context-menu-copy-path = Copier le chemin dans le presse-papiers
settings-context-menu-copy-full-name = Copier le nom complet dans le presse-papiers
settings-context-menu-reveal = Afficher dans Freally Sourcerer
settings-context-menu-send-to = Envoyer vers Freally Sourcerer (chemin)

# §8.8 General → Fonts & Colors.
settings-fc-font = Police
settings-fc-size = Taille
settings-fc-state-normal = Normal
settings-fc-state-highlighted = En surbrillance
settings-fc-state-current-sort = Tri actuel
settings-fc-state-current-sort-h = Tri actuel (en surbrillance)
settings-fc-state-selected = Sélectionné
settings-fc-state-selected-h = Sélectionné (en surbrillance)
settings-fc-state-inactive-selected = Sélectionné inactif
settings-fc-state-inactive-selected-h = Sélectionné inactif (en surbrillance)
settings-fc-foreground = Premier plan
settings-fc-background = Arrière-plan
settings-fc-bold = Gras
settings-fc-italic = Italique
settings-fc-default = Par défaut
settings-fc-per-lens-accent = Accentuation par filtre
settings-fc-theme-inherit = Inverser automatiquement les couleurs personnalisées au changement de thème

# §8.9 General → Keyboard.
settings-keyboard-global-hotkey = Raccourci global
settings-keyboard-hotkey-unavailable = { $chord } est indisponible : un autre programme ou le système l’utilise déjà.
settings-keyboard-new-window = Raccourci Nouvelle fenêtre
settings-keyboard-show-window = Raccourci Afficher la fenêtre
settings-keyboard-toggle-window = Raccourci Basculer la fenêtre
settings-keyboard-show-commands = Afficher les commandes contenant
settings-keyboard-add-chord = + Ajouter une combinaison
settings-keyboard-remove-chord = Supprimer

# §8.10 History.
settings-history-search-enable = Activer l'historique de recherche
settings-history-search-keep = Conserver l'historique de recherche pendant { $days } jours
settings-history-run-enable = Activer l'historique d'exécution
settings-history-run-keep = Conserver l'historique d'exécution pendant { $days } jours
settings-history-clear-now = Effacer maintenant
settings-history-privacy-mode = Mode confidentialité
settings-history-per-lens = Historique par filtre

# §8.11 Indexes (top-level).
settings-ix-database-location = Emplacement de la base de données
settings-ix-multiuser = Nom de fichier de la base de données multi-utilisateurs
settings-ix-compress = Compresser la base de données
settings-ix-recent-changes = Indexer les modifications récentes
settings-ix-file-size = Indexer la taille des fichiers
settings-ix-fast-size-sort = Tri rapide par taille
settings-ix-folder-size = Indexer la taille des dossiers
settings-ix-fast-folder-size-sort = Tri rapide par taille de dossier
settings-ix-date-created = Indexer la date de création
settings-ix-fast-date-created = Tri rapide par date de création
settings-ix-date-modified = Indexer la date de modification
settings-ix-fast-date-modified = Tri rapide par date de modification
settings-ix-date-accessed = Indexer la date d'accès
settings-ix-fast-date-accessed = Tri rapide par date d'accès
settings-ix-attributes = Indexer les attributs
settings-ix-fast-attributes = Tri rapide par attributs
settings-ix-fast-path-sort = Tri rapide par chemin
settings-ix-fast-extension-sort = Tri rapide par extension
settings-ix-force-rebuild = Forcer la reconstruction
settings-ix-compact = Compacter l'index
settings-ix-verify = Vérifier l'index
settings-ix-integrity-policy = Politique d'intégrité de l'index
settings-ix-memory-budget = Budget mémoire de l'indexeur
settings-ix-throttle = Limitation de l'indexation en arrière-plan

# §8.12 Indexes → Volumes.
settings-vol-auto-fixed = Inclure automatiquement les nouveaux volumes fixes
settings-vol-auto-removable = Inclure automatiquement les nouveaux volumes amovibles
settings-vol-detected = Volumes détectés
settings-vol-include = Inclure dans l'index
settings-vol-include-only = Inclure uniquement (glob/regex)
settings-vol-enable-usn = Activer le journal USN
settings-vol-enable-fsevents = Activer le flux FSEvents
settings-vol-enable-inotify = Activer inotify (ou fanotify si privilégié)
settings-vol-buffer = Taille du tampon du journal (Ko)
settings-vol-allocation-delta = Delta d'allocation (Ko)
settings-vol-load-recent = Charger les modifications récentes du journal au démarrage
settings-vol-monitor = Surveiller les modifications
settings-vol-recreate-journal = Recréer le journal
settings-vol-reset-stream = Réinitialiser le flux FSEvents
settings-vol-upgrade-fanotify = Passer à fanotify (polkit)
settings-vol-remove = Supprimer

# §8.13 Indexes → Folders.
settings-folders-watched = Dossiers surveillés
settings-folders-add = Ajouter…
settings-folders-rescan-now = Réanalyser maintenant
settings-folders-rescan-all = Tout réanalyser maintenant
settings-folders-monitor = Tenter de surveiller les modifications
settings-folders-buffer = Taille du tampon
settings-folders-rescan-on-full = Réanalyser lorsque le tampon est plein

# §8.14 Indexes → File Lists.
settings-flists-add = Ajouter…
settings-flists-monitor = Surveiller les modifications
settings-flists-editor = Éditeur de liste de fichiers…
settings-flists-format = Format de la liste de fichiers
settings-flists-format-text = Texte (un chemin par ligne)
settings-flists-format-json = JSON (avec métadonnées)
settings-flists-format-srcb = Bundle Freally (.srcb)

# §8.15 Indexes → Exclude.
settings-exclude-hidden = Exclure les fichiers et dossiers masqués
settings-exclude-system = Exclure les fichiers et dossiers système
settings-exclude-list-en = Activer la liste d'exclusion
settings-exclude-folders = Exclure les dossiers
settings-exclude-include-only-files = Inclure uniquement les fichiers (glob)
settings-exclude-files = Exclure les fichiers (glob)
settings-exclude-os-recommended = Appliquer les exclusions recommandées par l'OS
settings-exclude-by-class = Exclure par classe d'extension

# §8.16 Lenses → Filename.
settings-lf-trigram = Agressivité du préfiltrage par trigrammes
settings-lf-suffix-mem = Budget mémoire du tableau de suffixes
settings-lf-wildcard-limit = Limite d'expansion des caractères génériques
settings-lf-regex-timeout = Délai d'expiration des expressions régulières

# §8.17 Lenses → Content.
settings-lc-enable = Activer le filtre de contenu
settings-lc-time-budget = Budget de temps par document
settings-lc-mem-ceiling = Plafond mémoire par document
settings-lc-snippet-len = Longueur de l'extrait
settings-lc-stop-words = Langue des mots vides
settings-lc-re-extract = Réextraire lors d'un changement de paramètres
settings-lc-verify-blobs = Vérifier les sommes de contrôle des blobs de texte extrait à la lecture

# §8.18 Lenses → Audio.
settings-la-enable = Activer le filtre audio
settings-la-lufs-ref = Standard de référence LUFS
settings-la-peak-compute = Calculer le pic via
settings-la-silence-thresh = Seuil de silence
settings-la-re-extract-modify = Réextraire lors d'un événement de modification

# §8.19 Lenses → Similarity.
settings-ls-enable = Activer le filtre de similarité
settings-ls-sig-size = Taille de signature MinHash (k)
settings-ls-bands = Bandes LSH
settings-ls-recall = Seuil de rappel
settings-ls-result-cap = Plafond de résultats

# §8.20 Lenses → Custom.
settings-custom-registry = Registre
settings-custom-trust = Confiance
settings-custom-refresh-hashes = Actualiser les empreintes

# §8.21-§8.22 Network.
settings-net-bind = Écouter sur l’adresse
settings-net-port = Écouter sur le port
settings-net-token-regen = Créer un nouveau jeton

# §8.23 Privacy & Updates.
settings-privacy-auto-update = Mise à jour automatique
settings-privacy-prerelease = Canal préliminaire
settings-privacy-network-policy = Politique des appels réseau

# §8.24 Logs & Debug.
settings-logs-level = Niveau de journalisation
settings-logs-location = Emplacement du fichier journal
settings-logs-retention = Conservation des journaux
settings-logs-debug-overlay = Afficher la superposition de débogage
settings-logs-open-folder = Ouvrir le dossier des journaux
settings-logs-export-bundle = Exporter le pack de diagnostics

# §8.25 Backup, Export, Reset.
settings-backup-export = Exporter les paramètres
settings-backup-import = Importer les paramètres
settings-backup-export-bookmarks = Exporter le pack de favoris
settings-backup-import-bookmarks = Importer le pack de favoris
settings-backup-reset-all = Réinitialiser tous les paramètres aux valeurs par défaut

# §8.26 Locale.
settings-locale-current = Langue actuelle
settings-locale-rtl-preview = Aperçu de droite à gauche
settings-locale-date-format = Format de date
settings-locale-number-format = Format des nombres

# §8.27 About.
settings-about-version = Freally Sourcerer { $version }
settings-about-license = Licence
settings-about-credits = Crédits
settings-about-notices = Mentions open-source

# --- TASK-098 additions: hints, placeholders, sub-sections, toasts ---

# Wizard polish.
wizard-aria-label = Assistant de première utilisation
wizard-step-of-total = Étape { $step } sur { $total }
wizard-roots-hint = Ajoutez les dossiers ou volumes que vous souhaitez faire surveiller par Freally Sourcerer. Vous pourrez les modifier ultérieurement dans les paramètres des index.
wizard-browse = Parcourir…
wizard-roots-placeholder = …ou collez un chemin
wizard-roots-add = Ajouter
wizard-roots-remove = Supprimer
wizard-roots-empty = Aucune racine configurée pour l'instant.
wizard-locale-hint = Freally Sourcerer est disponible en 18 langues. Vous pourrez en changer plus tard.
wizard-theme-hint = Système suit le paramètre d'apparence de votre OS.
wizard-back = Précédent
wizard-next = Suivant

# Status bar polish.
statusbar-hotkey-hint = Raccourci : { $hotkey }
statusbar-cycle-theme = Changer de thème
statusbar-indexed-suffix = indexés

# Results / lenses.
lens-expand = Développer le filtre
lens-collapse = Réduire le filtre
lens-no-matches = Aucune correspondance dans ce filtre.

# Preview pane.
preview-header = Aperçu
preview-loading = Chargement…
preview-select-file = Sélectionnez un fichier à prévisualiser.
preview-unavailable = Aucun aperçu disponible

# Bookmarks.
bookmarks-label = ★ Favoris
bookmarks-empty-hint = Aucun favori pour l'instant. Appuyez sur Ctrl+D pour enregistrer la requête actuelle.
bookmarks-organize-title = Organiser les favoris
bookmarks-organize-empty = Aucun favori pour l'instant.
bookmarks-rename = Renommer
bookmarks-close = Fermer

# Settings tree extras.
settings-group-history = Historique
settings-group-privacy = Confidentialité et mises à jour
settings-group-logs = Journaux et débogage
settings-group-backup = Sauvegarde, export, réinitialisation
settings-tree-custom-lens = Personnalisé
settings-unsaved-changes = modifications non enregistrées

# About dialog.
about-dialog-title = Freally Sourcerer
about-copyright = Copyright © 2026 Mike Weaver.
about-close = Fermer
about-notices = Mentions des tiers

# Connect endpoint dialog.

# UI panel.
ui-hint = Thème, intégration à la zone de notification / barre de menus, recherche à la frappe, densité des lignes. Parité directe avec voidtools-Everything, plus les ajouts Freally Sourcerer marqués d'un (+).
ui-section-theme = Thème
ui-theme-system-default = Système (par défaut)
ui-section-tray = Zone de notification / Barre de menus
ui-section-search-behavior = Comportement de recherche
ui-section-result-rows = Lignes de résultats
ui-single-click-system-default = Paramètres système (par défaut)
ui-single-click-always = Toujours simple clic
ui-single-click-always-double = Toujours double clic
ui-underline-always = Toujours
ui-underline-on-hover = Au survol
ui-underline-never = Jamais

# Home panel.
home-hint = Valeurs par défaut chargées au lancement de l'application — chaque menu déroulant peut conserver « Utiliser la dernière valeur » ou figer une valeur fixe. La visibilité des filtres / les limites de résultats sont des ajouts Freally Sourcerer (+).
home-section-match = Valeurs de correspondance par défaut
home-section-search-sort = Valeurs de recherche et de tri par défaut
home-search-placeholder = Vide par défaut
home-section-index = Source d'index
home-file-list-path = Chemin de la liste de fichiers
home-https-endpoint = URL du point de terminaison de l'API HTTPS
home-endpoint-token = Jeton (empreinte affichée)

# Backup panel.
backup-section-settings = Paramètres (+)
backup-section-bookmarks = Favoris + Extracteurs personnalisés (+)
backup-section-reset = Réinitialisation
backup-toast-exported = Paramètres exportés vers { $path }
backup-toast-export-failed = Échec de l'export : { $error }
backup-toast-imported = Paramètres importés
backup-toast-import-failed = Échec de l'import : { $error }
backup-toast-bookmarks-exported = Favoris exportés
backup-toast-bookmarks-export-failed = Échec de l'export des favoris : { $error }
backup-toast-bookmarks-imported = Favoris importés
backup-toast-bookmarks-import-failed = Échec de l'import des favoris : { $error }
backup-confirm-reset = Réinitialiser tous les paramètres aux valeurs par défaut ? Cette action est irréversible (la boîte de dialogue reste ouverte).
backup-confirm-import-commands = Ce fichier de paramètres ajoute des commandes personnalisées pouvant exécuter des programmes sur votre ordinateur : { $programs }. Les importer ?
backup-toast-reset = Tous les paramètres ont été réinitialisés

# Keyboard panel.
keyboard-section-global = Raccourcis globaux
keyboard-placeholder-example = Super+Space
keyboard-section-commands = Commandes
keyboard-placeholder-command = identifiant de commande (par ex. file.export_results)
keyboard-placeholder-binding = Ctrl+K, B

# History panel.
history-section-search = Historique de recherche
history-section-run = Historique d'exécution
history-section-privacy = Confidentialité (+)
history-record-filename = Enregistrer l'historique du filtre Nom de fichier
history-record-content = Enregistrer l'historique du filtre Contenu
history-record-audio = Enregistrer l'historique du filtre Audio
history-record-similarity = Enregistrer l'historique du filtre Similarité

# Locale panel.
locale-section-language = Langue (+)
locale-section-time-date = Heure / Date (+)
locale-date-os = Valeur par défaut de l'OS
locale-date-iso8601 = ISO 8601
locale-date-rfc3339 = RFC 3339
locale-date-custom-label = Personnalisé
locale-date-custom-format = Format personnalisé
locale-date-placeholder = YYYY-MM-DD
locale-section-numbers = Nombres (+)
locale-number-os = Valeur par défaut de l'OS
locale-number-custom = Personnalisé
locale-thousands-sep = Séparateur de milliers
locale-decimal-sep = Séparateur décimal

# Folders panel.
folders-hint = Dossiers surveillés supplémentaires en plus des volumes par défaut.
folders-list-title = Dossiers surveillés
folders-empty = Aucun dossier ajouté pour l'instant.
folders-remove = Supprimer
folders-section-title-dynamic = Paramètres pour { $path }
folders-section-schedule = Planification de la réanalyse
folders-schedule-daily = Tous les jours à HH:MM
folders-schedule-hours = Toutes les N heures
folders-schedule-minutes = Toutes les N minutes
folders-minutes = Minutes
folders-network-note = Un dossier sur une autre machine : il n’a pas de journal des modifications lisible par ce PC, il est donc réanalysé selon son calendrier (toutes les 30 minutes sauf si vous le changez), jamais surveillé.
folders-schedule-never = Jamais
folders-hour = Heure
folders-minute = Minute
folders-hours = Heures
folders-id-label = ID du dossier (lecture seule)
folders-select-prompt = Sélectionnez un dossier pour le configurer.
folders-section-extras = Extras Freally Sourcerer (+)
folders-extras-note = La réanalyse à la reprise après veille est activée par défaut dans cette version ; le commutateur rejoindra les contrôles au niveau des dossiers lors de la phase de finition 13.

# Volumes panel.
volumes-hint = Équivalent multiplateforme des panneaux NTFS / ReFS de voidtools-Everything. Détecte automatiquement NTFS / ReFS / exFAT / FAT32 (Win), APFS / HFS+ (macOS), ext4 / Btrfs / ZFS / XFS / F2FS (Linux).
volumes-section-auto-include = Inclusion automatique
volumes-list-title = Volumes détectés
volumes-detecting = Détection…
volumes-empty = Aucun volume détecté.
volumes-select-prompt = Sélectionnez un volume pour le configurer.

# About panel polish.
about-section-version = Version (+)
about-section-license = Licence (+)
about-license-text = Logiciel libre sous licence GNU AGPL, version 3. Une licence commerciale est disponible sur demande.
about-license-spdx = SPDX : { $spdx }
about-section-credits = Crédits (+)
about-credits-inspired = Inspiré par Everything de voidtools.
about-credits-voidtools = voidtools.com
about-credits-repo = Dépôt du projet

# --- Menu bar (PRD §8.28) — every label + submenu + status-bar hover hint ---

# File menu.
menu-file-hint = Contient des commandes pour travailler avec Freally Sourcerer.
menu-file-new-window = Nouvelle fenêtre de recherche
menu-file-open-list = Ouvrir une liste de fichiers…
menu-file-close-list = Fermer la liste de fichiers
menu-file-close = Fermer
menu-file-export-results = Exporter les résultats…
menu-file-exit = Quitter

# Edit menu.
menu-edit-hint = Contient des commandes pour modifier les résultats de recherche.
menu-edit-cut = Couper
menu-edit-copy = Copier
menu-edit-paste = Coller
menu-edit-copy-to-folder = Copier vers le dossier…
menu-edit-move-to-folder = Déplacer vers le dossier…
menu-edit-select-all = Tout sélectionner
menu-edit-invert-selection = Inverser la sélection
menu-edit-delete = Supprimer…
menu-edit-select-dupes = Sélectionner les doublons
menu-edit-keep-oldest = Garder le plus ancien
menu-edit-keep-newest = Garder le plus récent
menu-edit-keep-shortest = Garder le chemin le plus court
delete-confirm-bin-one = Placer ce fichier dans la Corbeille ?
delete-confirm-bin-many = Placer ces { $count } fichiers dans la Corbeille ?
delete-confirm-trash-one = Placer ce fichier dans la Corbeille ?
delete-confirm-trash-many = Placer ces { $count } fichiers dans la Corbeille ?
menu-edit-advanced = Avancé
menu-edit-copy-full-name = Copier le nom complet
menu-edit-copy-path = Copier le chemin
menu-edit-copy-filename = Copier le nom de fichier
menu-edit-copy-as-json = Copier en JSON
menu-edit-copy-with-metadata = Copier avec les métadonnées

# View menu.
menu-view-hint = Contient des commandes pour manipuler l'affichage.
menu-view-filters = Filtres
menu-view-preview = Aperçu
menu-view-status-bar = Barre d'état
menu-view-thumbs-xl = Très grandes miniatures
menu-view-thumbs-l = Grandes miniatures
menu-view-thumbs-m = Miniatures moyennes
menu-view-details = Détails
menu-view-window-size = Taille de la fenêtre
menu-view-window-size-hint = Contient des commandes pour ajuster la taille de la fenêtre.
menu-view-window-small = Petite
menu-view-window-medium = Moyenne
menu-view-window-large = Grande
menu-view-window-auto = Ajustement automatique
menu-view-zoom = Zoom
menu-view-zoom-hint = Contient des commandes pour ajuster la taille de la police et des icônes.
menu-view-zoom-in = Zoom avant
menu-view-zoom-out = Zoom arrière
menu-view-zoom-reset = Réinitialiser
menu-view-sort-by = Trier par
menu-view-sort-by-hint = Contient des commandes pour trier la liste des résultats.
menu-view-sort-name = Nom
menu-view-sort-path = Chemin
menu-view-sort-size = Taille
menu-view-sort-ext = Extension
menu-view-sort-type = Type
menu-view-sort-modified = Date de modification
menu-view-sort-attributes = Attributs
menu-view-sort-run-count = Nombre d'exécutions
menu-view-sort-run-date = Date d'exécution
menu-view-sort-length = Durée
menu-view-sort-similarity = Score de similarité
menu-view-sort-asc = Croissant
menu-view-sort-desc = Décroissant
menu-view-go-to = Aller à
menu-view-refresh = Actualiser
menu-view-theme = Thème
menu-view-theme-hint = Basculer entre les thèmes système, clair ou sombre.
menu-view-lenses = Filtres
menu-view-lenses-hint = Activer ou désactiver la visibilité de chaque filtre dans la liste des résultats.
menu-view-on-top = Au premier plan
menu-view-on-top-hint = Contient des commandes pour garder cette fenêtre au-dessus des autres.
menu-view-on-top-never = Jamais
menu-view-on-top-always = Toujours
menu-view-on-top-while-searching = Pendant la recherche

# Search menu.
menu-search-hint = Contient les options de recherche.
menu-search-match-case = Respecter la casse
menu-search-match-whole-word = Mot entier
menu-search-match-path = Rechercher dans le chemin
menu-search-match-diacritics = Respecter les diacritiques
menu-search-enable-regex = Activer les expressions régulières
menu-search-advanced = Recherche avancée…
menu-search-add-to-filters = Ajouter aux filtres…
menu-search-organize-filters = Organiser les filtres…
menu-search-filter-everything = Tout
menu-search-filter-archive = Compressé (archive)
menu-search-filter-folder = Dossier
menu-search-filter-custom = Filtre personnalisé…

# Bookmarks menu.
menu-bookmarks-hint = Contient des commandes pour travailler avec les favoris.
menu-bookmarks-add = Ajouter aux favoris
menu-bookmarks-organize = Organiser les favoris…

# Tools menu.
menu-tools-hint = Contient les commandes d'outils.
menu-tools-connect = Se connecter à un autre Sourcerer…
menu-tools-disconnect = Se déconnecter de l’autre Sourcerer
menu-tools-file-list-editor = Éditeur de liste de fichiers…
menu-tools-index-maintenance = Maintenance de l'index
menu-tools-index-maintenance-hint = Outils de maintenance de l'index.
menu-tools-verify-index = Vérifier l'index…
menu-tools-compact-index = Compacter l'index…
menu-tools-rebuild-index = Forcer la reconstruction de l'index…
menu-tools-custom-extractor = Gestionnaire d'extracteurs personnalisés…
menu-tools-custom-extractor-hint = Gérer les extracteurs personnalisés isolés dans un bac à sable Wasm.
menu-tools-options = Options…

# Help menu.
menu-help-hint = Contient les commandes d'aide.
menu-help-help = Aide de Freally Sourcerer
menu-help-search-syntax = Syntaxe de recherche
menu-help-regex-syntax = Syntaxe des expressions régulières
menu-help-audio-ref = Référence des modificateurs audio
menu-help-similarity-ref = Référence des modificateurs de similarité
menu-help-cli-options = Options de ligne de commande
menu-help-website = Site web de Freally Sourcerer
menu-help-check-updates = Rechercher des mises à jour…
menu-help-sponsor = Parrainer / Faire un don
menu-help-about = À propos de Freally Sourcerer…

# Result column headers (short forms used in the table header row).
column-name = Nom
column-path = Chemin
column-size = Taille
column-modified = Modifié
column-type = Type
column-ext = Ext
column-sort-by = Trier par { $name }
column-resize = Redimensionner la colonne { $name }

# Section subtitle bars used inside multiple settings panels.
section-behavior = Comportement
section-rendering = Rendu
section-status-bar = Barre d'état
section-display-format = Format d'affichage
section-loading-priority = Priorité de chargement
section-compatibility = Compatibilité
section-storage = Stockage
section-index-fields = Champs d'index
section-maintenance = Maintenance
section-logging = Journalisation
section-tools = Outils
section-privacy = Confidentialité
section-auto-update = Mise à jour automatique (+)
section-bind = Serveur
section-lens = Filtre
section-budgets = Budgets
section-other = Autre
section-per-format-mode = Mode par format
section-loudness = Sonie
section-tuning = Réglage (+)
section-minhash-lsh = Paramètres MinHash + LSH (+)
section-top-level = Niveau supérieur
section-file-globs = Globs de fichiers
section-file-list-settings = Paramètres de la liste de fichiers sélectionnée
section-editor-format = Éditeur + Format (E + +)
section-api-server = PC connectés
section-freally-extras = Extras Freally Sourcerer (+)
section-freally-additions = Ajouts Freally Sourcerer (+)
section-freally-extensions = Extensions Freally Sourcerer (+)

# Common option labels used across several Dropdowns.
opt-use-last-value = Utiliser la dernière valeur
opt-use-last-value-default = Utiliser la dernière valeur (par défaut)
opt-low = Faible
opt-normal-default = Normal (par défaut)
opt-high = Élevé
opt-disabled = Désactivé
opt-off = Désactivé
opt-on-battery = Sur batterie
opt-always = Toujours
opt-clamp-default = Limiter (par défaut)
opt-wrap = Renvoyer à la ligne
opt-none = Aucun
opt-strict-refuse = Strict (refuser les requêtes en cas de corruption)
opt-lenient-warn = Tolérant (avertir mais interroger)
opt-system-default = Valeur par défaut du système
opt-drag-select = Sélection par glissement
opt-auto-binary = Auto (binaire)
opt-auto-decimal = Auto (décimal)

# Unit suffixes shown next to number inputs.
unit-days = jours
unit-b = o
unit-kb = Ko
unit-mb = Mo
unit-gb = Go
unit-tb = To

# Additional dropdown option labels (extractor mode / sort / view / index / pane / precedence / LUFS / peak / log level / update channel).
opt-eager = Immédiat
opt-lazy-default = Différé (par défaut)
opt-on = Activé
opt-on-default = Activé (par défaut)
opt-all = Tout
opt-weekly = Hebdomadaire
opt-monthly = Mensuel
opt-name-asc = Nom croissant
opt-name-desc = Nom décroissant
opt-size-asc = Taille croissante
opt-size-desc = Taille décroissante
opt-modified-asc = Date de modification croissante
opt-modified-desc = Date de modification décroissante
opt-compact = Compact
opt-comfortable = Confortable
opt-details = Détails
opt-thumbnails = Miniatures
opt-local-db-default = Base de données locale (par défaut)
opt-file-list = Liste de fichiers
opt-https-endpoint = Point de terminaison de l'API HTTPS
opt-right-default = Droite (par défaut)
opt-bottom = Bas
opt-or-and-default = OR > AND (par défaut)
opt-and-or = AND > OR
opt-ebu-r128-default = EBU R128 (par défaut)
opt-atsc-a85 = ATSC A/85
opt-spotify = Spotify (-14)
opt-apple-music = Apple Music (-16)
opt-broadcast-film = Film de diffusion (-23)
opt-true-peak = Crête réelle (suréchantillonnage 4×, par défaut)
opt-sample-peak = Crête d'échantillon
opt-auto-per-doc = Auto (par document)
opt-log-error = Erreur
opt-log-warn = Avertissement
opt-log-info-default = Info (par défaut)
opt-log-debug = Débogage
opt-log-trace = Trace


# ---------------------------------------------------------------------
# Build 1 — v0.21.0 (SRC-M01 … SRC-M08)
# Hit-in-context viewer, search-within-results, file-list interop,
# Open with…, advanced copy verbs, terminal-here + custom commands,
# duplicate groups, and the emptiness modifiers.
# Machine-translated draft — pending the pre-v1.0 reviewer pass.
dupe-group-summary = { $count } copies · { $bytes }
dupe-group-same-contents = Même contenu · { $size }
status-comparing-contents = Comparaison des contenus : { $done } fichiers sur { $total }
status-file-list = Liste de fichiers : { $name }
status-file-list-truncated = Affichage des 5 000 premières entrées
refine-label = Dans les résultats
refine-input-label = Affiner les résultats actuels
refine-placeholder = Saisir pour affiner, Entrée pour ajouter
refine-count = { $shown } sur { $total }
refine-remove-chip = Retirer le filtre { $term }
refine-clear = Effacer
refine-close = Fermer la barre d’affinage
menu-search-within-results = Rechercher dans les résultats
ctx-menu-label = Actions sur le résultat
ctx-open = Ouvrir
ctx-reveal = Afficher dans le gestionnaire de fichiers
ctx-view-hits = Voir les occurrences en contexte
ctx-open-with = Ouvrir avec
ctx-open-with-none = Aucune application enregistrée
ctx-loading = Chargement…
ctx-copy-contents = Copier le contenu
ctx-copy-as-file = Copier comme fichier
ctx-copy-path-list = Copier la liste des chemins
ctx-quote-lines = Un par ligne
ctx-quote-quoted = Entre guillemets
ctx-quote-space = Séparés par des espaces
ctx-quote-escaped = Échappés pour le shell
ctx-terminal-here = Ouvrir un terminal ici
ctx-delete = Supprimer…
verb-failed = Échec de { $verb } : { $error }
hitviewer-title = Occurrences dans { $name }
hitviewer-no-matches = Aucune occurrence
hitviewer-match-position = Occurrence { $current } sur { $total }
hitviewer-prev = Précédent
hitviewer-next = Suivant
hitviewer-loading = Extraction…
hitviewer-extractor = Extrait par { $id }
hitviewer-truncated = Document tronqué pour l’affichage
hitviewer-keys = F3 suivant · Maj+F3 précédent · Échap fermer
close = Fermer
toast-dismiss = Ignorer
toast-file-list-opened = { $name } ouvert — { $count } entrées
toast-file-list-open-failed = Impossible d’ouvrir la liste de fichiers : { $error }
toast-export-done = { $written } résultats exportés en { $format }
toast-export-lossy = { $written } résultats sur { $total } exportés en { $format }
toast-export-failed = Échec de l’export : { $error }
toast-search-failed = Échec de la recherche : { $error }
toast-new-window-failed = Impossible d’ouvrir une nouvelle fenêtre de recherche : { $error }
toast-settings-save-failed = Impossible d’enregistrer les paramètres : { $error }
toast-settings-reset-failed = Impossible de rétablir les valeurs par défaut : { $error }
toast-index-root-failed = Impossible d’ajouter { $path } à l’index : { $error }
report-button = Signaler
report-unavailable = La page de signalement n’a pas pu être ouverte.
report-crashed = Freally Sourcerer s’est arrêté de façon inattendue la dernière fois.
report-dismiss = Ignorer
settings-privacy-reports = Un rapport de bug n’est proposé que lorsque Freally Sourcerer rencontre une erreur ou plante. « Signaler » ouvre la page de signalement sur freallyproducts.com dans votre navigateur et montre exactement ce que contient le rapport : l’endroit de l’application où l’erreur s’est produite, la version de l’application et votre système, chaque chemin de fichier étant réduit au seul nom du fichier. Rien n’est envoyé tant que vous ne l’envoyez pas vous-même depuis cette page.
logs-crash-drills = Exercices de rapport de plantage
logs-simulate-crash = Simuler un rapport de plantage
logs-force-crash = Forcer un plantage de test et quitter
updates-check-now = Rechercher des mises à jour
updates-checking = Vérification…
updates-last-checked = Dernière vérification
updates-never-checked = Jamais
updates-current = Vous utilisez la dernière version ({ $current }).
updates-available = La version { $version } est disponible. Vous utilisez { $current }.
updates-confirm-title = Installer la mise à jour
updates-confirm-body = Freally Sourcerer { $version } est disponible.\n\nVous utilisez { $current }. Voulez-vous fermer Freally Sourcerer et installer la nouvelle version maintenant ?
updates-confirm-yes = Oui, installer
updates-confirm-no = Pas maintenant
updates-installing = Téléchargement et installation de { $version }… Freally Sourcerer va se fermer.
updates-failed = Échec de la mise à jour : { $error }
updates-notes-heading = Nouveautés
toast-copied-paths = { $count } chemins copiés
toast-copied-contents = Contenu de { $name } copié
toast-copied-files = { $count } fichiers copiés
settings-node-custom-commands = Commandes personnalisées
settings-custom-commands-hint = Les commandes ajoutées ici apparaissent dans le menu contextuel des résultats. Utilisez { "{" }path{ "}" }, { "{" }dir{ "}" }, { "{" }name{ "}" }, { "{" }stem{ "}" } et { "{" }ext{ "}" } dans les arguments.
settings-custom-commands-empty = Aucune commande personnalisée pour l’instant.
settings-custom-commands-unnamed = Commande sans nom
settings-custom-commands-name = Nom
settings-custom-commands-program = Programme
settings-custom-commands-args = Arguments
settings-custom-commands-extensions = Uniquement pour les extensions
settings-custom-commands-add = Ajouter une commande
did-you-mean-label = Vouliez-vous dire
menu-search-match-phonetic = Correspondance phonétique CJC

# SRC-M13 — Index Health panel + rebuild advisor
menu-tools-index-health = État de l’index…
health-title = État de l’index
health-loading = Lecture de l’état de l’index…
health-all-good = Tous les emplacements surveillés sont à jour.
health-no-watched-roots = Aucun dossier n’est encore indexé.
health-col-volume = Emplacement
health-col-status = État
health-col-lag = Latence
health-col-last-event = Dernier changement
health-col-applied = Appliqués
health-col-dropped = Perdus
health-col-queue = File
health-status-live = En direct
health-status-scan-only = Analyse seule
health-lag-value = { $last } ms (pic { $max } ms)
health-no-events-yet = Aucun changement
health-never = Jamais
health-ago = il y a { $secs } s
health-legend = La latence est le délai entre un changement sur le disque et son apparition dans les résultats. « Appliqués » compte les événements indexés, les événements fusionnés entre parenthèses.
health-extraction-untracked = La file d’extraction de contenu n’est pas encore suivie.
health-extraction-backlog = File d’extraction de contenu : { $count }
health-fix-rebuild = Reconstruire l’index
health-advice-journal-stream-reset = Le système d’exploitation a supprimé le flux de changements de { $root }. Les changements survenus entre-temps manquent à l’index — une reconstruction les rétablit.
health-advice-events-dropped = { $count } changements sur { $root } sont arrivés plus vite qu’ils ne pouvaient être indexés et ont été perdus. Une reconstruction les rétablit.
health-advice-not-monitoring = Les changements sur { $root } ne sont pas suivis : les résultats ne se mettent à jour qu’après une nouvelle analyse.
health-advice-high-lag = Les changements sur { $root } mettent jusqu’à { $count } ms à apparaître dans les résultats.
health-advice-queue-saturated = La file de changements de { $root } est presque pleine ({ $count } en attente) ; des changements risquent d’être perdus.

# SRC-M14 — offline removable-volume catalogs
results-offline-badge = hors ligne — { $name }
results-similarity-score = similarité { $score }
results-offline-badge-title = Le disque contenant ce fichier n’est pas connecté. L’entrée provient du catalogue que Freally Sourcerer conserve de cet appareil.

# SRC-M15 bulk rename + SRC-M16 undo/redo
menu-edit-undo = Annuler
menu-edit-redo = Rétablir
menu-edit-bulk-rename = Renommer…
rename-title = Renommer { $count } éléments
rename-find = Rechercher
rename-replace = Remplacer par
rename-use-regex = Expression régulière
rename-ignore-case = Ignorer la casse
rename-part = Appliquer à
rename-part-stem = Nom sans extension
rename-part-full = Nom complet
rename-case = Casse
rename-case-none = Inchangée
rename-case-lower = minuscules
rename-case-upper = MAJUSCULES
rename-case-title = Casse De Titre
rename-counter-start = Compteur à partir de
rename-hint = Utilisez { "{" }n{ "}" } pour un compteur, { "{" }n:03{ "}" } pour le compléter. Avec les expressions régulières, $1 insère un groupe.
rename-col-before = Avant
rename-col-after = Après
rename-col-status = État
rename-status-ok = Sera renommé
rename-status-unchanged = Inchangé
rename-status-invalid = Nom invalide
rename-status-collision = Deux fichiers auraient le même nom
rename-status-exists = Un fichier porte déjà ce nom
rename-invalid-empty = Le nom serait vide
rename-invalid-path-separator = Le nom ne peut pas contenir de séparateur de dossier
rename-invalid-dot-name = Le nom ne peut pas être . ou ..
rename-invalid-forbidden-character = Le nom contient un caractère interdit
rename-invalid-reserved-name = Le nom est réservé par le système
rename-invalid-bad-pattern = Le motif de recherche est invalide
rename-summary = { $count } fichiers seront renommés.
rename-blocked = Corrigez les lignes signalées avant de renommer. Rien n’est modifié entre-temps.
rename-apply = Renommer
rename-toast-done = { $count } fichiers renommés
rename-nothing-selected = Sélectionnez d’abord des résultats.
ops-toast-undone = Annulé — { $count } fichiers restaurés
ops-toast-redone = Rétabli — { $count } fichiers renommés à nouveau
about-portable-on = Le mode portable est activé
about-portable-hint = Votre index, vos réglages et vos favoris restent dans ce dossier. Rien n'est écrit sur cet ordinateur.
settings-results-natural-sort = Tri naturel (file2 avant file10)
menu-search-ignore-punctuation = Ignorer la ponctuation
menu-search-ignore-whitespace = Ignorer les espaces
regex-builder-title = Constructeur d’expressions régulières
regex-builder-placeholder = Saisis un motif, par ex. ^rapport-\d+
regex-builder-match-count = { $matched } noms sur { $total } affichés correspondent
regex-builder-no-results = Lance d’abord une recherche : le constructeur teste ton motif sur les noms affichés.
regex-builder-cheatsheet = Aide-mémoire
regex-builder-flavor-note = Syntaxe Rust. Ni rétroréférences ni assertions arrière — le moteur de recherche ne les gère pas.
regex-builder-use = Utiliser ce motif
regex-cheat-any = N’importe quel caractère
regex-cheat-classes = Chiffre, caractère de mot, espace
regex-cheat-set = Un de l’ensemble, ou aucun de l’ensemble
regex-cheat-repeat = Zéro ou plus, un ou plus, facultatif
regex-cheat-count = Exactement, au moins, ou un intervalle
regex-cheat-anchor = Début et fin du nom
regex-cheat-alt = L’un ou l’autre
regex-cheat-inline-flag = Ignorer la casse à partir d’ici
regex-cheat-noncapturing = Grouper sans capturer
regex-cheat-escape = Échapper un caractère spécial
quicklook-title = Grand aperçu
quicklook-position = { $at } sur { $total }
quicklook-hint = Les flèches parcourent les résultats · Espace ou Échap ferme
quicklook-open-native = Ouvrir dans Coup d’œil (macOS)
menu-view-sidebar = Barre latérale
sidebar-title = Barre latérale
sidebar-bookmarks = Favoris
sidebar-filters = Filtres
sidebar-volumes = Volumes
sidebar-recent = Recherches récentes
sidebar-no-bookmarks = Aucun favori pour le moment
sidebar-no-volumes = Aucun volume indexé
sidebar-no-recent = Rien pour le moment
sidebar-clear-recent = Effacer
menu-tools-permission-health = État des autorisations…
permissions-title = État des autorisations
permissions-all-clear = Tout ce que vous avez demandé à Freally Sourcerer d'indexer était lisible.
permissions-summary = { $denied } dossiers n'ont pas pu être lus (accès refusé) et { $other } ont échoué pour d'autres raisons. Les fichiers qu'ils contiennent ne sont pas indexés et n'apparaîtront pas dans les résultats.
permissions-truncated = { $dropped } autres ont été comptés mais ne sont pas listés.
permissions-how-to-fix = Comment corriger
permissions-by-volume = Où
permissions-group-counts = { $denied } refusés · { $other } autres
permissions-macos-granted = Freally Sourcerer dispose déjà de l'accès complet au disque. Les dossiers ci-dessous sont protégés par autre chose — vérifiez leur propriétaire et leurs autorisations.
permissions-macos-steps = macOS protège ces dossiers tant que vous n'accordez pas l'accès complet au disque. Ouvrez Confidentialité et sécurité → Accès complet au disque, activez Freally Sourcerer, quittez puis rouvrez Freally Sourcerer et relancez une analyse.
permissions-macos-open-settings = Ouvrir les réglages d'accès complet au disque
permissions-macos-undetermined = Freally Sourcerer n'a pas pu déterminer si l'accès complet au disque est déjà accordé ; ce n'est donc peut-être pas la cause.
permissions-linux-steps = Votre utilisateur ne peut pas lire ces chemins. Vérifiez le propriétaire et le mode du dossier, ou montez le système de fichiers avec des droits que votre compte peut traverser. Indexer des chemins système peut exiger que le démon s'exécute avec des privilèges élevés.
permissions-windows-steps = Une règle d'accès Windows refuse votre compte. Ouvrez Propriétés → Sécurité du dossier pour voir la règle applicable, ou exécutez le service d'index sous un utilisateur autorisé à le lire.
permissions-generic-steps = Le système d'exploitation a refusé de lire ces chemins. Vérifiez leurs autorisations.
status-paths-skipped = { $count } dossiers ignorés
media-open-externally = Ouvrir dans le lecteur système
media-play-pause = Lire ou mettre en pause
media-seek = Se déplacer
media-loop = Boucle
media-volume = Volume

ops-not-undoable-trash-restore-unsupported = This delete cannot be undone: macOS does not let apps restore from the Trash. Open the Trash in Finder and use Put Back.
ops-not-undoable-source-changed = This cannot be undone: the file has moved or changed since the operation.

# SRC-N01 .. N07 — la lentille de propriétés. Les noms de propriétés sont dérivés de la clé du registre et ne sont pas traduits.
lens-property = Propriétés
settings-lp-blurb = Lit les en-têtes des fichiers — dimensions d'image, EXIF, auteurs de documents, architecture des binaires — dès qu'une recherche s'y intéresse, puis garde la réponse jusqu'à modification du fichier.
settings-lp-enable = Activer la lentille de propriétés
settings-lp-budget = Budget d'extraction par fichier
section-lp-groups = Groupes de propriétés
section-lp-columns = Colonnes
settings-lp-auto-layouts = Changer les colonnes automatiquement quand un seul type est sélectionné
section-lp-sqlite = Bases SQLite
settings-lp-sqlite-blurb = Les noms de tables et de colonnes sont toujours indexés. Le contenu des lignes ne l'est pas, sauf activation : une base dans un dossier de téléchargements, ce sont les données applicatives de quelqu'un.
settings-lp-sqlite-rows = Indexer les premières lignes des colonnes de texte
column-add = Ajouter une colonne
column-remove = Supprimer la colonne { $name }
stats-title = Statistiques des résultats
stats-open-hint = Afficher les statistiques de ces résultats
stats-loading = Synthèse en cours…
stats-failed = Impossible de résumer ces résultats : { $error }
stats-truncated = Les 200 000 premières correspondances ont été comptées ; chaque nombre ci-dessous est un minimum.
stats-files = Fichiers
stats-folders = Dossiers
stats-total-bytes = Taille totale
stats-dupe-groups = Groupes de doublons
stats-dupe-freed = Libéré en gardant un de chaque
stats-extremes = Extrêmes
stats-largest = Le plus gros
stats-oldest = Le plus ancien
stats-newest = Le plus récent
stats-by-kind = Par catégorie
stats-by-extension = Par extension
yes = Oui
no = Non

## Property names (Build 5, TASK-017)
## One per property in the registry (crates/freally-properties/src/registry.rs);
## `xtask i18n-lint` fails on a property with no name here.
property-width = Largeur
property-height = Hauteur
property-dimensions = Dimensions
property-aspect-ratio = Format d'image
property-orientation = Orientation
property-megapixels = Mégapixels
property-bit-depth = Profondeur de couleur
property-color-space = Espace colorimétrique
property-has-alpha = Avec transparence
property-animated = Animé
property-frame-count = Nombre d'images
property-progressive = Progressif
property-icc-profile = Profil ICC
property-date-taken = Date de prise de vue
property-camera-make = Marque de l'appareil
property-camera-model = Modèle de l'appareil
property-iso = ISO
property-aperture = Ouverture
property-focal-length = Distance focale
property-flash = Flash
property-has-gps = Avec GPS
property-video-codec = Codec vidéo
property-container = Conteneur
property-duration = Durée
property-resolution = Résolution
property-framerate = Fréquence d'images
property-video-bitrate = Débit vidéo
property-audio-tracks = Pistes audio
property-subtitle-tracks = Pistes de sous-titres
property-author = Auteur
property-title = Titre
property-subject = Sujet
property-keywords = Mots-clés
property-page-count = Nombre de pages
property-word-count = Nombre de mots
property-created-with = Créé avec
property-binary-type = Type de binaire
property-product-name = Nom du produit
property-company = Société
property-file-version = Version du fichier
property-product-version = Version du produit
property-signature = Signature
property-publisher = Éditeur
property-package-name = Nom du paquet
property-package-version = Version du paquet
property-package-arch = Architecture du paquet
property-package-vendor = Fournisseur du paquet
property-package-format = Format du paquet
property-bundle-id = Identifiant du paquet
property-link-target = Cible du raccourci
property-link-args = Arguments du raccourci
property-link-type = Type de raccourci
property-broken-link = Raccourci rompu
property-entry-count = Nombre d'entrées
property-compression-ratio = Taux de compression
property-encrypted-archive = Archive chiffrée
property-multi-volume = Multivolume
property-uncompressed-size = Taille décompressée
property-font-family = Famille de police
property-font-style = Style de police
property-font-weight = Graisse de police
property-glyph-count = Nombre de glyphes
property-font-scripts = Écritures
property-font-embedding = Incorporation
property-from = De
property-mail-to = À
property-mail-date = Date d'envoi
property-attachment-count = Nombre de pièces jointes
property-message-count = Nombre de messages
property-table-count = Nombre de tables
property-table-names = Noms des tables
property-column-names = Noms des colonnes
property-row-count = Nombre de lignes
property-artist = Artiste
property-album-artist = Artiste de l'album
property-album = Album
property-genre = Genre
property-year = Année
property-track = Piste
property-composer = Compositeur
property-loop = Boucle
property-root-note = Note fondamentale
property-tempo = Tempo
property-beats = Temps

## EULA: the fleet's one form (the eula-kit), File Manager's words
eula-title = Contrat de licence utilisateur final
eula-version = Version { $version }
eula-intro = Veuillez lire le contrat ci-dessous. Vous devez l'accepter avant d'utiliser Freally Sourcerer.
eula-scroll-hint = Faites défiler jusqu'à la fin pour activer « J'accepte ».
eula-thanks = Merci de votre lecture.
eula-agree = J'accepte
eula-decline = Refuser et quitter
eula-error = Impossible d'enregistrer l'acceptation : { $error }

## The title bar the app draws (the owner, 2026-11-17: the ring on it, and its colour with light and dark)
titlebar-minimize = Réduire
titlebar-maximize = Agrandir
titlebar-restore = Niveau inférieur
titlebar-close = Fermer

## The hover preview: a square beside the pointer after three seconds on a file name (the owner, 2026-11-17)
hover-preview-label = Aperçu de { $name }
peek-play = Lire

## Build 8: tags, notes and collections (kept beside the index, never in the files)
ctx-tags = Étiquettes…
ctx-note = Note…
ctx-add-to-collection = Ajouter à une collection
ctx-new-collection = Nouvelle collection…
ctx-remove-from-collection = Retirer de la collection
tags-title-one = Étiquettes de { $name }
tags-title-many = Étiquettes de { $count } fichiers
tags-none = Aucune étiquette pour l'instant.
tags-remove = Retirer { $tag }
tags-keep = Garder { $tag }
tags-add-label = Ajouter des étiquettes
tags-add-placeholder = travail, urgent
tags-hint = Séparez les étiquettes par des virgules. Elles sont gardées à côté de l'index, jamais dans le fichier.
note-title = Note sur { $name }
note-label = Note
note-hint = Une note vide retire la note.
collection-new-title = Nouvelle collection
collection-rename-title = Renommer { $name }
collection-name-label = Nom
collection-name-quote = Un nom ne peut pas contenir de guillemet droit double.
collection-delete-confirm = Supprimer la collection { $name } ? Ses fichiers restent où ils sont.
sidebar-collections = Collections
sidebar-no-collections = Aucune pour l'instant : clic droit sur un résultat, puis Ajouter à une collection.
sidebar-collection-rename = Renommer { $name }
sidebar-collection-delete = Supprimer { $name }
annotation-failed = Non enregistré : { $error }
toast-tags-saved-one = Étiquettes enregistrées
toast-tags-saved-many = Étiquettes enregistrées sur { $count } fichiers
toast-note-saved = Note enregistrée
toast-note-removed = Note retirée
toast-added-to-collection = { $count } ajouté(s) à { $name }
toast-removed-from-collection = { $count } retiré(s) de { $name }
toast-collection-renamed = Renommée en { $name }
toast-collection-deleted = { $name } supprimée

## Build 9 (TASK-050): Search › Organize Macros
menu-search-organize-macros = Organiser les macros…
macros-title = Macros
macros-hint = Une macro tient lieu d'une recherche : nommez-la ici, puis tapez son nom suivi de deux-points dans une recherche, comme work:. Écrivez $1$ dans sa recherche pour qu'elle prenne une valeur, comme by:lovelace.
macros-empty = Aucune macro pour l'instant.
macros-name = Nom
macros-add = Ajouter
macros-save = Enregistrer
macros-edit = Modifier
macros-refused = Non conservée : { $reason }
macros-query = Recherche

## Build 9 (TASK-051): snapshots
menu-file-save-snapshot = Enregistrer un instantané…
menu-search-snapshots = Instantanés…
snapshots-title = Instantanés
snapshots-save-label = Enregistrer la recherche à l'écran sous le nom
snapshots-save = Enregistrer l'instantané
snapshots-empty = Aucun instantané pour l'instant.
snapshots-meta = Fichiers : { $count } · pris le { $date }
snapshots-compare = Comparer avec maintenant
snapshots-since = Depuis « { $name } »
snapshots-added = Ajoutés : { $count }
snapshots-gone = Disparus : { $count }
snapshots-changed = Modifiés : { $count }
snapshots-unchanged = Rien n'a changé depuis.
snapshots-refused = Non effectué : { $reason }

## Build 9 (TASK-052): monitors
menu-search-monitor = Surveiller cette recherche…
monitors-title = Surveillances
monitors-add-label = Surveiller la recherche à l'écran sous le nom
monitors-add = Surveiller
monitors-empty = Aucune surveillance pour l'instant.
monitors-new-count = Nouveaux : { $count }
monitors-paused = En pause tant que le mode confidentialité est activé
monitors-open = Ouvrir
monitors-opened = Nouveaux depuis la dernière fois : { $count }
monitors-none-new = Rien de nouveau depuis la dernière fois.
monitors-refused = Non effectué : { $reason }
monitors-toast = { $name } : { $count } nouveaux
sidebar-monitors = Surveillances
sidebar-no-monitors = Aucune surveillance

## Build 9 (TASK-053): file hashes
checksum-ask = Trouver cette somme de contrôle lit { $files } fichiers ({ $size }). Les lire maintenant ?

# The terminal interface (`freally tui`, Build 12).
tui-prompt = Rechercher
tui-hint = ↑↓ se déplacer · Tab lentille suivante · Entrée afficher le chemin · Échap quitter
tui-type-to-search = Tapez pour rechercher
tui-searching = Recherche…
tui-no-matches = Aucun résultat
tui-error = L'indexeur n'a pas répondu : { $error }

# Options › Indexes › Catalogues (Build 13).
settings-node-catalogues = Catalogues
catalogues-hint = Chaque disque que Sourcerer a indexé, branché ou non. Les fichiers d'un disque débranché restent trouvables ; renommez un catalogue pour distinguer les disques, ou oubliez celui que vous ne rebrancherez pas.
catalogues-empty = Aucun disque n'a encore été indexé.
catalogues-online = Branché
catalogues-offline = Non branché
catalogues-name = Nom
catalogues-rename = Renommer
catalogues-mount = Monté sur
catalogues-last-seen = Vu pour la dernière fois
catalogues-holds = Contient
catalogues-totals = Fichiers : { $files } · { $size }
catalogues-forget = Oublier…
catalogues-forget-plugged-in = Un disque branché ne peut pas être oublié.
catalogues-forget-confirm = Oublier « { $name } » ? Ses fichiers quittent l'index de Sourcerer (fichiers : { $files }, { $size }) ; les fichiers du disque ne sont pas touchés. Rebranché, il est indexé à nouveau.
catalogues-forgotten = « { $name } » oublié (fichiers : { $files }).
catalogues-failed = Les catalogues n'ont pas pu être modifiés : { $error }

# Settings ▸ Accessibility (2026-12-05)
settings-node-accessibility = Accessibilité
a11y-hint = Les couleurs porteuses de sens sont repeintes selon le mode choisi ; chaque sens est aussi donné par un mot ou un signe.
a11y-color-vision = Vision des couleurs
a11y-color-vision-none = Standard
a11y-color-vision-red-green = Rouge-vert
a11y-color-vision-blue-yellow = Bleu-jaune
a11y-color-vision-mono = Monochrome
a11y-contrast = Contraste
a11y-contrast-system = Comme le système
a11y-contrast-normal = Normal
a11y-contrast-high = Élevé
a11y-motion = Mouvement
a11y-motion-system = Comme le système
a11y-motion-on = Réduit
a11y-motion-off = Complet
a11y-text-size = Taille du texte

# Build 13 (2026-12-05): search another PC's Sourcerer, and let other PCs search this one
lan-intro = Laissez vos autres PC du même réseau domestique rechercher dans l’index de ce PC. Ils voient les noms des fichiers et des dossiers, leur emplacement, leur taille et leur date, jamais le contenu d’un fichier. Seul un PC à une adresse de réseau privé qui détient le jeton peut entrer. Rien n’écoute tant que vous ne l’activez pas, et rien n’est annoncé sur le réseau.
lan-enable = Laisser d’autres PC rechercher dans celui-ci
lan-listening = À l’écoute sur { $address }.
lan-not-listening = Pas à l’écoute : { $error }
lan-off = Arrêté : rien n’écoute.
lan-started = D’autres PC peuvent maintenant rechercher dans celui-ci.
lan-fingerprint = Le certificat de ce PC (l’autre PC affiche le même lors de sa première connexion) :
lan-token-section = Jeton
lan-token-once = Le jeton, affiché cette seule fois. Copiez-le sur l’autre PC :
lan-token-copy = Copier le jeton
lan-token-copied = Jeton copié.
lan-token-kept = Un jeton est défini. Il n’est affiché qu’à sa création : créez-en un nouveau si vous en avez de nouveau besoin (l’ancien cesse alors de fonctionner).
lan-token-none = Un jeton est créé à la première activation.
lan-token-made = Nouveau jeton créé ; l’ancien ne fonctionne plus.
lan-failed = Échec : { $error }
lan-remotes-intro = Les PC auxquels celui-ci s’est connecté, et le certificat que chacun a montré la première fois. Oubliez-en un pour vous y reconnecter après qu’il a créé un nouveau certificat.
lan-remotes-none = Aucun pour l’instant. Outils › Se connecter à un autre Sourcerer… s’y connecte.
lan-remotes-forget = Oublier
lan-remotes-forget-named = Oublier { $name }
lan-remotes-searched = en cours de recherche
connect-title = Se connecter à un autre Sourcerer
connect-address = Adresse :
connect-token = Jeton :
connect-hint = L’adresse de l’autre PC sur votre réseau domestique, par exemple 192.168.1.20 (ajoutez :port si ce n’est pas 7437), et le jeton affiché dans ses Options › Rechercher depuis un autre PC. Laissez le jeton vide pour un PC auquel vous vous êtes déjà connecté.
connect-go = Se connecter
connect-trust-question = Ce certificat a répondu. Comparez-le avec celui de Options › Rechercher depuis un autre PC sur ce PC, et ne vous connectez que s’ils sont identiques :
connect-trust = Ils sont identiques : se connecter
connect-connected = Recherche maintenant dans { $name }.
connect-error-address = Ce n’est pas une adresse.
connect-error-unreachable = Impossible de l’atteindre : { $error }
connect-error-changed = Son certificat a changé depuis votre dernière connexion. Si ce PC en a créé un nouveau, oubliez-le dans Options › Autres PC, puis reconnectez-vous.
connect-error-token = Le jeton a été refusé.
connect-error-tries = Trop de jetons erronés : réessayez dans une minute.
connect-error-not-connected = Pas connecté à un autre PC.
connect-error-refused = Refusé : { $error }
results-remote-badge = sur { $name }
results-remote-badge-title = Trouvé sur un autre PC : il s’ouvre sur ce PC-là, pas ici
remote-open-there = { $name } est sur { $pc } : ouvrez-le sur ce PC.
