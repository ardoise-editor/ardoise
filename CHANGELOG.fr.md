# Journal des modifications

## [2.27.1] - 2026-12-16

### Corrigé
- Le bouton d’un plugin avec un menu (Up, Down…) ne fait plus qu’un bloc : sa flèche est dans le même pavé, à la hauteur du bouton et centrée, et non plus un petit bouton séparé.
- Les marques d’état des listes des plugins sont en couleur : `●` vert, `‖` ambre, `⬤` rouge.


## [2.27.0] - 2026-12-15

### Ajouté
- Un plugin est prévenu quand l’un de ses onglets passe au premier plan : le plugin API surligne, dans sa liste, la requête de l’onglet affiché.

## [2.26.0] - 2026-12-15

### Ajouté
- Les plugins peuvent dessiner des pastilles et des notes rouges et violettes, écrire en couleur l’option choisie d’une liste, mettre une pastille à droite d’une ligne d’arbre, afficher une colonne de tableau en police à chasse fixe et cacher la marge de numéros d’un tableau.
- Le plugin API (1.6.0) s’en sert : la méthode de chaque requête en couleur (DELETE en rouge, PATCH en violet), des tableaux pour les en-têtes et les cookies d’une réponse, les `{{variables}}` proposées dans l’adresse et le corps.

### Corrigé
- Les champs de texte des plugins affichaient une barre de défilement même vides ou à moitié remplis : elle n’apparaît plus que si le texte dépasse.
- Les clés d’un objet JSON (ou YAML) sont colorées à part de leurs valeurs.

## [2.25.1] - 2026-12-14

### Modifié

- Mise à jour des bibliothèques avec lesquelles Ardoise est construite.

## [2.25.0] - 2026-12-11

### Ajouté
- La mise à jour depuis l’app fonctionne maintenant pour l’app macOS installée avec Homebrew (ou depuis le .zip) : elle remplace `Ardoise.app` et met à jour les plugins avec elle, sans passer par `brew upgrade`.

## [2.24.1] - 2026-12-11

### Corrigé
- La mise à jour d’Ardoise attend la fin de celle des plugins avant de redémarrer : le redémarrage coupait leur téléchargement et ils restaient à l’ancienne version.

## [2.24.0] - 2026-12-11

### Ajouté
- Plugins : un éditeur de panneau peut être un champ d’une ligne (SDK des plugins 0.25) : Entrée l’envoie, une indication s’affiche tant qu’il est vide, et ses complétions s’ouvrent dessous, par-dessus ce qui suit (le WHERE d’une table du plugin Base de données, qui complète ses colonnes).
- Plugins : une ligne d’arbre, un onglet et un éditeur d’un plugin peuvent être dessinés sur une couleur, légère, et les lignes sous cette ligne avec elle (SDK des plugins 0.25) : tout ce qui appartient à une source de données colorée du plugin Base de données prend sa couleur, comme dans JetBrains.

### Corrigé
- Plugins : les titres des colonnes d’une grille sont centrés en hauteur, et non plus collés en haut.
- Plugins : un clic droit dans les cellules sélectionnées d’une grille les garde sélectionnées, pour son menu : il ne sélectionnait plus que la cellule cliquée.
- Plugins : Ctrl+Entrée dans l’éditeur d’un panneau (la console SQL) exécute, sans plus ajouter aussi un saut de ligne.
- Plugins : ce qui est dessiné par ligne sur l’éditeur d’un panneau (la requête encadrée de la console SQL, le mot d’une erreur, les complétions) suit son texte quand il défile : après Formater, le cadre restait sur d’autres lignes.
- Un menu du clic droit garde la flèche du pointeur à son ouverture : le pointeur prenait la forme d’un curseur de texte jusqu’à ce qu’on bouge.

## [2.23.0] - 2026-12-10

### Ajouté
- Plugins : Cmd/Ctrl+Entrée dans l’éditeur d’un panneau appuie sur le bouton de ce panneau qui porte ce raccourci (Exécuter, dans la console SQL du plugin Base de données). Les autres touches restent à l’éditeur.
- Plugins : dans une fenêtre, une note placée juste avant le pied reste au-dessus de lui, visible même quand le formulaire défile (le résultat d’un test de connexion). Une note qui annonce une réussite est verte, avec une coche.
- Plugins : les éditeurs d’un panneau ont un menu au clic droit (couper, copier, coller, sélectionner tout ; copier et sélectionner tout dans un éditeur en lecture seule).
- Plugins : un éditeur de panneau qui complète propose la suite dès qu’on tape un nom (`SEL`, le début d’une table), comme l’éditeur de fichiers, sauf si la complétion à la frappe est désactivée ; la liste s’affiche par-dessus le texte, sous la ligne du curseur, et ne prend plus la hauteur de l’éditeur.
- Plugins : dans une grille, Tab dans une cellule en cours d’édition garde ce qui a été tapé et ouvre la cellule suivante (Maj+Tab la précédente), de la dernière colonne à la ligne suivante. Une ligne ajoutée par un bouton du panneau est amenée en vue, sa première cellule ouverte, et le clavier va à la grille.

### Corrigé
- Plugins : une fenêtre de choix de fichier d’un plugin qui propose des types de fichiers s’ouvre : le portail du bureau refusait son filtre, qui n’avait pas de nom (Importer et Restaurer du plugin Base de données).
- Plugins : la barre de défilement d’une liste de panneau se place à côté de ses lignes, et non plus par-dessus : les boutons en bout de ligne restent entiers.
- Plugins : un onglet de fenêtre a la largeur de son libellé, qui n’est plus coupé sur deux lignes.
- Plugins : le menu d’un bouton s’ouvre sous lui, y compris dans une fenêtre de plugin, où il s’ouvrait au-dessus et à gauche, par-dessus le bouton ; deux boutons de même nom, un par ligne (les types usuels du concepteur de tables), ouvrent chacun leur menu, et plus les deux à la fois.
- Plugins : un bouton de panneau dont l’étiquette est un texte affiche son infobulle (le raccourci d’Exécuter dans la console SQL, ce que fait `Σ`) : seul un picto en avait une.
- Plugins : une colonne de grille peut retirer du menu de ses cellules ce qui ne la concerne pas (SDK des plugins 0.24) : le sélecteur de date du plugin Base de données n’est plus proposé sur une colonne de textes.
- Plugins : Ctrl+A (et les autres touches qu’un champ de texte prend) dans un champ d’un panneau ne sélectionne plus aussi la grille du panneau, une fois qu’on y a cliqué.
- Plugins : la barre de défilement des lignes d’une grille se trouve à son bord droit, et non après sa dernière colonne ; les lignes sont rayées jusqu’à elle. Ctrl+A dans une grille la sélectionne entière sans aller à sa dernière ligne.
- Plugins : une majuscule accentuée en première ligne d’une liste qui défile (le É de « État ») garde son accent : le bord de la liste le coupait.
- Plugins : les numéros des lignes d’une grille se suivent d’une page à l’autre (501, 502… en deuxième page de 500) quand le plugin dit combien la précèdent ; ils repartaient de 1 (SDK des plugins 0.24).
- Plugins : une fenêtre avec un choix, une case ou un bouton dans son corps a la largeur d’un formulaire, comme celle à champs : les fenêtres d’un plugin ne changent plus de largeur de l’une à l’autre.
- Plugins : un onglet de plugin au premier plan à la fermeture revient au premier plan, affiché : un éditeur vide tenait sa place jusqu’à un clic sur un onglet.
- Plugins : une fenêtre à onglets garde sa taille d’un onglet à l’autre (le concepteur de table, la santé du plugin Base de données) : elle se déplaçait, et ses onglets avec, sous la souris.
- Plugins : le menu clic droit d’une cellule de grille dessine les traits entre les groupes, les pictos et ce qui supprime en rouge, comme les menus des arbres : un trait y était une entrée vide.

## [2.22.0] - 2026-12-08

### Ajouté
- Plugins (SDK 0.23) : un champ de texte d’un panneau peut recevoir des fichiers. Déposez-les dessus, depuis un gestionnaire de fichiers ou depuis les projets, ou collez-les, y compris une capture d’écran (plugin IA).
- Plugins : un tel champ s’agrandit par son bord supérieur, et complète après un caractère (`/`, `@`). Les panneaux peuvent afficher des images.

### Corrigé
- Complétions dans les champs des plugins : les flèches, Entrée, Tab et Échap vont à la liste tant qu’elle est ouverte, et une lettre accentuée avant le curseur ne décale plus ce qui est inséré.

## [2.21.1] - 2026-12-08

### Ajouté
- Champs des panneaux des plugins : un menu au clic droit, avec couper, copier, coller et sélectionner tout.

## [2.21.0] - 2026-12-07

### Ajouté
- Diffs dans le panneau d’un plugin : le « + » d’une ligne survolée, un clic sur son numéro ou « Commenter cette ligne » au clic droit la commentent, et ce qui est dit d’une ligne apparaît comme un repère sur son numéro, à lire au survol (plugins GitHub et GitLab).
- Les plugins (SDK 0.22) peuvent ouvrir une page web dans le navigateur, et recevoir des commentaires sur les lignes d’un diff.

### Corrigé
- « Réglages du plugin », dans le menu du panneau d’un plugin (Git, GitHub, GitLab), ouvre les Préférences sur la page du plugin : rien ne se passait.
- Diffs : dans un panneau étroit, les boutons de la barre (côte à côte, une colonne, espaces, contexte, ouvrir) restent cliquables ; c’est le chemin du fichier qui laisse la place.
- Diffs dans les panneaux des plugins : celui d’un panneau ne disparaît plus quand un autre plugin affiche le sien, et le choix côte à côte ou une colonne est gardé d’un diff à l’autre.
- Sécurité : `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

## [2.20.0] - 2026-12-03

### Ajouté
- Les diffs (Git, en onglet ou dans un panneau, et Historique local) affichent les problèmes que les linters trouvent dans le fichier tel qu’il est maintenant, de son côté : le texte souligné dans la couleur du problème, le numéro de la ligne dans cette couleur, le message au survol du numéro. Ils suivent les réglages de Lint (désactivé, niveaux affichés).
- Menus du clic droit : les commandes d’un plugin qui en apporte plusieurs vont dans son propre sous-menu (Git › Comparer avec une branche…, Historique…, Annoter…).
- Les plugins (SDK 0.21) peuvent mettre des pastilles, un état actif et des menus sur les boutons, des cases et des lettres d’état dans les arbres, des menus sur les lignes d’une liste, une largeur sur une liste de choix, des séparations qu’on déplace, et des diffs de l’index avec des flèches pour indexer un bloc. Le plugin Git 1.6 s’en sert pour son nouveau panneau : barre d’outils, Modifications, Log avec ses couloirs colorés, Branches, Remisages, le diff dans le panneau, les outils dans une fenêtre, le rebase interactif dessiné, et Git sur les dossiers et sur tout le projet (comparer avec une branche, les modifications, l’historique).

### Corrigé
- Diffs : les lignes qui n’ont pas changé gardent les couleurs du langage (seules les lignes avec un mot modifié les avaient).
- Fenêtres des plugins : le cadre d’un bouton se voit sur leur carte surélevée.

## [2.19.0] - 2026-12-03

### Ajouté
- Les plugins peuvent afficher un diff dans un panneau, dessiné comme ceux de l’éditeur, avec une flèche pour rétablir chaque bloc (SDK des plugins 0.20). L’Historique local s’en sert : le diff depuis la révision choisie s’affiche à côté de la liste, et « Comparer avec maintenant » disparaît.
- Orthographe : un clic droit sur un mot mal orthographié propose « Orthographe : suggestions… » (le raccourci marche toujours).

### Modifié
- Préférences : ce que l’éditeur dit pendant que la fenêtre est ouverte (une installation faite, une erreur) s’affiche dans son pied, et non derrière elle.

## [2.18.1] - 2026-12-02

### Corrigé
- Préférences › Formatage : la carte du fichier ouvert se replie sur deux lignes dans une fenêtre étroite au lieu d’écraser son texte.
- Préférences : la liste des pages défile quand la fenêtre est trop basse pour toutes les montrer.

## [2.18.0] - 2026-12-02

### Ajouté
- Préférences : rien ne change avant Appliquer. Un point corail marque les réglages modifiés et les onglets qui en ont ; le pied compte les modifications et propose Annuler, Appliquer et Fermer (la croix et Échap ferment comme Fermer). Réinitialiser, en haut de chaque onglet, met les valeurs par défaut de l’onglet dans le brouillon.
- Un petit « ? » à côté de chaque onglet, bloc et réglage, qui dit ce qu’il fait et sa valeur par défaut, en français et en anglais.
- Réglages du formatage : la liste des formateurs installés et, pour celui choisi, ses réglages (115 en tout : Prettier, Biome, Black, Ruff, rustfmt, shfmt, clang-format, StyLua, Taplo, xmllint, gofmt), utilisés là où un projet n’a pas de configuration à lui.
- Le formatage est un tableau : langage, formateur, état (installé, non installé, manuel…) et l’action qui convient (Installer, Désinstaller, Comment l’installer).
- Lint a trois parties : Général, Couleurs et Linters. Linters est une liste de langages avec, pour celui choisi, Automatique ou Manuel et ses outils (plugin Lint 1.1).
- Les panneaux de réglages des plugins peuvent aussi attendre Appliquer (SDK 0.19) ; les plugins Terminal et Lint le font.
- Réglages de l’éditeur : zoom de l’interface, interligne, ligatures, forme et clignotement du curseur, délai de l’enregistrement automatique, conduite quand un fichier change sur le disque, confirmation à la fermeture, nombre de fichiers récents, taille limite des gros fichiers, formatage à l’enregistrement par langage et « ne formater que la sélection ».
- Serveurs de langage : un onglet Réglages liste les serveurs installés ; pour chacun, s’il est utilisé, son programme, ses arguments et ses réglages propres (rust-analyzer, TypeScript, Pyright, gopls, clangd).
- Préférences › Exporter… et Importer… : les préférences vont dans un fichier et reviennent dans le brouillon, à appliquer.
- Un projet peut porter ses réglages dans `.ardoise/project.json` : indentation (`indent_style`, `indent_size`), formateur de chaque langage (`formatters`) et, pour le plugin Lint, `lint` (langages actifs ou non et leurs outils). Votre choix pour le projet, puis `.editorconfig`, passent avant.
- Plugins : Git (signer les commits, nettoyage au fetch, mise de côté au pull), GitHub et GitLab (autorité de certification et proxy pour un serveur d’entreprise), API (délai, redirections, vérification TLS, en-têtes par défaut), Historique local (taille maximale, dossiers exclus), Lint (arguments et fichier de configuration par outil), IA (modèle et arguments), Tâches, Fichiers distants, Docker et Base de données (délais et limites).

### Modifié
- La fenêtre des Préférences s’ouvre plus grande, la fenêtre moins 12 px autour.
- Les boutons Réinitialiser de chaque bloc et celui du Terminal disparaissent : un seul Réinitialiser par onglet.

## [2.17.1] - 2026-12-02

### Ajouté
- `ardoise <dossier>` ouvre le dossier comme projet, au lieu d’échouer avec « ce n’est pas un fichier ordinaire ».

## [2.17.0] - 2026-12-01

### Ajouté
- Des panneaux sur les quatre côtés : à gauche, à droite, en haut et en bas. Chacun a un menu pour le déplacer (son bouton le suit) ou ne plus l’afficher, et un « − » pour le réduire. Affichage › Panneau les liste tous, cochés quand ils sont affichés.
- Préférences › Formatage : le formateur de chaque langage, parmi tous ceux qu’Ardoise sait utiliser (Prettier, Biome, dprint, Black, Ruff, rustfmt, gofmt, shfmt, clang-format, StyLua, Taplo, ktlint, xmllint, serveur de langage ou aucun), avec leur installation quand elle est possible.
- Le formateur est celui choisi pour le projet, sinon celui que le projet configure, sinon votre choix ; la page dit lequel et pourquoi. Le programme du projet passe avant celui de la machine et celui installé par Ardoise.
- Un formateur absent n’est jamais remplacé en silence : le message propose de l’installer ou d’en choisir un autre.
- Réglages de Prettier pour les projets sans configuration : guillemets, points-virgules, virgules finales, largeur de ligne.

### Modifié
- Sous les onglets, seul le chemin du dossier reste : en entier, plus petit, en italique, dans une barre moins haute.
- Les boutons « Sombre » et « Clair » quittent la barre de menus ; le thème se règle dans les préférences ou la palette.
- Les croix et les tirets des panneaux sont devenus un même « − ». Dans Projets, « Tout replier » a sa propre icône : l’ancien « − » ne réduisait pas le panneau.
- Les résultats de recherche et les problèmes occupent leur emplacement comme les autres panneaux : un seul à la fois.
- La version pour macOS est de nouveau publiée (la 2.16.0 n’en avait pas).

### Corrigé
- « Le serveur de langage s’est arrêté » : après l’approbation d’un dossier, le contrôle du code attend le redémarrage des serveurs ; un serveur qui s’arrête pendant qu’on l’interroge est relancé une fois, et le message dit désormais pourquoi il s’arrête.
- Le `PATH` gardé d’un démarrage à l’autre ne répète plus ses dossiers à chaque lancement.

## [2.16.0] - 2026-12-01

### Ajouté
- Pour le plugin Terminal (version 1.2.0) : un champ de recherche qui prend le clavier, avec Maj+Entrée et Échap ; double et triple clic ; un menu au clic droit et des raccourcis ; des sélections plus longues que l’écran ; des liens web et vers des fichiers au survol ; le clic molette sous Linux ; sa propre police, choisie dans une liste des polices à chasse fixe, et sa taille de texte.
- « Envoyer au terminal » place le texte sélectionné dans l’éditeur sur la ligne de commande du terminal.

### Corrigé
- Un terminal ouvert ou choisi prend le clavier, et ce qu’on y tape n’arrive plus dans le fichier ; Échap, le double Maj et Alt restent pour lui.
- Chaque terminal prend la taille du panneau, le pavé tactile le fait défiler, une sélection reste sur son texte et Ctrl+Retour arrière efface un mot.

## [2.15.1] - 2026-12-01

### Corrigé
- Sous Wayland, on peut de nouveau coller du texte : depuis la 2.15.0, plus aucun texte ne se collait dans l’éditeur sous GNOME.
- Le `.deb` demande `ca-certificates`, dont les mises à jour et les téléchargements de plugins ont besoin.

## [2.15.0] - 2026-12-01

### Ajouté
- Couper, copier et coller des fichiers et des dossiers dans l’arborescence (menu, ou Ctrl+X, Ctrl+C et Ctrl+V après un clic dans l’arborescence) ; les fichiers copiés dans un gestionnaire de fichiers peuvent aussi être collés.
- Les fichiers et dossiers peuvent être glissés du gestionnaire de fichiers sur la fenêtre. Sous Wayland, déposés sur l’arborescence ils sont copiés dans le dossier sous la souris après confirmation, ailleurs ils sont ouverts ; sur macOS et X11 ils vont dans le dossier sélectionné de l’arborescence.
- Sous Wayland, les fichiers copiés ou coupés dans l’arborescence peuvent être collés dans le gestionnaire de fichiers.
- Ctrl+Retour arrière et Ctrl+Suppr (Option sur macOS) effacent un mot.
- Dans l’arborescence, Suppr supprime la ligne sélectionnée, après confirmation, et F2 la renomme.
- Sans fichier ouvert, « Ajouter un fichier » propose les mêmes types que Fichier › Nouveau.
- Dans les menus des dossiers, Nouveau est un sous-menu : un fichier, un dossier, ou un fichier d’un type.
- « Ouvrir dans » : le gestionnaire de fichiers, l’application par défaut, et le terminal, GitHub ou GitLab quand leur plugin est installé.
- Un onglet fermé peut être rouvert depuis le menu des onglets.
- Les fichiers `.editorconfig` d’un projet sont suivis : indentation, espaces en fin de ligne, saut de ligne final et, pour les nouveaux fichiers, fins de ligne et encodage.
- La barre de menus s’ouvre au clavier (Alt seul, ou F10) et s’utilise avec les flèches, Entrée et Échap ; Tab passe d’un champ à l’autre dans les fenêtres au-dessus de l’éditeur et dans la carte de recherche (sur macOS, les menus restent dans la barre du système).
- Dans l’aperçu Markdown, les liens web s’ouvrent dans le navigateur, les liens vers des fichiers les ouvrent, et les images s’affichent (fichiers, et adresses `https`, alors téléchargées).
- Les Dockerfile sont reconnus : coloration et mise en commentaire.

### Modifié
- Fichier › Nouveau dans le projet est un sous-menu avec les mêmes choix que Nouveau : un fichier sans extension, ou d’un type.
- « Masquer ce que Git ignore » n’existe qu’avec le plugin Git (dans les menus et les préférences), et rien n’est masqué sans lui.
- Le menu de la zone vide sous les fichiers ouverts a le même sous-menu Nouveau que le menu Fichier.
- Les menus contextuels sont groupés, et les lignes entre les groupes sont désormais visibles, dans la barre de menus aussi.
- Dans l’arborescence, un double clic ouvre ou ferme un dossier (un clic simple sur sa flèche le fait toujours).
- Les erreurs, et la proposition d’installer un serveur de langage, s’affichent dans un bandeau en haut de l’éditeur, avec une croix pour le fermer.
- Aller à la ligne est une petite carte comme celle de la recherche.
- Le nom et le dossier affichés au-dessus de l’éditeur peuvent être sélectionnés et copiés.
- La touche Début va au premier caractère de la ligne qui n’est pas un blanc, puis au début de la ligne.
- En Python, la ligne qui suit `return`, `raise`, `pass`, `break` ou `continue` revient d’un niveau.
- Le texte secondaire et les numéros de ligne sont plus contrastés.
- Toutes les bibliothèques sont à jour ; compiler depuis les sources demande désormais Rust 1.92.

### Corrigé
- La carte de recherche a une croix pour la fermer.
- Le ruban d’un marque-page ne chevauche plus le numéro de ligne.
- Un fichier scratch s’ouvre dans son propre onglet, au lieu de s’afficher à la place du fichier ouvert ; fermer l’onglet conserve le fichier.
- Un serveur de langage non installé n’est plus considéré comme présent : renommer, aller à un type ou à une implémentation, organiser les imports, lister les noms d’un fichier et vérifier le code sont désactivés tant qu’il manque ; un serveur qui vient d’être installé compte aussitôt.
- Les erreurs des serveurs de langage sont traduites.
- Sans fichier ouvert, la recherche et Aller à la ligne ne s’ouvrent plus de façon invisible.
- Quand la corbeille ne peut pas prendre un fichier ou un dossier, la suppression définitive est redemandée au lieu d’être faite.
- Chercher partout ne liste les actions d’un plugin (exécuter du SQL, ouvrir un dossier distant, lancer une tâche, orthographe) qu’une fois celui-ci installé.
- Chercher dans les fichiers : le code de l’aperçu ne déborde plus sur la liste des résultats, et les lignes entre les parties se voient.
- Un gros fichier s’ouvre sans figer la fenêtre : seules les lignes visibles sont mises en forme.
- Dans une petite fenêtre, les panneaux latéraux rétrécissent pour laisser de la place à l’éditeur, la barre d’état tient sur une ligne et les libellés des préférences restent visibles.
- Les dossiers de l’arborescence sont relus en arrière-plan après un changement, et « Copier le chemin » et « Ouvrir dans » n’attendent plus Git.
- Dans un nouveau Makefile, Tab écrit une tabulation.
- Les tailles s’écrivent avec une virgule en français, un message resté en anglais est traduit et les textes français n’utilisent plus qu’une apostrophe.

### Sécurité
- La bibliothèque qui vérifie les signatures des mises à jour et des plugins n’a plus la faille RUSTSEC-2026-0620.

## [2.14.0] - 2026-11-30

### Ajouté
- Copier le chemin (arborescence et onglets) est un sous-menu de ce qui peut être copié, avec la valeur de chacun : le chemin absolu, le nom, le chemin depuis la racine du projet ou du dépôt, et l’adresse GitHub ou GitLab.
- Fichier › Nouveau dans le projet… : un fichier créé dans un projet ouvert, puis ouvert aussitôt. Avec plusieurs projets, la fenêtre les liste, celui du fichier actif présélectionné ; le nom peut commencer par des dossiers (`src/utils.py`).

## [2.13.0] - 2026-11-30

### Ajouté
- CamelHumps, comme dans les éditeurs JetBrains : le double clic, ainsi que le déplacement et la sélection par mot au clavier, peuvent s’arrêter aux changements de casse et aux `_`. Deux réglages dans Préférences › Éditeur, désactivés par défaut.

## [2.12.0] - 2026-11-30

### Ajouté
- Fichier › Nouveau est un sous-menu : un fichier sans extension (Ctrl+N), ou d’un type (texte, Markdown, JSON, Python, Rust…), avec sa coloration et son extension proposée à l’enregistrement.
- Sans fichier ouvert, un cadre propose d’ajouter un fichier, d’en ouvrir un ou d’ajouter un dossier au projet.

### Modifié
- Plus aucun fichier « Sans titre 1 » n’est créé, au démarrage ou à la fermeture du dernier onglet.
- Les réglages de complétion de TypeScript / JavaScript, Rust et Python ne s’affichent qu’une fois leur serveur de langage installé.

### Corrigé
- Un mot ou une ligne sélectionnés par un double ou un triple clic peuvent être coupés et copiés depuis les menus.

## [2.11.0] - 2026-11-26

### Ajouté
- Les plugins sont prévenus quand les projets changent, et peuvent demander un dossier.
- Un panneau de plugin peut se placer à droite de l’éditeur et se redimensionne par son bord gauche.
- Les plugins peuvent afficher du Markdown, faire envoyer un éditeur avec Entrée (Maj+Entrée : nouvelle ligne) et fixer la hauteur d’un écran (plugin-sdk 0.17.0) : le plugin IA (Claude Code) s’en sert.

## [2.10.0] - 2026-11-26

### Ajouté
- Les plugins peuvent placer des repères de lancement (▶) dans la marge d’un fichier et recevoir les clics (`editor/setRunMarks`, plugin-sdk 0.16.0) : le plugin Docker les utilise dans les Dockerfile et les fichiers compose.
- Les plugins peuvent compléter la saisie d’un fichier (`editor/setCompleter`) : le plugin Docker complète les Dockerfile.

## [2.9.1] - 2026-11-25

### Ajouté
- `ardoise --help` et `ardoise --version` affichent leur réponse et rendent la main, sans ouvrir de fenêtre.

### Corrigé
- Recherche d’actions : les actions qui modifient le texte (trier les lignes, changer la casse…) étaient grisées.
- Les panneaux de plugin du bas s’agrandissent en tirant leur bord supérieur.
- Alt+J répété sélectionne l’occurrence suivante au lieu d’écrire « j » (tout Alt+lettre, hors macOS).
- Panneaux de plugin : la saisie dans un éditeur (la console SQL), une cellule ou un filtre de colonne garde le clavier, le curseur et toutes les lettres. Une cellule prend le clavier dès le double-clic.
- L’orthographe ne remplit plus la minimap de marques.

## [2.9.0] - 2026-11-25

### Sécurité
- Nouvelle clé de signature pour les releases et les plugins officiels : seule sa signature (`SHA256SUMS.sig3`) est acceptée, par la mise à jour, l’installation des plugins et `install.sh`. Les releases gardent les anciennes signatures pour que les versions installées puissent se mettre à jour.

## [2.8.0] - 2026-11-25

### Ajouté
- Le panneau Git peut accueillir les panneaux d’autres plugins en onglets : avec le plugin GitHub ou GitLab, un seul bouton Git dans la barre d’activité et un onglet chacun, avec ou sans le plugin Git. Un plugin s’y joint avec `"group": "git"` sur un panneau du bas.

## [2.7.2] - 2026-11-24

### Ajouté
- Tab juste après le déclencheur exact d’un snippet l’insère (inutile d’ouvrir la liste avant).

### Corrigé
- La liste de complétion (et les snippets qu’elle contient) restait invisible quand le mot tapé commençait tout au début d’une ligne.

## [2.7.1] - 2026-11-24

### Ajouté
- Préférences › Snippets : une page dédiée qui explique leur fonctionnement et comment en créer ; chaque snippet peut être activé, désactivé ou supprimé ; deux exemples sont fournis à l’installation.
- Clic droit sur la zone vide du panneau Fichiers (Nouveau fichier, Ouvrir un fichier, Ajouter un projet, Tout enregistrer, Tout fermer) et du panneau Projets (Ajouter un projet, Tout replier, Actualiser, Masquer/Afficher ce que Git ignore).
- Préférences › Plugins : une recherche, et les plugins installés séparés de ceux qui sont disponibles.
- Des infobulles sur les boutons qui n’étaient qu’un signe (fermer, masquer le panneau, dossiers récents, parcourir…).

### Modifié
- La police du texte se choisit dans la liste des polices à chasse fixe installées (c’était un champ à saisir).
- Les dictionnaires du correcteur sont listés sur la page Orthographe dès son affichage, avec la façon d’en installer d’autres.
- Menu Affichage : « Langage du fichier… » est tout en bas, à part.
- L’infobulle du panneau Fichiers affiche « Fichiers ».

## [2.7.0] - 2026-11-24

### Ajouté
- Préférences › Éditeur : la police du texte, « Supprimer les espaces en fin de ligne à l’enregistrement », « Terminer les fichiers par un saut de ligne à l’enregistrement », et l’encodage et les fins de ligne des nouveaux fichiers.
- Préférences › Éditeur : les listes conservées jusqu’ici sans écran — les snippets (en écrire, en retirer), les dossiers de confiance (retirer la confiance), les abréviations données aux actions (en retirer), les panneaux latéraux (fichiers, projets) — et « Effacer » pour les fichiers récents, l’historique des recherches et des remplacements et les machines distantes récentes.
- Une barre de recherche en haut des Préférences (par libellé ou par bloc, sans tenir compte des accents ni des majuscules), et « Réinitialiser » sur chaque bloc de réglages qui a des valeurs par défaut (Affichage, Indentation, Saisie, Complétion, Fichiers, Recherche partout).

### Modifié
- « Masquer ce que Git ignore » est sur la page Git (dans Projets quand Git n’est pas installé) ; le contraste élevé est dans Apparence ; le bloc Complétion est sur la page Serveurs de langage ; la langue du dictionnaire est sur la page Orthographe ; les blocs Projets et Fichiers temporaires ont leur titre.

## [2.6.2] - 2026-11-24

### Modifié
- Les menus et les actions de Rechercher partout grisent leurs entrées tant qu'elles ne peuvent rien faire — Annuler et Rétablir, Précédent et Suivant, Compléter le code, Infos sur les paramètres, Rouvrir l'onglet fermé, Fermer les autres onglets, les Problèmes (rechercher, corriger, suivant, précédent) et le repli du bloc, de tout ou rien — et les réactivent dès qu'elles le peuvent. Les panneaux de tous les plugins installés sont listés dans Affichage › Panneau (et pas seulement Git et Terminal).
- Préférences › Éditeur est rangé par thème (Affichage, Indentation, Saisie, Complétion, Fichiers, Rechercher partout) ; les réglages qui dépendent d'un plugin sont sur sa page : l'onglet Plugins de Rechercher partout sur Git, la vérification orthographique sur Orthographe.
- Préférences › Raccourcis est rangé par thème (Fichiers, Édition, Multi-curseurs, Code, Recherche et navigation, Marque-pages, Affichage), les raccourcis de chaque plugin installé regroupés sous son nom, avec une recherche par libellé ou par touches (accents et majuscules sans effet).
- La page Langue des Préférences n'existe plus : la langue de l'interface est dans Éditeur. La page Mises à jour non plus : Aide › Rechercher les mises à jour fait la même chose.
- « Fermer cette division » est dans Affichage › Diviser (elle était dans Affichage › Panneau, où on la prenait pour la fermeture d'un panneau latéral), sous ce nouveau nom, et elle est grisée tant que l'éditeur n'est pas divisé.

## [2.6.1] - 2026-11-23

### Modifié
- La barre latérale est plus large par défaut (360 px), pour que les panneaux des plugins montrent leurs boutons et leurs champs en entier ; une barre encore à l'ancienne largeur prend la nouvelle.
- Rechercher partout : « Ouvrir dans Résultats » est un picto avec son infobulle, et les aides des touches passent à la ligne, celle du clic droit sur une ligne à part.

## [2.6.0] - 2026-11-23

### Modifié
- Toutes les popins ont le nouveau design : un en-tête avec un picto et une ligne sous le titre, des coins arrondis, un pied plus sombre, des contrôles aux coins doux et un texte secondaire plus lisible. Cela concerne À propos, Mise à jour, Nouveautés, Préférences, Rechercher partout, les confirmations, le renommage, Aller à la ligne, les choix de la barre d'état et les popins des plugins (SDK des plugins 0.14 : une popin peut dire son picto et son sous-titre).

## [2.5.0] - 2026-11-23

### Ajouté
- Une popin d'accueil au tout premier lancement : la langue, le thème, la taille du texte, l'enregistrement et le retour à la ligne, puis les plugins officiels à installer en un clic. Elle ne s'affiche qu'une fois ; tout reste dans les Préférences.

## [2.4.0] - 2026-11-23

### Modifié
- Toutes les popins (À propos, Nouveautés, Mise à jour, Préférences, confirmations, renommage, Aller à la ligne, les choix de la barre d'état, les questions des plugins…) partagent un même cadre : un en-tête avec son titre et une croix, le corps, et un pied avec Annuler et l'action principale (rouge quand quelque chose est perdu).
- Les plugins peuvent dessiner un bouton en picto (une icône [Lucide](https://lucide.dev/icons/)) avec son infobulle, et ouvrir leurs fenêtres en popins par-dessus l'éditeur, avec onglets, tuiles, pied, champs de largeur donnée et un œil sur les champs secrets (SDK des plugins 0.13 : voir la page pour les auteurs de plugins).

## [2.3.1] - 2026-11-20

### Modifié
- Édition : Rechercher / Remplacer, Aller à un fichier, Chercher dans les fichiers et Remplacer dans les fichiers sont dans un sous-menu Rechercher.

## [2.3.0] - 2026-11-20

### Modifié
- La fenêtre des Préférences se déplace par sa barre de titre et se redimensionne par ses bords et son coin.
- Menus : Affichage a les sous-menus Panneau et Diviser ; Édition a les sous-menus Ligne, Problèmes, Marque-pages et Replier / déplier, et les recherches par nom de fichier (Aller à un fichier, Chercher et Remplacer dans les fichiers) viennent de Fichier ; l'entrée Sombre / Clair d'Affichage n'existe plus (le bouton est dans la barre de titre). Les panneaux des plugins (Git, Terminal) sont dans Panneau. La barre de menus de macOS suit.
- Les raccourcis se règlent uniquement dans les Préférences : Aide n'a plus sa propre copie de la liste. L'action « Configurer les raccourcis… » de la palette de commandes ouvre la page des Préférences.

## [2.2.0] - 2026-11-20

### Modifié
- Les réglages d'un plugin sont une page des Préférences, à son nom, dès qu'il est installé (Git, API, Historique local…), comme Lint : le bouton « Réglages » de la liste des plugins n'existe plus.

## [2.1.0] - 2026-11-20

### Modifié
- SimpleEdit devient **Ardoise** (Ardoise Editor sur le site et sur GitHub) : la commande est `ardoise`, le paquet et le cask Homebrew (`brew install --cask ardoise-editor/tap/ardoise`) sont `ardoise`, l'application macOS est `Ardoise.app`, et le projet est sur github.com/ardoise-editor/ardoise.
- Ce que l'application a gardé passe dans ses nouveaux dossiers au premier lancement (`~/.config/ardoise`, `~/.local/share/ardoise`, `~/Library/Application Support/ardoise`) : réglages, session, serveurs de langage, et ce que les plugins ont gardé.
- Les noms techniques suivent : les plugins officiels sont `ardoise.<nom>` (les anciens sont retirés au premier lancement : réinstallez-les depuis Préférences › Plugins), les tâches d'un projet sont dans `.ardoise/tasks.json` (renommez `.simpleedit` dans vos projets), et la bibliothèque des plugins est `ardoise-plugin`.

## [2.0.3] - 2026-11-19

### Corrigé
- Git et le terminal n'apparaissent dans les raccourcis, le menu Affichage et Recherche partout qu'une fois leur plugin installé.
- Un programme installé par nvm, Volta ou Bun (npm, pour installer le serveur de langage de JavaScript et TypeScript) est trouvé quand SimpleEdit est lancé depuis le bureau sous Linux : le PATH du shell est lu, comme sur macOS, et gardé pour le lancement suivant (il ne le ralentit plus sur macOS).
- La question avant de désinstaller un plugin affiche son nom (elle affichait « {name} »).

## [2.0.2] - 2026-11-19

### Ajouté
- Désinstaller un plugin demande d'abord, avec une case pour supprimer aussi ses données (réglages, historique, connexions, et ses mots de passe dans le trousseau du système) ; décochée, les données sont gardées pour une réinstallation.
- Le script de désinstallation supprime tout ce que SimpleEdit a gardé : réglages, session, plugins et leurs données, serveurs de langage, et les mots de passe des plugins dans le trousseau du système (un dossier de notes que vous avez choisi reste). `--keep-data` les garde.

### Modifié
- « Rechercher des mises à jour » met aussi à jour les plugins.
- Préférences : la page Lint apparaît une fois le plugin Lint installé, et regroupe tous ses réglages, linters par langage compris ; la langue se règle seulement dans sa page.

### Corrigé
- Un panneau de plugin sans glyphe affiche la première lettre de son titre au lieu d'un carré vide dans la barre d'activité.

## [2.0.0] - 2026-11-19

### Ajouté
- Plugins : une nouvelle installation est un éditeur simple, et Préférences › Plugins installe et retire ce dont vous avez besoin. Les plugins officiels, chacun dans son dépôt de l'organisation `simple-edit-app`, sont signés : Git, Base de données (PostgreSQL, MySQL / MariaDB, SQLite), API, Lint, Orthographe, Historique local, Tâches, Fichiers distants (SSH) et Terminal. Chacun peut en écrire un, dans n'importe quel langage, et l'installer depuis un dépôt GitHub : voir « Créer un plugin » sur le site.
- Les outils que vous utilisiez s'installent d'eux-mêmes comme plugins au premier lancement, avec leurs réglages et leurs données.

### Modifié
- Git, les bases de données, le client d'API, les linters, l'orthographe, l'historique local, les tâches, les fichiers distants et le terminal sont désormais des plugins, lancés comme des programmes à part : l'éditeur ne porte que ce que vous utilisez.
- Les releases sont signées avec une nouvelle clé (`SHA256SUMS.sig2`) ; `SHA256SUMS.sig`, avec la clé précédente, reste pour les versions installées avant.

## [1.27.0] - 2026-11-13

### Corrigé
- Données : quitter demande d'abord confirmation quand une grille de table a des modifications en attente ou qu'un onglet de fusion est à moitié réglé ; « Récupérer depuis une révision » demande avant de remplacer un fichier, et garde le fichier tel qu'il était (Ctrl+Z dans un diff, historique local) ; les copies de fichiers distants (SSH) continuent d'être renvoyées après un redémarrage ; un fichier aux fins de ligne mélangées garde la fin des lignes qu'on n'a pas touchées (la barre d'état dit « Fins mixtes » tant qu'aucune n'est choisie) ; les résolutions de conflit, l'annulation d'un bloc, `.gitignore`, le dictionnaire personnel et un fichier rendu par l'historique local sont écrits en entier ou pas du tout ; renommer le fichier ouvert garde son historique d'annulation.
- Menus : un build qui écrit dans le projet, l'enregistrement automatique, un fichier réécrit par un autre programme et la sortie d'une tâche ne ferment plus un menu ouvert ; les couches des menus gardent leur place dans la fenêtre, donc l'éditeur garde le focus.
- Bases de données : l'alerte « UPDATE/DELETE sans WHERE » ne se laisse plus tromper par une sous-requête ou un `WITH` ; un CSV en Windows-1252 (Excel) ou en UTF-16 s'importe, avec un choix d'encodage dans la fenêtre.
- API : les jetons dans les en-têtes, les paramètres et les adresses n'entrent plus dans l'historique ; le trousseau n'est sollicité qu'à l'écriture des environnements, en arrière-plan, pas à chaque touche.
- Tâches : les compilateurs parlent anglais au panneau des problèmes ; fermer un terminal termine ce que son shell a lancé ; « Nouvelle fenêtre » ne laisse plus de processus zombie.
- Fichiers : l'UTF-16 sans marque d'ordre des octets s'ouvre comme du texte ; les parties d'un fichier de plus de 64 Mo sont lues dans leur encodage et un binaire est refusé ; « Comparer avec le disque » lit le fichier dans l'encodage de l'onglet ; les noms qui ne sont pas en UTF-8 sont listés par Ctrl+P ; déplacer vers un autre disque copie puis supprime ; un « Dupliquer » en échec retire sa copie partielle ; le panneau des signets montre le texte des onglets ; un dossier qu'on vient de créer est surveillé aussitôt ; l'onglet d'aperçu remplacé est fermé pour les serveurs de langage ; « Lancer la collection » pendant un lancement garde son statut ; l'enregistrement automatique d'un lot compte ses fichiers.

### Modifié
- Vitesse : dupliquer un dossier, « Tout remplacer », le renommage d'un symbole, un retour de l'historique local, le rechargement de l'arbre, le dictionnaire, l'aperçu d'une recherche, le changement d'encodage, « Rétablir » et le fichier choisi à importer se font hors du fil de l'interface ; Ctrl+P garde les candidats de la recherche qu'il prolonge ; l'arbre ne dessine que les lignes en vue ; les réglages et les signets sont écrits par la minuterie, pas à chaque cran ; plus d'interrogation toutes les 300 ms pour les fichiers envoyés par une autre fenêtre ; les images du terminal ne refont plus le reste de la fenêtre.

## [1.26.2] - 2026-11-12

### Corrigé
- La fenêtre ne se fige plus pendant des dizaines de secondes à l'ouverture d'un gros projet : sous Linux, l'observateur du disque parcourait tous les dossiers, `node_modules` et `.git/objects` compris, pendant que la fenêtre attendait. Seuls les dossiers utiles sont surveillés désormais, et les dossiers créés ensuite à leur tour.

## [1.26.1] - 2026-11-12

### Corrigé
- Les menus de la barre de menus ne se ferment plus seuls quand le pointeur descend dedans : la vérification des fichiers envoyés par une autre fenêtre, ou le pointeur qui atteignait l'éditeur entre deux entrées, les fermait, et « Vérifier les mises à jour » était hors d'atteinte dans le menu Aide.
- Git : l'aperçu de `git clean` liste les fichiers à supprimer quand Git parle une autre langue que l'anglais.

## [1.26.0] - 2026-11-11

### Ajouté
- Fichiers : l'arbre des projets, les marques Git et le fichier ouvert suivent le disque par un observateur de fichiers au lieu d'être interrogés ; les fichiers supprimés vont à la corbeille du système ; un onglet « Sans titre » fermé avec du texte peut être rouvert (Ctrl+Maj+T) ; un fichier supprimé derrière un onglet ouvert est signalé quand l'onglet s'affiche.
- Éditeur : Retour arrière emporte la paire fermée automatiquement, une parenthèse fermante tapée seule sur sa ligne recule d'un niveau d'indentation, les autres endroits du mot sous le curseur sont marqués, Ctrl+Espace liste les mots du fichier (et les snippets de l'utilisateur, écrits dans le fichier de config) sans serveur de langage, Alt+Suppr exclut une occurrence du « Tout remplacer » et chaque ligne a sa case, l'annulation ramène les autres curseurs.
- Serveurs de langage : noms du fichier (palette de commandes), aller au type et aux implémentations, organiser les imports, formatage d'une sélection, réponse valide à `workspace/applyEdit`.
- Terminal : la souris atteint les programmes qui la demandent, la position du curseur et les requêtes du terminal reçoivent une réponse, Cmd/Ctrl+clic ouvre `fichier:ligne`, recherche dans l'historique.
- Git : boîte de dialogue de connexion pour les push et les pull, clone, le reflog dans le journal, `git clean` avec aperçu, sous-modules et worktrees, stash « seulement l'indexé », vérification de la signature d'un commit.
- Bases de données : designer, import, sauvegarde et restauration, vidage et suppression de tables pour MySQL et SQLite ; paramètres de requête (`:nom`, `?`) dans la console ; « Filtrer par cette valeur » et colonnes masquées dans la grille ; Stop pendant le chargement d'une page ; SQLite interrompt une requête qui dépasse sa limite de temps ; confirmation de la clé d'un serveur SSH inconnu.
- API : corps multipart (aussi en curl et Postman), cookies gardés entre les requêtes, arrêt d'un « Run collection », page Réseau dans les Préférences (autorités de certification, certificat client, proxy).
- Tâches : les erreurs et avertissements de la sortie deviennent des problèmes de leurs fichiers.

### Modifié
- Le tunnel SSH d'une source de données n'accepte plus sans demander un hôte qu'il ne connaît pas.
- Les serveurs de langage s'installent avec des versions épinglées et sans scripts d'installation.
- Les pilotes de bases de données se compilent à part de l'éditeur (`--no-default-features` compile l'éditeur seul) ; le client API fait confiance aux autorités de certification du système.
- Beaucoup de listes et de vues font moins de travail : seules les lignes et colonnes visibles sont construites, la session s'écrit en arrière-plan, le pilote PostgreSQL ne s'enquiert des transactions que si besoin.

## [1.25.0] - 2026-11-09

### Ajouté
- Éditeur : plusieurs curseurs (Alt+clic, Alt+J pour l'occurrence suivante, Ctrl+Alt+Maj+J pour toutes, Ctrl+Alt+Haut/Bas, Échap), sélection en colonne (Alt+Maj+glisser), la parenthèse jumelle de celle du curseur, guides d'indentation et espaces visibles (Préférences), zoom (Ctrl+molette, Ctrl +/-/0).
- Fichiers : encodages (UTF-8 avec BOM, UTF-16, Windows-1252, ISO-8859-1/15) détectés, relus et choisis pour l'enregistrement ; fins de ligne et indentation choisies dans la barre d'état, indentation de chaque fichier détectée, et convertie entre espaces et tabulations.
- Commandes de texte : trier, supprimer les doublons, inverser et joindre les lignes, supprimer les espaces en fin de ligne, changer la casse (camel, snake, kebab…) ; taper une parenthèse ou un guillemet autour d'une sélection l'entoure.
- Les fichiers trop gros pour être ouverts d'un bloc sont montrés par parties, en lecture seule.
- Serveurs de langage : renommer un symbole (Maj+F6), infobulle au survol, formatage par le serveur et « formater à l'enregistrement ».
- Ligne de commande : `simpleedit fichier:ligne:col` ouvre dans la fenêtre qui tourne (`--new-window` pour une autre) ; commande « Nouvelle fenêtre ».
- Tâches d'un projet (Cargo, npm, Make, Go, `.simpleedit/tasks.json`) avec leur sortie et des erreurs cliquables (Ctrl+Alt+R) ; les commentaires TODO / FIXME dans le panneau Résultats.
- Comparer le texte avec le presse-papiers, le fichier sur le disque ou un autre fichier ; orthographe avec les dictionnaires Hunspell du système (Ctrl+Alt+S pour corriger un mot) ; ouvrir des fichiers par SSH.
- Bases de données : sources SQLite et MySQL / MariaDB, chacune avec son pilote ; export des lignes en instructions INSERT, en Excel ou en Markdown ; diagramme des tables d'un schéma (copié en texte Mermaid).
- API : tests sur la réponse, valeurs gardées dans l'environnement pour les requêtes suivantes, import OpenAPI / Swagger, « Lancer toutes les requêtes » d'une collection avec un rapport.
- Thèmes à fort contraste (Préférences) ; flèches et Entrée dans les petites listes.

### Modifié
- Chercher dans les fichiers : l'aperçu est un éditeur, Entrée et un double clic ouvrent la correspondance, le dossier est un champ avec son historique.
- Le protocole des pilotes est maintenant 19 : le pilote PostgreSQL est téléchargé de nouveau à la première utilisation.

## [1.24.0] - 2026-11-09

### Ajouté
- Chercher dans les fichiers : le dossier est un champ avec les dossiers déjà parcourus et un bouton pour en choisir un, comme dans IntelliJ.
- Chercher dans les fichiers : Entrée ouvre la correspondance choisie dans la liste, comme un double clic.

### Modifié
- Chercher dans les fichiers : l'aperçu d'une correspondance est un éditeur, avec les couleurs du langage, un menu clic droit (couper, copier, coller, supprimer, tout sélectionner), et ce qui y est tapé va dans le fichier.
- Chercher dans les fichiers : un double clic sur une correspondance ouvre le fichier à l'endroit du mot.

### Corrigé
- Chercher dans les fichiers : les options de « Dans » passent à la ligne au lieu de sortir de la fenêtre.

## [1.23.0] - 2026-11-09

### Ajouté
- Requêtes API, une version légère de Postman : un nouveau panneau (les deux flèches de la barre) pour envoyer des requêtes à une API. Une requête a sa méthode, son adresse, ses paramètres, ses en-têtes, un corps (JSON, texte, formulaire ou fichier) et une authentification (Bearer, Basic, clé d'API) ; la réponse montre son statut, sa durée et sa taille, le corps mis en forme (JSON, XML, HTML) ou brut, une recherche, les en-têtes et les cookies, et peut être copiée ou enregistrée.
- Des collections et des dossiers de requêtes, gardés à raison d'un fichier chacune ; un historique de ce qui a été envoyé ; des environnements avec des `{{variables}}` (les valeurs secrètes restent dans le trousseau du système) ; Cmd/Ctrl+S garde la requête dans sa collection.
- cURL : une commande collée devient une requête, et une requête se copie en commande. Les collections et les environnements de Postman (v2.1) s'importent et s'exportent ; ce qui ne peut pas être gardé est signalé.

## [1.22.0] - 2026-11-09

### Ajouté
- Console : plusieurs consoles en onglets ; une recherche dans l'historique de ce qui a été exécuté et de quoi remettre une entrée dans l'éditeur ; un bouton Formater pour le SQL ; le mot que le serveur a mis en cause est souligné ; le SQL d'un fichier en cours d'édition s'exécute sur la source de données de la console (Actions : « Exécuter le SQL du fichier »).
- Complétion : après `JOIN`, les tables liées par une clé étrangère viennent en premier ; après `ON`, la condition de la clé étrangère est proposée ; les fonctions des schémas le sont aussi.
- Tables : sélection d'un bloc de cellules (Maj et un clic ou les flèches), copié en TSV, CSV, `INSERT` ou Markdown ; une recherche dans toutes les colonnes, et un champ sous chaque colonne (`> 10`, `= abc`, `~ regex`, `null`), le tout avec le `WHERE` ; une ligne s'ouvre en formulaire (F4), avec une liste pour les booléens, les énumérations et les clés étrangères, et un contrôle et une mise en forme du JSON.
- Import d'un fichier CSV ou JSON dans une table, avec la colonne où va chaque champ, tout ou rien.
- Copie d'une table, avec ou sans ses lignes, vers une autre source de données ; sauvegarde et restauration d'une base, d'un schéma ou d'une table (`pg_dump`, `pg_restore` et `psql` sont cherchés sur la machine, y compris à travers un tunnel SSH).
- Santé d'une base : tailles, lignes mortes, dernier vacuum et analyze, `VACUUM` et `ANALYZE` d'une table, et les index que personne ne lit.
- Une source de données peut être marquée comme production : chaque modification demandée dans la console est confirmée. Sur toute source, un `UPDATE` ou un `DELETE` sans `WHERE` est confirmé d'abord.

### Modifié
- Les lignes liées à une ligne sont listées dans une fenêtre à part (« Lignes liées »), en deux groupes avec leur sens et des conditions courtes, au lieu d'une longue liste dans le menu d'une cellule.
- Le protocole du driver passe à 18 : le driver est téléchargé de nouveau au premier usage.

## [1.21.0] - 2026-11-08

### Ajouté
- Le message « driver non installé » dans l'arbre d'une source de données est cliquable : un clic ouvre les réglages de la source, où le driver se télécharge.

## [1.20.0] - 2026-11-08

### Ajouté
- Les tables et l'arbre sont lus par une session qui reste ouverte : la connexion, le TLS et le tunnel SSH ne sont payés qu'une fois, plus à chaque page.
- Le DDL d'une table couvre les tables partitionnées et leurs partitions, les tables non journalisées et les triggers ; une vue ou une vue matérialisée montre son SQL depuis le menu de l'arbre, et une fonction ou une procédure montre son SQL au clic.
- Arrêter demande au serveur d'annuler la requête : elle s'arrête aussi sur les serveurs antérieurs à PostgreSQL 14.
- La complétion connaît jusqu'à 100 000 colonnes, celles des schémas utilisés d'abord, et dit quand elle est partielle.

### Corrigé
- Un texte à plusieurs commandes (le DDL d'une table avec ses index, par exemple) s'exécute de nouveau dans la console ; il était refusé en 1.19.0.

## [1.19.0] - 2026-11-08

### Ajouté
- La console garde sa session : une transaction commencée dans une exécution, une table temporaire ou un `SET` sont encore là à la suivante. Une transaction ouverte est signalée, avec des boutons Valider et Annuler, et les lignes d'une requête sont lues dans cette même session.
- La console s'exécute dans la base de votre choix (une liste près de la connexion), et ses onglets de résultat y restent.
- Plan et Plan mesuré (requêtes de lecture seulement) dans la console.
- Toutes les lignes d'une table ou d'une requête, avec son filtre et son tri, s'exportent en CSV ou JSON depuis la grille, lues en flux depuis le serveur.

### Modifié
- Les pages d'une table suivent sa clé primaire (la place de la ligne sans clé) : une ligne n'est jamais sur deux pages ni sur aucune.

### Corrigé
- Trier sur un nombre, une date ou toute colonne qui n'est pas du texte la triait comme du texte (10 avant 2).
- Les changements de l'éditeur de table forment une transaction : un échec laisse la table comme elle était.
- Un onglet de résultat qui a écrit (`INSERT … RETURNING`, un plan) n'est plus rejoué par Actualiser.
- Une source en lecture seule refuse maintenant ce qui pourrait écrire ou lever la protection, dans la console et dans le champ `WHERE`.
- Avec un tunnel SSH, l'arbre de plusieurs bases fonctionne avec un port local fixé, et `verify-full` vérifie le certificat contre le nom du serveur.
- Une requête que le serveur ne peut pas préparer dans une transaction ouverte donne sa propre erreur.

## [1.18.0] - 2026-11-08

### Ajouté
- Les bases de données, comme dans un IDE JetBrains : un bouton ouvre un panneau de sources de données. **Seul PostgreSQL est pris en charge dans cette première version.** Son driver est un petit programme séparé, téléchargé et vérifié par signature la première fois.
  - Une source : URL ou hôte, utilisateur et mot de passe (gardé dans le trousseau du système avec *Toujours*), TLS de désactivé à verify-full, tunnel SSH, `.pgpass`, lecture seule, fuseau horaire, script de démarrage, durée maximale des requêtes, filtres de schémas et d'objets, fichier de driver.
  - L'arbre : bases, schémas, tables et vues dépliables sur leurs colonnes, clés et index, fonctions, séquences et types, une zone de recherche, un clic droit pour créer une table ou un schéma.
  - Une table s'ouvre dans un onglet, groupé et coloré par source : pages, tri, `WHERE`, édition cellule par cellule (NULL, sélecteur de date, ajout, suppression, validation en une transaction), tables sans clé primaire aussi, colonnes redimensionnables, visualiseur de valeurs longues et de JSON, copie d'une cellule ou d'une ligne, et lignes liées par clés étrangères, dans les deux sens.
  - Une console : requêtes exécutées (sélection, courante ou toutes), bouton Arrêter, coloration et complétion SQL, journal de ce que l'app exécute.
  - Un éditeur de table : colonnes, types (avec une expression `USING`), valeurs par défaut, clés, contraintes et index modifiés sur place, schéma, nom, commentaires, et le SQL exécuté en une transaction ; le DDL d'une table avec Copier ; vider et supprimer avec confirmation. PostgreSQL ne sait pas déplacer une colonne : les nouvelles sont ajoutées à la fin.
- Une source de données demande un second clic avant d'être supprimée.

## [1.17.0] - 2026-11-07

### Ajouté
- Sur macOS, les menus (Fichier, Édition, Affichage, Aide) sont dans la barre de menus du système, à côté du menu de l'application avec À propos, Préférences et Quitter.
- Dans le panneau Git, les actions de l'onglet Branches se redimensionnent en tirant leur bord gauche ; la largeur est retenue.
- Dans le menu Affichage, Sombre et Clair sont deux entrées, la courante étant cochée.

### Modifié
- Dans le panneau Git, Remotes et Dépôts sont dans l'onglet Branches, Patchs dans l'onglet Commit ; Fetch n'est plus répété dans l'en-tête.
- Les popins des outils Git se ferment avec une croix, et leurs boutons secondaires sont cerclés comme le reste de l'app.
- Sur macOS, la fenêtre n'a plus de barre de titre à elle.

## [1.16.1] - 2026-11-06

### Corrigé
- Dans la recherche partout, le bouton qui envoie les résultats au panneau Résultats le dit.

## [1.16.0] - 2026-11-06

### Ajouté
- Historique local, comme dans IntelliJ IDEA : ce que les fichiers ont été, gardé sur cette machine quoi que sache Git, pendant 5 jours travaillés par défaut (Préférences > Git, Désactivé pour l'arrêter). Voir l'historique depuis l'éditeur, l'arbre ou la liste des fichiers, pour un fichier ou un dossier : révisions avec recherche dans leur contenu, les deux fichiers côte à côte avec des flèches pour rétablir un changement, ou vue compacte ; restauration d'une version, création de patch, fichiers supprimés récupérés. Labels à la main ou automatiques à chaque commit.
- Git, d'après IntelliJ IDEA :
  - Renommer une branche ; comparer une branche à la branche courante, dans le log, dans les deux sens.
  - Récupérer un fichier d'une branche ou d'une révision ; historique d'une sélection.
  - Options de commit : Signed-off-by, ignorer les hooks, autre auteur, messages récents.
  - Boîte de push : les commits qui partent, le remote et la branche, les tags ; pousser jusqu'à un commit. Un push refusé propose de rebaser ou fusionner, puis repousse.
  - Remotes : ajouter, modifier, supprimer.
  - Filtres du log, tous à la fois : auteur, dates, dossier ou fichier, premier parent, sans fusions.
  - Fixup et Squash Into depuis un commit ; retirer des fichiers d'un commit ou les extraire dans leur propre commit ; appliquer les changements de quelques fichiers d'un commit sans commiter.
  - Blame : ignorer les espaces, détecter les déplacements, masquer un commit.
  - Patchs : copier ou enregistrer les modifications locales et les commits, appliquer depuis un fichier ou le presse-papiers.
  - Fusion et rebase avec options (`--no-commit`, `--onto`, `--update-refs` et d'autres).
  - Dépôts : l'état de chaque projet, le choix de celui affiché, fetch, pull ou push sur tous.

### Modifié
- Ctrl+Maj+K ouvre la boîte de push.
- La recherche partout et Chercher dans les fichiers ont un bouton de fermeture.

### Corrigé
- Dans un diff, les flèches ramènent à l'écran un changement isolé.
- Les longues lignes ne passent plus sous les boutons du log et des remotes.

## [1.15.1] - 2026-11-06

### Ajouté
- Clic droit sur l'étiquette d'un projet dans les onglets : Fermer tous les onglets de ce projet. Une confirmation est demandée pour les fichiers non enregistrés, et l'étiquette des autres fichiers ferme ses onglets de la même façon.

## [1.15.0] - 2026-11-06

### Ajouté
- Onglets par projet : chaque projet a une couleur, en liseré sur ses onglets et en pastille dans l'arbre des projets et la liste des onglets. Avec des fichiers de plusieurs projets ouverts, les onglets d'un projet sont côte à côte derrière une étiquette à sa couleur. Un clic sur l'étiquette replie ou ouvre le groupe, la glisser déplace tout le groupe, et un clic droit change la couleur du projet. Un onglet lâché parmi ceux d'un autre projet revient dans son groupe.

### Modifié
- Dans un groupe, les onglets n'affichent le dossier que si deux de ses fichiers portent le même nom.

## [1.14.0] - 2026-11-06

### Ajouté
- Remplacer dans les fichiers, comme dans IntelliJ IDEA : Ctrl+Maj+R, ou le nouveau Remplacer dans ce dossier de l'arbre du projet. Avec une expression régulière, `$1` et `${nom}` donnent les groupes, et `\l \u \L \U \E` changent la casse ; Conserver la casse garde la casse de ce qui est remplacé. Chaque correspondance montre son remplacement avant toute écriture. Remplacer traite une correspondance, Tout remplacer les autres après confirmation ; les fichiers ouverts dans l'éditeur sont modifiés là (Ctrl+Z annule), les autres sur le disque (Annuler le remplacement).
- Panneau Résultats, comme la fenêtre Find d'IntelliJ : Ctrl+Entrée y envoie les correspondances, en onglets épinglables, par fichier ou par dossier. Suppr exclut une correspondance, Inser la réinclut, Ctrl+X la retire, Alt+L et Alt+D remplacent, Ctrl+F5 relance la recherche, Ctrl+Alt+↑/↓ parcourent les correspondances, Alt+O les exporte.

### Modifié
- Chercher dans les fichiers a été refait : mots entiers, recherche sur plusieurs lignes, masque de fichiers (`*.js, !test*.js`), dans ou hors des commentaires et des chaînes, aperçu des lignes autour de chaque correspondance, épingle, recherches récentes (Alt+↓). La recherche porte sur le projet, un dossier avec ou sans ses sous-dossiers, ou les fichiers ouverts, récents, modifiés ou courant.
- Chercher dans les fichiers et la recherche partout trouvent maintenant les fichiers que Git ignore un par un, comme un `.env`, mais pas les dossiers qu'il ignore entiers. Dans Chercher dans les fichiers, les fichiers ignorés par Git peuvent être désactivés.
- La recherche partout envoie ses résultats au panneau Résultats.

## [1.13.0] - 2026-11-05

### Ajouté
- Recherche partout, comme dans IntelliJ IDEA : Maj deux fois ouvre un champ qui trouve classes, fichiers et dossiers, symboles, actions, réglages et texte, par onglet (Tout, Classes, Fichiers, Symboles, Actions, Texte, et Git une fois activé dans les Préférences) ou tout à la fois. Sans rien taper, elle liste les fichiers récents. Maj deux fois encore (ou Alt+N) inclut les éléments hors projet : ce que Git ignore, les bibliothèques. `nom:ligne:colonne` ouvre un fichier à un endroit, `Type.nom` trouve un nom qualifié, `/` liste les réglages (basculés ON/OFF sur place) et les pages des Préférences, un calcul (`2^10`, `sqrt(2)`, `0xff + 1`) est fait et copié avec Entrée. Les actions se trouvent par leurs mots dans n'importe quel ordre, par synonymes et par des abréviations à soi (clic droit sur une action), et Alt+Entrée définit le raccourci d'une action. Les résultats se filtrent par type de fichier et s'ouvrent dans Chercher dans les fichiers. Tab et Maj+Tab changent d'onglet, Ctrl+↑/↓ vont au premier et au dernier résultat.
- Raccourcis des onglets : Ctrl+Maj+N (fichiers), Ctrl+Alt+N (classes), Ctrl+Alt+Maj+N (symboles), Ctrl+Maj+A (actions).

### Modifié
- Aller à un fichier et la palette de commandes sont maintenant les onglets Fichiers et Actions de la recherche partout.

## [1.12.0] - 2026-11-05

### Ajouté
- Complétion du code par les serveurs de langage (TypeScript/JavaScript, Rust, Python, Go, C/C++, Java et les autres que l'éditeur connaît). La liste s'ouvre en tapant un nom ou après `.`, `::`… (Ctrl+Espace pour la demander), ne contient que ce que le serveur propose, filtré par ce qui est tapé, dans l'ordre du serveur, avec le type de chaque élément, sa signature et sa documentation. Entrée insère l'élément, Tab remplace la fin du mot ; les imports sont ajoutés avec lui (une seule annulation), et les arguments d'une fonction se remplissent avec Tab. Une liste que le serveur annonce incomplète est redemandée pendant la frappe, et tant que le serveur charge le projet la liste l'indique puis est redemandée quand il a fini. Sans serveur de langage, rien n'est proposé.
- Infos sur les paramètres : la signature de l'appel en cours, avec le paramètre sous le curseur mis en avant, s'ouvre sur `(` et `,` (Ctrl+P pour la demander) ; Alt+↑/↓ parcourt les surcharges.
- Préférences > Éditeur : complétion activée ou non, pendant la frappe ou seulement au raccourci, et par langage : imports depuis les autres modules (TypeScript/JavaScript, Rust, Python), complétions postfixes et arguments des appels (Rust).
- Les serveurs de langage démarrent à l'ouverture d'un fichier de leur projet et le chargent en arrière-plan ; à chaque frappe, seule la partie modifiée leur est envoyée.

## [1.11.0] - 2026-11-05

### Modifié
- Un nouveau look : le fond est le gris foncé d'IntelliJ, les cadres (fichiers, éditeur, barre des panneaux) se touchent et sont séparés par des traits fins, comme dans Zed, et plus rien n'est arrondi (boutons, champs, menus, cartes, surlignages).
- Les onglets suivent Zed : une barre un peu plus claire que l'éditeur, des traits fins entre les onglets, et l'onglet ouvert de la couleur de l'éditeur, dans son prolongement.

### Retiré
- Le bouton « Formater le code » au-dessus de l'éditeur : il est dans le menu Édition, dans le menu du clic droit de l'éditeur, dans la palette et a son raccourci.

## [1.10.0] - 2026-11-05

### Ajouté
- Des icônes colorées devant le nom des fichiers, selon leur type (Rust, TypeScript, JSON, Docker, npm, YAML, Markdown, images…), dans l'arborescence, les fichiers ouverts, les onglets, les panneaux Git, scratch et signets, Aller à un fichier et Chercher dans les fichiers ; les dossiers ont un contour fin. Les icônes viennent du jeu Seti de la Nerd Font et de Lucide.

### Corrigé
- Un projet ouvert par un lien symbolique (et tout projet sous `/var` sur macOS) est de nouveau coloré selon Git dans l'arborescence.

## [1.9.0] - 2026-11-05

### Ajouté
- Projets : les dossiers ajoutés à la sidebar (Fichier > Ajouter un dossier, ou le `+` du panneau Projets) s'affichent en arborescence, lue au fil de l'ouverture des dossiers et tenue à jour quand le disque change. Depuis l'arbre : nouveau fichier, nouveau dossier, renommer, dupliquer, supprimer (un dossier après confirmation), déplacer en glissant sur un dossier, copier le chemin, ouvrir un terminal ici, afficher dans le gestionnaire de fichiers, chercher dans ce dossier. Les flèches se déplacent dans l'arbre et Entrée ouvre. Tout replier, masquer ce que Git ignore, et des noms à exclure (`node_modules/, *.log`) dans Préférences > Éditeur.
- Une barre à gauche ouvre le panneau Fichiers ou Projets (un à la fois) et regroupe les boutons du terminal, des fichiers scratch, des signets et de Git ; la barre sous la liste des fichiers disparaît.
- Des onglets au-dessus de l'éditeur : ils défilent à la molette, se réordonnent en glissant, se ferment au clic du milieu, montrent le type de fichier, et une liste (`⌄`) les regroupe tous. Ctrl+Tab va à l'onglet vu avant (plus loin en gardant Ctrl), Ctrl+Maj+T rouvre l'onglet fermé. Un fichier ouvert depuis l'arbre prend un onglet d'aperçu (en italique), gardé dès qu'il est modifié ou ouvert d'un double-clic.
- Aller à un fichier (Ctrl+Maj+N) : un fichier des projets retrouvé par son nom. Chercher dans les fichiers (Ctrl+Maj+F) : un texte dans tous les fichiers des projets, ou du dossier choisi dans l'arbre, avec la casse et les expressions régulières.
- Les fichiers sont colorés selon leur état Git dans l'arbre et sur les onglets (modifié, nouveau, en conflit, ignoré), et un point rouge marque les fichiers où le lint a trouvé des erreurs.

### Corrigé
- Un menu ouvert ne se ferme plus tout seul pendant qu'on le parcourt à la souris.

## [1.8.1] - 2026-11-04

### Corrigé
- L'espace entre la liste des fichiers et l'éditeur était deux fois plus large que les autres ; il est maintenant d'un seul espace, et tout cet espace permet de redimensionner la liste.

## [1.8.0] - 2026-11-04

### Ajouté
- Lint : les problèmes trouvés par les linters et les serveurs de langage s'affichent dans l'éditeur, avec une carte au survol qui donne le message, la règle et les corrections. Désactivé au départ : on l'active pour chaque langage dans Préférences > Lint (on peut aussi l'activer depuis le clic droit de l'éditeur).
- Les outils sont trouvés tout seuls, jamais installés : ceux du projet (`node_modules/.bin`, `.venv`, `vendor/bin`), puis ceux du système ; on peut choisir un chemin pour chaque outil. ESLint, TypeScript (serveur de langage), Ruff, flake8, pycodestyle, pylint, mypy, Clippy, go vet, golangci-lint, cppcheck, ShellCheck, Stylelint, yamllint, markdownlint, RuboCop, php, luacheck, ktlint, SwiftLint, SQLFluff, HLint, xmllint, JSON, et les serveurs de langage de Rust, Go, C/C++, Java, C#, Ruby, PHP, Kotlin, Swift, Dart, Lua, Haskell et d'autres.
- Corrections : un problème depuis sa carte, ou tous les problèmes de la même source (ESLint, TypeScript…) du fichier ; « Corriger les problèmes du fichier » depuis le menu Édition, la palette, le clic droit de l'éditeur et d'un fichier de la liste. Par défaut, seules les erreurs sont corrigées (les avertissements, ou tout, dans les réglages) ; les corrections peuvent aussi être appliquées à l'enregistrement.
- Chaque gravité a son marquage (trait ondulé, trait droit, surlignage, ou trait ondulé et surlignage) et sa couleur. Les problèmes apparaissent aussi dans la minimap et dans la barre d'état (`✖ 2 ⚠ 3`, un clic va au suivant) ; problème suivant et précédent dans le menu Édition et la palette.
- Quand le lint tourne : pendant la frappe, à l'enregistrement ou seulement sur demande, et une première analyse à l'ouverture d'un fichier (une option). La barre d'état dit quand aucun outil n'a été trouvé, et ce dont un outil en échec s'est plaint.
- Les Préférences sont dans le menu Fichier.

### Corrigé
- L'éditeur ne perd plus son focus ni son curseur quand une carte flottante s'ouvre ou se ferme.

## [1.7.0] - 2026-11-04

### Ajouté
- Éditeur divisé : l'éditeur peut être divisé autant de fois que l'on veut, côte à côte ou l'un au-dessus de l'autre, et de nouveau dans n'importe quel panneau. On le trouve dans le menu Affichage, la palette de commandes, le clic droit de l'éditeur et, pour montrer un fichier dans un nouveau panneau, le clic droit de la liste des fichiers (Ouvrir à droite, Ouvrir en bas). Chaque panneau a un en-tête avec son fichier et une croix pour le fermer. Un clic dans un panneau lui donne le focus ; la molette le fait défiler sans. Les panneaux sur un même fichier gardent leur curseur et leur défilement, et le texte suit.

## [1.6.0] - 2026-11-04

### Ajouté
- La liste des fichiers se redimensionne en tirant son bord (sa largeur est retenue) et affiche le chemin complet dans une infobulle. Clic droit, Supprimer, supprime vraiment un fichier, avec une confirmation et une case pour le retirer aussi de Git quand il est suivi.
- Les modifications d'un fichier versionné sont aussi marquées dans la minimap par une bande, comme les signets. Dans la marge, le curseur est une flèche, et une main sur les chevrons de repli, les modifications et les signets. Le blame affiche une carte à la IntelliJ après un court délai, et « version précédente de cette ligne » ouvre le fichier tel qu'il était avant ce commit.
- Raccourcis clavier revus d'après IntelliJ (les raccourcis personnalisés sont conservés), et Ctrl+Maj+B pour la liste des branches.
- Panneau Git : Fetch (et fetch automatique réglé dans les Préférences) avec une alerte de nouveaux commits ; Pull et Merge en boutons scindés dont les modes (pull, pull --rebase, fast-forward seul, merge, squash...) se règlent dans les Préférences ; les nouvelles branches et tags se nomment dans une fenêtre ; les tags se poussent et se suppriment sur origin ; annuler le dernier commit ; mettre un seul fichier de côté ; ajouter un fichier à .gitignore.
- Diffs : indexer ou désindexer un bloc ou les lignes sélectionnées, mots modifiés surlignés dans une ligne, un bouton pour ignorer les espaces, un bouton pour changer le contexte (3, 10, 30 lignes, fichier entier), et la coloration syntaxique.
- Log : un menu clic droit pour créer une branche ou un tag ici, checkout, reset (soft, mixed, hard) et comparer ; une recherche par message, auteur, texte ajouté ou retiré, fichier ou date ; et un rebase interactif (réordonner, renommer, éditer, squash, fixup, supprimer).
- Un sélecteur de branche dans la barre d'état, avec filtre et création de branche.
- Les panneaux du bas (Git, terminal, fichiers scratch, signets) se redimensionnent en tirant leur bord haut. Les boutons sous la liste des fichiers suivent la largeur de la liste, qui ne peut pas être plus étroite que ce qu'ils demandent.
- Un fichier scratch créé sans nom s'appelle `scratch1`, `scratch2`...

### Corrigé
- Une erreur Git s'affiche dans la barre d'état quand le panneau Git est fermé.

## [1.5.0] - 2026-11-03

### Ajouté
- Panneau Git (bouton à l'icône de branche sous la liste des fichiers, ou son raccourci) avec quatre onglets. **Commit** : fichiers indexés et modifiés, message de commit, Modifier le dernier commit, Commit et Push, et le diff du fichier ouvert. **Stash** : enregistrer, appliquer, retirer et supprimer. **Log** : le graphe des commits par branche avec les fichiers et le message d'un commit, copier le hash, cherry-pick, revert, supprimer, regrouper (squash) et renommer le message. **Branches** : branches locales et distantes et tags, pour créer, basculer, fusionner, rebaser, pousser, forcer le push (avec protection) et supprimer.
- Les diffs s'ouvrent par défaut côte à côte, adaptés à la largeur de la fenêtre, ou en vue unifiée (un bouton avec infobulle bascule). On peut sélectionner le texte au caractère (un double-clic prend un mot) et le copier (Ctrl+C, Ctrl+A, clic droit). Des flèches remettent un bloc de changements, y compris pour les fichiers indexés. Un diff peut s'ouvrir dans un onglet de l'éditeur, être comparé au fichier actuel, et se suivre avec Ctrl+Z.
- Un sous-menu Git sur un fichier (liste des fichiers et clic droit de l'éditeur) : indexer, commit de ce fichier, diff, comparer avec une branche, un tag ou une révision, et l'historique du fichier.
- Les lignes modifiées sont marquées dans la gouttière et à côté de la barre de défilement. Un clic sur une barre affiche une flèche unique qui remet le changement.
- Conflits (rebase, merge, cherry-pick, revert) : une alerte en haut les annonce avec un bouton pour les résoudre, et disparaît toute seule dès qu'ils sont résolus ou que l'opération est abandonnée. Chaque fichier en conflit s'ouvre en trois colonnes avec un résultat modifiable, la résolution d'un côté en un clic, la résolution automatique des conflits simples, annuler et rétablir.
- Blame dans la gouttière, et un bouton pour montrer le commit d'une ligne dans le log.
- Les fichiers s'enregistrent tout seuls un instant après la dernière modification (une option des Préférences).

### Corrigé
- Annuler un renommage indexé remet l'ancien nom ; une ligne supprimée qui commence par `-- ` reste dans le diff ; le dernier commit peut être supprimé ; renommer le dernier commit n'y ajoute plus ce qui est indexé ; l'historique d'un fichier se dessine sur une seule ligne.

## [1.4.0] - 2026-11-03

### Ajouté
- Panneau des marque-pages : un bouton sous la liste des fichiers ouvre un panneau avec chaque fichier marqué et, dessous, ses lignes marquées (`58: du code`). Un double-clic ouvre le fichier, ou le fichier à la ligne choisie. On ajoute un fichier depuis le clic droit de la liste des fichiers, une ligne depuis le clic droit de l'éditeur (le curseur va maintenant sur la ligne cliquée). Un clic droit dans le panneau supprime un marque-page.
- Les marque-pages s'affichent en ruban jaune dans la gouttière et en repère jaune dans l'aperçu à droite.

## [1.3.0] - 2026-11-03

### Ajouté
- Fichiers scratch : un bouton sous la liste des fichiers ouvre un panneau pour créer des notes et des essais hors de tout projet : un nom et une extension choisie dans une liste alphabétique (ou aucune). Ils s'enregistrent pendant la frappe, ne se ferment jamais, restent hors de la liste des fichiers et durent jusqu'à leur suppression (clic droit, Supprimer, avec confirmation). Leur dossier se change dans les Préférences, et les fichiers le suivent.

## [1.2.0] - 2026-11-02

### Ajouté
- Terminal intégré : un bouton `>_` sous la liste des fichiers ouvre un panneau de terminal en bas de la fenêtre, avec des onglets pour lancer plusieurs shells (« + » en ajoute un, « × » en ferme un, « — » masque le panneau). Il démarre dans le projet du fichier ouvert et gère les couleurs, le défilement à la molette, la sélection à la souris, le copier-coller (Ctrl+Maj+C / V, Cmd+C / V sur macOS) et les programmes plein écran. Alt+F12 (modifiable), le menu Affichage et la palette de commandes l'ouvrent et le ferment.

## [1.1.0] - 2026-11-02

### Ajouté
- Une petite croix à droite de chaque fichier de la barre latérale ferme son onglet aussitôt, sans confirmation, même avec des modifications non enregistrées.
- « Fermer les autres onglets » et « Fermer tous les onglets » dans le menu Fichier, la palette de commandes et le menu du clic droit sur un fichier de la barre latérale (là, « les autres » garde le fichier sur lequel vous avez cliqué). Une seule confirmation couvre tous les onglets modifiés.

### Corrigé
- Un clic n'importe où en dehors d'un menu ouvert le ferme, y compris sur les zones vides de la barre latérale, de la barre d'outils et de la barre d'état.

## [1.0.1] - 2026-11-02

### Corrigé
- La coloration syntaxique ne rend plus le reste du fichier vert après un texte entre accents graves contenant `${…}` en JavaScript, TypeScript, JSX et TSX, et un nom de balise JSX en fin de ligne (`<button` suivi de ses attributs) a la même couleur que sa balise fermante.
- JSX, TypeScript, TSX, Kotlin, Swift, SCSS, Less et TOML ont maintenant leur propre grammaire au lieu de celle d'un langage voisin, et les fichiers JSX ne finissent plus dans une fausse expression régulière.

## [1.0.0] - 2026-11-02

### Ajouté
- Première version de SimpleEdit : un éditeur de texte rapide, stable et multiplateforme pour macOS (Apple Silicon) et Linux (x86_64), écrit en Rust.
- Édition : coloration syntaxique pour plus de 30 langages, recherche et remplacement avec expressions régulières, opérations sur les lignes, pliage de code, marque-pages, aperçu Markdown, formatage du code par des outils externes, thèmes sombre et clair, français et anglais, et une session qui conserve le texte non enregistré entre deux lancements.
- Aller à la définition : Ctrl+clic (Cmd+clic sur macOS) sur une fonction, une variable, une classe, une interface… mène à sa définition, et sur une définition il liste les endroits où elle est utilisée. Il ne répond que s'il est sûr de lui : jamais de résultat faux.
- Retour / Avance (Alt+Gauche / Alt+Droite, boutons de la souris, menu et palette de commandes) parcourent les endroits d'où l'on a sauté, d'un onglet à l'autre.
- Serveurs de langage, facultatifs : Préférences > Serveurs de langage installe et retire celui d'un langage (Rust, Python, TypeScript / JavaScript dont React et Next.js, Go, Shell, PHP, C#) sans droits administrateur, et la barre d'état le propose à l'ouverture d'un fichier. Sans serveur, les définitions sont trouvées par recherche de motifs.
