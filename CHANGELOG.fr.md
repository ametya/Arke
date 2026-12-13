# Historique des modifications

Généré par `cargo xtask version` à partir des fichiers de `.changeset/` ; la version anglaise est [CHANGELOG.md](CHANGELOG.md).

## 0.13.0 (2026-12-13)

### Nouveautés

- Arke fonctionne sous Linux en aperçu dans les versions candidates : X11 et Wayland, une archive tar.gz qui s’installe par utilisateur avec install.sh et se met à jour toute seule, ainsi que des paquets .deb, .rpm et Arch.
- Linux : le service d’arrière-plan de recherche sur tout l’ordinateur (Paramètres › Recherche › Mise à jour en direct) arrive sous Linux : il suit chaque disque local dans son ensemble dès le démarrage, sous-volumes btrfs compris, si bien que les changements faits avec Arke fermé sont trouvés à l’ouverture sans reparcourir le disque ; chaque utilisateur n’entend parler que des dossiers qu’il peut ouvrir. Sous NixOS, le module du flake d’Arke l’active (programs.arke.searchService).
- Recherchez les fichiers en double depuis le menu contextuel d’un dossier ou de son arrière-plan : les fichiers sont comparés par taille, puis par leurs 64 premiers Kio et enfin par SHA-256, les copies étant regroupées par contenu dans une fenêtre en lecture seule ; rien n’y est supprimé.
- La colonne Taille dessine une petite barre sous la taille de chaque fichier et dossier, proportionnelle à l’élément le plus gros affiché.
- Étiquettes de couleur : marquez fichiers et dossiers depuis le menu contextuel avec l’une des sept couleurs ; la couleur suit l’élément entre dossiers et sessions, s’affiche comme un point à côté du nom, et chaque couleur utilisée crée un dossier intelligent dans la barre latérale avec tout ce qui est marqué ainsi.
- Extensions : les scripts Lua du dossier des extensions ajoutent des commandes au menu contextuel et peuvent déclarer des panneaux en lecture seule ; les scripts `.wasm` s’exécutent dans un interpréteur intégré sans installer wasmtime ; Paramètres › Extensions indique ce qui a été chargé et ce qui a échoué.
- Les dossiers Dropbox et Google Drive sont détectés sur ce PC (y compris My Drive et Shared drives d’un Google Drive monté) et listés dans la barre latérale ; les fichiers y portent le badge du fournisseur, et « Copier le lien cloud » exécute la commande du fournisseur depuis le menu contextuel de Windows.
- Enregistrez une recherche depuis le panneau d’options pour ce PC ou pour un dossier : elle apparaît dans Recherches enregistrées des favoris, se rouvre dans ce périmètre et peut être renommée depuis sa ligne avec F2 ou Renommer.
- Treemap… dans le menu contextuel d’un dossier ou de son arrière-plan affiche les dossiers et fichiers qu’il contient directement sous forme de tuiles proportionnelles ; un clic sur un dossier l’ouvre et Monter revient en arrière.

### Corrections

- Une fenêtre nouvelle ou restaurée ne s’ouvre plus exactement sur une fenêtre ouverte : elle se décale vers le bas et la droite.
- Au premier démarrage sur un dossier, la page d’accueil s’ouvre dans un onglet à côté au lieu de remplacer le dossier.
- Les fichiers sans extension sont prévisualisés d’après leur contenu : images, PDF, vidéos, son, scripts et texte.
- Les vignettes de photos apparaissent plus tôt : elles sont créées à partir de l’aperçu intégré, et sur disque dur les grandes affichent cet aperçu pendant la lecture.
- La création de l’index de recherche sur un disque dur est plus rapide (environ un tiers de temps en moins pour une grande arborescence).
- La suppression vers une Corbeille contenant beaucoup d’éléments ne reste plus sur « Préparation… » pendant le comptage.
- Linux : la colonne Autorisations affiche les droits de chaque élément comme `ls -l` (rwxr-xr-x) et permet de trier par ceux-ci ; les paquets présentent Arke aux logithèques (AppStream), et un Arke installé avec Nix laisse les mises à jour à Nix.
- Linux : les paquets .deb, .rpm et Arch d’Arke sont mis à jour par le gestionnaire de paquets depuis les dépôts signés d’Arke (`install.sh --package` les configure), et Paramètres › Mises à jour explique comment les ajouter s’ils manquent. Un flake Nix officiel, l’origine de l’installation dans le rapport de problème et des liens d’Arke (notes de version, code source, signaler un problème) qui s’ouvrent dans le navigateur sont aussi inclus.
- Linux : la recherche sur tout l’ordinateur continue de suivre les changements sur les disques qui ont plus de dossiers que le système ne permet d’en surveiller : elle en surveille autant que possible, indique que le reste est actualisé chaque jour et ne reparcourt plus sans cesse tout le disque.
- Le fork d’Arke s’appelle désormais Arke+. Les versions Windows peuvent utiliser la signature Authenticode lorsqu’un certificat approuvé est configuré ; les dossiers Dropbox enregistrés dans Windows Cloud Files peuvent afficher l’état de synchronisation natif.
- Le défilement des grands dossiers est un peu plus rapide : sans étiquettes, les lignes ne normalisent plus les chemins, et les racines cloud configurées sont normalisées une fois au lieu de l’être par ligne (construction de ligne dans le test à 100 000 entrées : 0,15 ms → 0,14 ms ; cadence d’images inchangée).
- « Ouvrir les dossiers dans Arke » est vérifié toutes les cinq minutes pendant qu’Arke tourne, et l’enregistrement des dossiers est réparé si une mise à jour de Windows ou une stratégie l’a modifié.
- Les avis de mise à jour utilisent désormais le nom Arke+, et les titres de What's New sont traduits dans toutes les langues d’interface prises en charge.
- Les toasts d'un volet passent désormais au-dessus des notes de bienvenue et de mise à jour au lieu de dessous, et les notes s'empilent dans un même coin.
- « Rechercher les doublons » signale les fichiers de toute taille non vide (y compris une note répétée de 52 octets) et lit aux lecteurs d'écran ce qui est ignoré.
- La ligne du volet garde « Nouveau dossier » quand une sélection est active, un onglet fractionné garde le volet recherché encadré, et les boutons de menu japonais ont la place pour leurs libellés ; « Étiquette », « Extensions » et « Copier le lien cloud » n'affichent plus de touches d'accès numériques.
- Le bouton « Personnaliser » de la page de bienvenue fonctionne avec Développer/Réduire d'UI Automation, les interrupteurs de lecteurs dans Paramètres › Recherche sont grisés tant que la recherche du PC est désactivée, et `arke.exe --api` lit une requête canalisée sans `-`.
- La capacité d'un lecteur est lue avec sa ligne par les lecteurs d'écran (l'infobulle qui couvrait le « + » de Réseau est supprimée), et la barre d'état pour lecteurs d'écran reste dans la fenêtre.

## 0.12.3 (2026-12-10)

La version Arke 0.12.3 dont ce fork est parti. Les notes complètes sont dans l’[historique upstream](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
