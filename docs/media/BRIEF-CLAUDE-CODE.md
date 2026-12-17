# Brief pour Claude Code — captures et vidéos du site Ardoise

## Objectif
Produire les captures d'écran (PNG) et courtes vidéos (MP4) listées plus bas, avec **exactement** les noms de fichier indiqués,
et les déposer dans `docs/media/` du dépôt `ardoise-editor/ardoise`. Le site les affiche automatiquement : rien d'autre à modifier.
Ne modifie ni les pages HTML ni `docs/plugins.html`.

## Méthode
1. **Environnement** : `echo $XDG_SESSION_TYPE`. Sous X11 : `xdotool` (clavier/souris), `ffmpeg -f x11grab` (vidéo), `import`/`scrot`/`gnome-screenshot -w` (capture).
   Sous Wayland : `gnome-screenshot`, `grim`/`wf-recorder` ou Kooha ; piloter la fenêtre à la main ou via `ydotool`. Installe ce qui manque (`sudo apt install ...`) en me le disant.
   Alternative propre : lancer une session X11 isolée (`Xvfb :99 -screen 0 1600x1000x24` + un gestionnaire de fenêtres léger) et y lancer `ardoise` : fenêtre de taille fixe, rien de personnel à l'écran.
2. **Application** : Ardoise est installé (`ardoise`). Fenêtre ≈ 1600×1000, thème **sombre**, langue **français** (puis une seconde série en **anglais**, fichiers `nom-en.ext`), police lisible. Capturer la **fenêtre seule**.
3. **Données de démo** : jamais de fichiers personnels. Utiliser un clone du dépôt `ardoise-editor/ardoise` (code Rust, README) comme projet ouvert ; créer un projet Git jetable dans `/tmp/demo` pour les démos Git.
   Pour la base de données (Docker disponible) : `docker run -d --name ardoise-pg -e POSTGRES_PASSWORD=demo -p 5432:5432 postgres:16`, charger un petit schéma d'exemple (clients, commandes, produits avec clés étrangères) ; idem MySQL si besoin. Supprimer les conteneurs à la fin.
   Pour l'API : un serveur local simple (ex. `python3 -m http.server`, ou `docker run -p 8080:80 kennethreitz/httpbin`).
4. **Captures** : PNG, ~1600 px de large, nom exact, ratio indiqué (le cadre du site recadre en haut à gauche). Sans menu ni notification système.
5. **Vidéos** : 6 à 15 s, 1280×800 environ, **sans son**, gestes lents et lisibles, début et fin propres (le fichier boucle).
   Conversion : `ffmpeg -i brut.mkv -an -vf scale=1280:-2 -c:v libx264 -crf 26 -pix_fmt yuv420p -movflags +faststart NOM.mp4` puis poster : `ffmpeg -i NOM.mp4 -frames:v 1 NOM.jpg`.
6. **Ordre** : tout ce qui est « Prio 1 » d'abord, puis Prio 2 (pages plugins), puis Prio 3 (guide). Après chaque lot, ouvrir le site en local
   (`cd docs && python3 -m http.server 8000`) et vérifier que le cadre « à venir » a bien été remplacé par le média.
7. Ne pas committer sans me demander. Dire à la fin ce qui n'a pas pu être fait.

## Liste des médias

| Prio | Fichier | Type | À montrer | Ratio | Page |
|---|---|---|---|---|---|
| 1 | `editing.png` | capture | Fenêtre avec un fichier Markdown en mode « Divisé » (texte et aperçu côte à côte), pliage visible dans la marge, minimap à droite. | 16/10 | index.html |
| 1 | `goto-definition.mp4` | vidéo | Ctrl+clic sur un appel de fonction : le fichier de la définition s'ouvre à la bonne ligne ; puis Alt+← pour revenir. Sur un projet réel (le code d'Ardoise convient). | 16/10 | index.html |
| 1 | `hero.png` | capture | La fenêtre d'Ardoise entière : barre latérale avec un projet, 3 onglets ouverts, un fichier Rust coloré, barre d'état. C'est la vitrine : soignez-la. | 16/10 | index.html |
| 1 | `plugin-api-request.png` | capture | Une requête POST JSON avec en-têtes, et la réponse (statut, temps, corps coloré) dessous. | 16/10 | plugin-api.html |
| 1 | `plugin-database-console.png` | capture | Console SQL sous l'éditeur : une requête, son résultat, la liste de complétion ouverte. | 16/10 | plugin-database.html |
| 1 | `plugin-database-demo.mp4` | vidéo | Se connecter à une base (le Docker de test fait très bien l'affaire), ouvrir une table, modifier une cellule, voir le SQL puis Commit. | 16/10 | plugin-database.html |
| 1 | `plugin-database-tree.png` | capture | Barre latérale avec une source PostgreSQL dépliée (schémas, tables) et une table ouverte dans un onglet. | 16/10 | plugin-database.html |
| 1 | `plugin-git-commit.png` | capture | Panneau Git, onglet Commit : fichiers modifiés, message en cours de saisie, diff d'un fichier ouvert à côté. | 16/10 | plugin-git.html |
| 1 | `plugin-git-demo.mp4` | vidéo | Parcours complet : modifier un fichier, voir les lignes marquées, indexer, commit et push depuis le panneau. | 16/10 | plugin-git.html |
| 1 | `plugin-git-log.png` | capture | Onglet Log : le graphe d'historique avec plusieurs branches, un commit sélectionné et ses fichiers. | 16/10 | plugin-git.html |
| 1 | `plugin-terminal-panel.png` | capture | Panneau terminal sous l'éditeur avec deux onglets de shell et une sortie colorée. | 16/10 | plugin-terminal.html |
| 1 | `plugins-install.mp4` | vidéo | Préférences › Plugins : chercher « Git », installer, le panneau apparaît dans l'éditeur. | 16/10 | index.html |
| 1 | `plugins-preferences.png` | capture | Préférences › Plugins : la liste des plugins officiels avec le champ de recherche, certains installés, d'autres non. | 16/10 | extensions.html |
| 1 | `search-everywhere.png` | capture | La fenêtre « Rechercher partout » ouverte sur l'onglet Tout, avec une saisie et des résultats de plusieurs types. | 16/10 | index.html |
| 1 | `theme-dark.png` | capture | La même fenêtre en thème sombre (le même fichier ouvert que dans le thème clair, pour les comparer). | 16/10 | index.html |
| 1 | `theme-light.png` | capture | La même fenêtre en thème clair, même fichier, même position. | 16/10 | index.html |
| 1 | `tour.mp4` | vidéo | Ouvrir un projet, deux onglets, recherche partout, changer de thème, ouvrir les Préférences. Court et rythmé. | 16/10 | index.html |
| 1 | `welcome-first-launch.mp4` | vidéo | La fenêtre d'accueil : langue, thème, taille du texte, puis installation de plugins en un clic. | 16/10 | index.html |
| 1 | `welcome.png` | capture | La fenêtre d'accueil du premier lancement (« Bienvenue dans Ardoise ») avec la liste des plugins à installer. Pour la revoir : désinstaller avec le script, ou lancer avec un dossier de données vide. | 16/10 | install.html |
| 1 | `workspace.png` | capture | Barre latérale avec le panneau Projets déplié et le panneau Scratch ouvert, deux fichiers côte à côte en éditeur divisé. | 16/10 | index.html |
| 2 | `plugin-ai-chat.png` | capture | Le panneau IA à droite de l'éditeur : une conversation avec ses outils, la liste des tâches et le champ de saisie. | 16/10 | plugin-ai.html |
| 2 | `plugin-ai-permission.png` | capture | Une demande de permission dans la conversation : la commande entière, Autoriser et Refuser. | 16/10 | plugin-ai.html |
| 2 | `plugin-api-collections.png` | capture | Panneau des collections et environnements, avec une variable {{base_url}}. | 16/10 | plugin-api.html |
| 2 | `plugin-api-tests.png` | capture | Résultat des tests d'une collection exécutée. | 16/10 | plugin-api.html |
| 2 | `plugin-database-designer.png` | capture | Concepteur de table ouvert (colonnes, index) avec le SQL généré. | 16/10 | plugin-database.html |
| 2 | `plugin-database-diagram.png` | capture | Diagramme ER d'un schéma d'exemple. | 16/10 | plugin-database.html |
| 2 | `plugin-docker-compose.png` | capture | Un fichier compose.yml avec le ▶ dans la marge sur chaque service et ses problèmes signalés. | 16/10 | plugin-docker.html |
| 2 | `plugin-docker-container.png` | capture | Onglet d'un conteneur : informations, statistiques en direct (courbes de CPU et de mémoire) et fichiers. | 16/10 | plugin-docker.html |
| 2 | `plugin-docker-panel.png` | capture | Panneau Docker : l'arbre des projets Compose, conteneurs, images, volumes et réseaux, avec l'état de chaque conteneur. | 16/10 | plugin-docker.html |
| 2 | `plugin-git-merge.png` | capture | Résolution d'un conflit dans la vue à trois colonnes. | 16/10 | plugin-git.html |
| 2 | `plugin-git-tabs.png` | capture | Le panneau Git avec les onglets Git, GitHub et GitLab, et un seul bouton Git dans la barre d'activité. | 16/10 | plugin-git.html |
| 2 | `plugin-github-connect.png` | capture | L'onglet GitHub du panneau Git avant la connexion : le jeton demandé pour github.com. | 16/10 | plugin-github.html |
| 2 | `plugin-gitlab-connect.png` | capture | L'onglet GitLab du panneau Git avant la connexion : le jeton demandé pour gitlab.com. | 16/10 | plugin-gitlab.html |
| 2 | `plugin-history-panel.png` | capture | Panneau d'historique d'un fichier : liste des révisions avec labels, diff avec l'état actuel. | 16/10 | plugin-history.html |
| 2 | `plugin-lint-fix.png` | capture | La correction proposée dans la bulle d'un problème. | 16/10 | plugin-lint.html |
| 2 | `plugin-lint-problems.png` | capture | Un fichier avec des soulignements d'erreurs/avertissements et le menu des problèmes. | 16/10 | plugin-lint.html |
| 2 | `plugin-remote-panel.png` | capture | Panneau Fichiers distants : un dossier d'une machine, un fichier ouvert dans un onglet, un terminal sur la machine. | 16/10 | plugin-remote.html |
| 2 | `plugin-spell-underline.png` | capture | Un fichier Markdown avec quelques fautes soulignées et le menu de suggestions ouvert. | 16/10 | plugin-spell.html |
| 2 | `plugin-tasks-demo.mp4` | vidéo | Lancer « test » puis cliquer sur une erreur : le fichier s'ouvre à la bonne ligne. | 16/10 | plugin-tasks.html |
| 2 | `plugin-tasks-panel.png` | capture | Panneau Tâches d'un projet Rust (build, test, run) avec une erreur de compilation cliquable. | 16/10 | plugin-tasks.html |
| 2 | `plugin-terminal-demo.mp4` | vidéo | Lancer une commande qui échoue, Ctrl+clic sur fichier:ligne : l'éditeur ouvre le fichier à la ligne. | 16/10 | plugin-terminal.html |
| 3 | `guide-bookmarks.png` | capture | Le panneau des marque-pages avec deux fichiers et leurs lignes, et le ruban jaune visible dans la marge de l'éditeur à côté. | 16/10 | guide-navigation.html |
| 3 | `guide-completion.png` | capture | La liste de complétion ouverte dans un fichier de code, avec un élément sélectionné et le résumé de ses paramètres. | 16/10 | guide-editing.html |
| 3 | `guide-everywhere-tabs.mp4` | vidéo | Ouvrir Rechercher partout, taper un nom, parcourir les onglets Fichiers / Symboles / Actions, ouvrir un résultat. | 16/10 | guide-search.html |
| 3 | `guide-find.png` | capture | La barre de recherche/remplacement ouverte avec une expression régulière, les occurrences surlignées dans le fichier. | 16/10 | guide-search.html |
| 3 | `guide-languages-grid.png` | capture | Un montage de trois fenêtres côte à côte (Rust, Python, TypeScript) montrant la coloration. Facultatif : une seule capture convient. | 16/10 | guide-languages.html |
| 3 | `guide-lines.mp4` | vidéo | Dupliquer une ligne, la déplacer avec Alt+Maj+↑, commenter un bloc, puis trier des lignes depuis la palette. | 16/10 | guide-editing.html |
| 3 | `guide-lsp-install.png` | capture | Préférences › Serveurs de langage avec quelques langages, l'un installé, l'autre proposant l'installation. | 16/10 | guide-languages.html |
| 3 | `guide-multicursor.mp4` | vidéo | Un nom de variable : Alt+J trois fois, puis le renommer partout d'un coup. | 16/10 | guide-editing.html |
| 3 | `guide-palette.png` | capture | La recherche d'actions ouverte avec « trier » tapé : les actions de tri de lignes et leurs raccourcis. | 16/10 | guide-start.html |
| 3 | `guide-preferences.png` | capture | La fenêtre des Préférences ouverte, le champ de recherche en haut et la page Éditeur affichée. | 16/10 | guide-preferences.html |
| 3 | `guide-preview.png` | capture | Un README.md en mode Divisé (texte à gauche, rendu à droite) avec les boutons de mode visibles. | 16/10 | guide-editing.html |
| 3 | `guide-projects.png` | capture | La barre latérale avec le panneau Projets déplié sur deux projets, un fichier ouvert, et le menu clic droit de la zone vide. | 16/10 | guide-workspace.html |
| 3 | `guide-scratch.png` | capture | Le panneau Scratch avec trois notes (par ex. notes.md, essai.py, requete.sql) et l'une d'elles ouverte. | 16/10 | guide-workspace.html |
| 3 | `guide-shortcuts.png` | capture | Préférences › Raccourcis avec un raccourci en cours de réassignation (« Appuyez sur une touche… »). | 16/10 | guide-shortcuts.html |
| 3 | `guide-split.png` | capture | Deux fichiers côte à côte, le menu Affichage › Diviser ouvert. | 16/10 | guide-workspace.html |
| 3 | `guide-theme-switch.mp4` | vidéo | Basculer du thème sombre au thème clair dans Préférences › Apparence, puis activer le contraste élevé. | 16/10 | guide-preferences.html |
| 3 | `guide-window-tour.png` | capture | La fenêtre entière avec un projet ouvert, où l'on distingue les menus, la barre latérale, les onglets, la marge, la minimap et la barre d'état. | 16/10 | guide-start.html |
| 3 | `update.png` | capture | La fenêtre « Mise à jour » (« Vous êtes à jour ! » ou « La version X est disponible »). | 16/10 | install.html |
