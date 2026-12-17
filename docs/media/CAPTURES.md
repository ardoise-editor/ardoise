# Médias du site Ardoise — liste des captures à faire

Déposez chaque fichier dans ce dossier (`docs/media/`) **avec exactement le nom indiqué** : le site l'affiche automatiquement à la place du cadre « à venir ». **Chaque média existe en deux langues** : `nom.ext` = interface en français, `nom-en.ext` = interface en anglais (ex. `hero.png` et `hero-en.png`, `tour.mp4` et `tour-en.mp4`, poster `tour-en.jpg`).

## Par où commencer

**Prio 1** (20 fichiers) = l'essentiel : le site est déjà présentable avec eux seuls. **Prio 2** = pages des plugins. **Prio 3** = pages du guide. Tant qu'un fichier manque, le site affiche un cadre qui dit quoi capturer : rien ne casse.

## Conseils

- **Captures** : PNG, fenêtre d'Ardoise seule (sans la barre de titre du système), thème **sombre** par défaut (sauf mention contraire), police de texte lisible, un projet réaliste ouvert (pas de données personnelles). Largeur recommandée 1600 px ; ratio indiqué pour chaque capture (le cadre recadre en haut à gauche).
- **Vidéos** : MP4 H.264, **sans son**, 6 à 15 secondes, en boucle, 1280×800 environ. Une image d'aperçu optionnelle du même nom en `.jpg` est utilisée comme poster.
- Conversion : `ffmpeg -i capture.mkv -an -vf scale=1280:-2 -c:v libx264 -crf 26 -pix_fmt yuv420p -movflags +faststart nom.mp4`
- Enregistrement Linux : OBS Studio ou Kooha (Wayland) ; capture : outil de capture de GNOME (`Maj+Impr`) ou Flameshot.
- Poster : `ffmpeg -i nom.mp4 -frames:v 1 nom.jpg`

## Vidéos (12)

| Prio | Fichier | À montrer | Page |
|---|---|---|---|
| 1 | `goto-definition.mp4` | Ctrl+clic sur un appel de fonction : le fichier de la définition s'ouvre à la bonne ligne ; puis Alt+← pour revenir. Sur un projet réel (le code d'Ardoise convient). | index.html |
| 1 | `tour.mp4` | Ouvrir un projet, deux onglets, recherche partout, changer de thème, ouvrir les Préférences. Court et rythmé. | index.html |
| 1 | `welcome-first-launch.mp4` | La fenêtre d'accueil : langue, thème, taille du texte, puis installation de plugins en un clic. | index.html |
| 1 | `plugins-install.mp4` | Préférences › Plugins : chercher « Git », installer, le panneau apparaît dans l'éditeur. | index.html |
| 1 | `plugin-git-demo.mp4` | Parcours complet : modifier un fichier, voir les lignes marquées, indexer, commit et push depuis le panneau. | plugin-git.html |
| 1 | `plugin-database-demo.mp4` | Se connecter à une base (le Docker de test fait très bien l'affaire), ouvrir une table, modifier une cellule, voir le SQL puis Commit. | plugin-database.html |
| 2 | `plugin-tasks-demo.mp4` | Lancer « test » puis cliquer sur une erreur : le fichier s'ouvre à la bonne ligne. | plugin-tasks.html |
| 2 | `plugin-terminal-demo.mp4` | Lancer une commande qui échoue, Ctrl+clic sur fichier:ligne : l'éditeur ouvre le fichier à la ligne. | plugin-terminal.html |
| 3 | `guide-lines.mp4` | Dupliquer une ligne, la déplacer avec Alt+Maj+↑, commenter un bloc, puis trier des lignes depuis la palette. | guide-editing.html |
| 3 | `guide-multicursor.mp4` | Un nom de variable : Alt+J trois fois, puis le renommer partout d'un coup. | guide-editing.html |
| 3 | `guide-everywhere-tabs.mp4` | Ouvrir Rechercher partout, taper un nom, parcourir les onglets Fichiers / Symboles / Actions, ouvrir un résultat. | guide-search.html |
| 3 | `guide-theme-switch.mp4` | Basculer du thème sombre au thème clair dans Préférences › Apparence, puis activer le contraste élevé. | guide-preferences.html |

## Captures d'écran (47)

| Prio | Fichier | À montrer | Ratio | Page |
|---|---|---|---|---|
| 1 | `hero.png` | La fenêtre d'Ardoise entière : barre latérale avec un projet, 3 onglets ouverts, un fichier Rust coloré, barre d'état. C'est la vitrine : soignez-la. | 16/10 | index.html |
| 1 | `editing.png` | Fenêtre avec un fichier Markdown en mode « Divisé » (texte et aperçu côte à côte), pliage visible dans la marge, minimap à droite. | 16/10 | index.html |
| 1 | `search-everywhere.png` | La fenêtre « Rechercher partout » ouverte sur l'onglet Tout, avec une saisie et des résultats de plusieurs types. | 16/10 | index.html |
| 1 | `workspace.png` | Barre latérale avec le panneau Projets déplié et le panneau Scratch ouvert, deux fichiers côte à côte en éditeur divisé. | 16/10 | index.html |
| 1 | `theme-dark.png` | La même fenêtre en thème sombre (le même fichier ouvert que dans le thème clair, pour les comparer). | 16/10 | index.html |
| 1 | `theme-light.png` | La même fenêtre en thème clair, même fichier, même position. | 16/10 | index.html |
| 1 | `welcome.png` | La fenêtre d'accueil du premier lancement (« Bienvenue dans Ardoise ») avec la liste des plugins à installer. Pour la revoir : désinstaller avec le script, ou lancer avec un dossier de données vide. | 16/10 | install.html |
| 1 | `plugins-preferences.png` | Préférences › Plugins : la liste des plugins officiels avec le champ de recherche, certains installés, d'autres non. | 16/10 | extensions.html |
| 1 | `plugin-git-commit.png` | Panneau Git, onglet Commit : fichiers modifiés, message en cours de saisie, diff d'un fichier ouvert à côté. | 16/10 | plugin-git.html |
| 1 | `plugin-git-log.png` | Onglet Log : le graphe d'historique avec plusieurs branches, un commit sélectionné et ses fichiers. | 16/10 | plugin-git.html |
| 1 | `plugin-database-tree.png` | Barre latérale avec une source PostgreSQL dépliée (schémas, tables) et une table ouverte dans un onglet. | 16/10 | plugin-database.html |
| 1 | `plugin-database-console.png` | Console SQL sous l'éditeur : une requête, son résultat, la liste de complétion ouverte. | 16/10 | plugin-database.html |
| 1 | `plugin-api-request.png` | Une requête POST JSON avec en-têtes, et la réponse (statut, temps, corps coloré) dessous. | 16/10 | plugin-api.html |
| 1 | `plugin-terminal-panel.png` | Panneau terminal sous l'éditeur avec deux onglets de shell et une sortie colorée. | 16/10 | plugin-terminal.html |
| 2 | `plugin-git-merge.png` | Résolution d'un conflit dans la vue à trois colonnes. | 16/10 | plugin-git.html |
| 2 | `plugin-git-tabs.png` | Le panneau Git avec les onglets Git, GitHub et GitLab, et un seul bouton Git dans la barre d'activité. | 16/10 | plugin-git.html |
| 2 | `plugin-github-connect.png` | L'onglet GitHub du panneau Git avant la connexion : le jeton demandé pour github.com. | 16/10 | plugin-github.html |
| 2 | `plugin-gitlab-connect.png` | L'onglet GitLab du panneau Git avant la connexion : le jeton demandé pour gitlab.com. | 16/10 | plugin-gitlab.html |
| 2 | `plugin-database-diagram.png` | Diagramme ER d'un schéma d'exemple. | 16/10 | plugin-database.html |
| 2 | `plugin-database-designer.png` | Concepteur de table ouvert (colonnes, index) avec le SQL généré. | 16/10 | plugin-database.html |
| 2 | `plugin-api-collections.png` | Panneau des collections et environnements, avec une variable {{base_url}}. | 16/10 | plugin-api.html |
| 2 | `plugin-api-tests.png` | Résultat des tests d'une collection exécutée. | 16/10 | plugin-api.html |
| 2 | `plugin-lint-problems.png` | Un fichier avec des soulignements d'erreurs/avertissements et le menu des problèmes. | 16/10 | plugin-lint.html |
| 2 | `plugin-lint-fix.png` | La correction proposée dans la bulle d'un problème. | 16/10 | plugin-lint.html |
| 2 | `plugin-spell-underline.png` | Un fichier Markdown avec quelques fautes soulignées et le menu de suggestions ouvert. | 16/10 | plugin-spell.html |
| 2 | `plugin-history-panel.png` | Panneau d'historique d'un fichier : liste des révisions avec labels, diff avec l'état actuel. | 16/10 | plugin-history.html |
| 2 | `plugin-tasks-panel.png` | Panneau Tâches d'un projet Rust (build, test, run) avec une erreur de compilation cliquable. | 16/10 | plugin-tasks.html |
| 2 | `plugin-remote-panel.png` | Panneau Fichiers distants : un dossier d'une machine, un fichier ouvert dans un onglet, un terminal sur la machine. | 16/10 | plugin-remote.html |
| 2 | `plugin-docker-panel.png` | Panneau Docker : l'arbre des projets Compose, conteneurs, images, volumes et réseaux, avec l'état de chaque conteneur. | 16/10 | plugin-docker.html |
| 2 | `plugin-docker-container.png` | Onglet d'un conteneur : informations, statistiques en direct (courbes de CPU et de mémoire) et fichiers. | 16/10 | plugin-docker.html |
| 2 | `plugin-docker-compose.png` | Un fichier compose.yml avec le ▶ dans la marge sur chaque service et ses problèmes signalés. | 16/10 | plugin-docker.html |
| 2 | `plugin-ai-chat.png` | Le panneau IA à droite de l'éditeur : une conversation avec ses outils, la liste des tâches et le champ de saisie. | 16/10 | plugin-ai.html |
| 2 | `plugin-ai-permission.png` | Une demande de permission dans la conversation : la commande entière, Autoriser et Refuser. | 16/10 | plugin-ai.html |
| 3 | `update.png` | La fenêtre « Mise à jour » (« Vous êtes à jour ! » ou « La version X est disponible »). | 16/10 | install.html |
| 3 | `guide-window-tour.png` | La fenêtre entière avec un projet ouvert, où l'on distingue les menus, la barre latérale, les onglets, la marge, la minimap et la barre d'état. | 16/10 | guide-start.html |
| 3 | `guide-palette.png` | La recherche d'actions ouverte avec « trier » tapé : les actions de tri de lignes et leurs raccourcis. | 16/10 | guide-start.html |
| 3 | `guide-completion.png` | La liste de complétion ouverte dans un fichier de code, avec un élément sélectionné et le résumé de ses paramètres. | 16/10 | guide-editing.html |
| 3 | `guide-preview.png` | Un README.md en mode Divisé (texte à gauche, rendu à droite) avec les boutons de mode visibles. | 16/10 | guide-editing.html |
| 3 | `guide-bookmarks.png` | Le panneau des marque-pages avec deux fichiers et leurs lignes, et le ruban jaune visible dans la marge de l'éditeur à côté. | 16/10 | guide-navigation.html |
| 3 | `guide-find.png` | La barre de recherche/remplacement ouverte avec une expression régulière, les occurrences surlignées dans le fichier. | 16/10 | guide-search.html |
| 3 | `guide-projects.png` | La barre latérale avec le panneau Projets déplié sur deux projets, un fichier ouvert, et le menu clic droit de la zone vide. | 16/10 | guide-workspace.html |
| 3 | `guide-scratch.png` | Le panneau Scratch avec trois notes (par ex. notes.md, essai.py, requete.sql) et l'une d'elles ouverte. | 16/10 | guide-workspace.html |
| 3 | `guide-split.png` | Deux fichiers côte à côte, le menu Affichage › Diviser ouvert. | 16/10 | guide-workspace.html |
| 3 | `guide-languages-grid.png` | Un montage de trois fenêtres côte à côte (Rust, Python, TypeScript) montrant la coloration. Facultatif : une seule capture convient. | 16/10 | guide-languages.html |
| 3 | `guide-lsp-install.png` | Préférences › Serveurs de langage avec quelques langages, l'un installé, l'autre proposant l'installation. | 16/10 | guide-languages.html |
| 3 | `guide-preferences.png` | La fenêtre des Préférences ouverte, le champ de recherche en haut et la page Éditeur affichée. | 16/10 | guide-preferences.html |
| 3 | `guide-shortcuts.png` | Préférences › Raccourcis avec un raccourci en cours de réassignation (« Appuyez sur une touche… »). | 16/10 | guide-shortcuts.html |
