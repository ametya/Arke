# Historique des modifications

Généré par `cargo xtask version` à partir des fichiers de `.changeset/` ; la version anglaise est [CHANGELOG.md](CHANGELOG.md).

## 0.16.2 (2027-01-02)

### Corrections

- Les miniatures ne disparaissent plus lorsque l’assistant de miniatures met du temps à démarrer sur une machine occupée : il signale désormais qu’il est prêt avant que ne commence le temps accordé à une requête. Les tests automatisés de l’interface sont également plus stables : le test de la carte proportionnelle attend la fin de l’analyse du dossier et les tests les plus lents disposent de plus de temps, ce qui rend les vérifications de version plus fiables.

## 0.16.1 (2027-01-01)

### Corrections

- Les panneaux de plugins passent désormais d’un champ ou bouton à l’autre avec Tab et Maj+Tab, conservent les modifications faites pendant l’exécution d’une action et effacent les valeurs enregistrées des champs qu’un plugin n’a plus. Les plugins Wasm en boucle s’arrêtent au lieu de rester bloqués, le texte renvoyé par le panneau est limité à 64 KiB, les actions ignorent les clés de champ inconnues et les champs en double gardent la première entrée, et fermer un panneau empêche une action tardive de copier dans le presse-papiers.
- Les recherches multi-dossiers ignorent désormais un dossier choisi situé dans un autre dossier choisi, pour que les fichiers n’apparaissent pas deux fois, et une recherche dans un seul dossier choisi affiche l’emplacement complet de chaque résultat. Les recherches multi-dossiers enregistrées sont nettoyées de la même façon au chargement.
- Linux：Les bibliothèques qu’Arke utilise pour le bus de session du bureau (zbus et zvariant) ont été mises à jour vers des versions corrigeant plusieurs problèmes de déni de service.

## 0.16.0 (2026-12-30)

### Nouveautés

- Les archives (zip, 7z, rar, tar et similaires) s'ouvrent comme des dossiers : un double-clic entre, sauf si un autre programme est le programme par défaut pour le type, et « Ouvrir comme un dossier » dans le menu entre toujours (#515)
- `arke.exe pack.zip` et les types qui s'ouvrent avec Arke entrent dans l'archive, et avec « Ouvrir les dossiers dans Arke » activé, aussi une archive qu'un autre programme ouvre comme dossier (#1063)
- Dans un zip, la vue Détails affiche aussi la taille compressée et le ratio de chaque fichier, et dans toute archive un cadenas marque ce qui demande le mot de passe (#515)
- Dans une archive, « Propriétés » affiche la taille compressée, la méthode et la somme de contrôle, et « Extraire » dans la barre d'outils et le menu extrait tout à côté de l'archive (#515)
- Un zip peut être modifié comme un dossier : coller dedans, déposer des fichiers dedans ou directement sur son icône, déplacer des éléments dehors, renommer, supprimer et créer de nouveaux dossiers, avec Ctrl+Z pour annuler. L'ancien zip n'est remplacé qu'une fois le nouveau complet (#515) (#1490)
- Les fichiers et dossiers peuvent être copiés sur les téléphones et autres appareils USB, et déplacés entre leurs dossiers ou depuis et vers le PC. Un original déplacé n’est supprimé qu’une fois sa copie complète.
- On peut renommer, supprimer et créer dossiers et fichiers sur les téléphones et autres appareils USB. La suppression y est définitive et demande confirmation ; les déplacements et renommages que l’appareil sait faire restent sur lui, sinon ils passent par le PC.
- Les téléphones et autres appareils en lecture seule, ou un stockage non modifiable, refusent copier, déplacer, supprimer, renommer et créer des dossiers avant de commencer. Les menus et les dépôts omettent ce que l’appareil n’autorise pas et disent pourquoi.
- L’espace libre est vérifié avant de copier sur un appareil quand il l’indique ; s’il se remplit ou qu’un fichier est trop court, le fichier partiel est supprimé et l’original déplacé reste. Un fichier sans date sur un appareil peut être remplacé selon sa taille.
- Paramètres › Menu contextuel dispose d’une page Personnaliser l’ordre du menu : choisissez le type de menu, faites glisser les lignes ou déplacez-les au clavier, masquez des éléments dans un bac, annulez ou réinitialisez, et gérez-y les commandes Windows épinglées et les programmes « Ouvrir avec ». Les dossiers de la barre latérale suivent le même ordre et les mêmes éléments masqués.
- Paramètres › Comptes cloud connecte Dropbox et Google Drive avec OAuth 2.0 PKCE (votre propre clé d’application/ID client et secret) et crée des liens de partage via leurs API officielles pour Copier le lien cloud. Seuls les chemins sous les racines locales sélectionnées utilisent l’API ; les comptes déconnectés, les racines non sélectionnées, les erreurs d’API et OneDrive utilisent la commande du shell Windows du fournisseur. Les secrets et jetons restent dans le gestionnaire de secrets du système, jamais dans settings.json.
- Les panneaux de plugins sont désormais modifiables : les fichiers annexes Lua et Wasm déclarent des champs texte et interrupteur ainsi que des boutons d’action, et un `panel_action` Lua (ou programme Wasm) met à jour le corps du panneau, les valeurs de champs renvoyées et les messages d’état/notification. Les valeurs sont enregistrées dans settings.json sous `plugin_panel_values` (pas dans le gestionnaire de secrets).
- Les recherches enregistrées peuvent désormais couvrir plusieurs dossiers choisis : sélectionnez Dossiers dans les options de recherche, ajoutez le dossier affiché ou d’autres, puis recherchez-les avec leurs sous-dossiers. Les résultats affichent les chemins complets ; les recherches enregistrées conservent leur liste de dossiers et se rouvrent depuis Favoris. Les recherches enregistrées existantes sont chargées sans changement.
- Dans « Paramètres › Navigation », il y a « Ouvrir les archives comme des dossiers » : les archives s'ouvrent dans Arke même si WinRAR, 7-Zip ou un autre programme est leur programme par défaut (#2069)

## 0.15.0 (2026-12-30)

### Nouveautés

- Le bouton de la barre des tâches affiche la progression des opérations de fichiers en cours (#895)
- La vue Colonnes comporte désormais une colonne pour chaque niveau du chemin, des lecteurs jusqu'au dossier actuel : faites défiler horizontalement pour voir les niveaux supérieurs, et cliquez, glissez ou déposez dans chacune d'elles (#247)
- Un serveur FTP peut être ajouté comme emplacement réseau : parcourir, copier des fichiers dans les deux sens, créer des dossiers, renommer et supprimer, avec des noms en UTF-8 ou GBK ; Arke demande avant d'envoyer le mot de passe et les fichiers sans chiffrement, se connecte avec un mot de passe saisi dans `ftp://utilisateur:motdepasse@hôte` pour la session seulement, et prend en charge les serveurs qui ne demandent pas de connexion ou répondent étrangement pour un élément absent (#1169)
- Le Treemap dessine désormais toute l'arborescence d'un coup, en imbriquant le contenu de chaque dossier dans sa tuile, et regroupe les plus petites tuiles de chaque niveau dans « Autres »

### Corrections

- La reconstruction de l'index de recherche s'arrête avant de prendre trop de mémoire de l'ordinateur : l'index actuel continue de servir et la reconstruction est retentée une heure plus tard
- Avec le service de recherche, « Rechercher sur cet ordinateur » continue d'enregistrer où il en était même lorsque le disque est occupé : au démarrage suivant, il rattrape depuis là les changements faits pendant qu'Arke était fermé, au lieu de repartir chaque fois du même ancien point (#1389)
- La recherche sur tout l'ordinateur fonctionne même lorsqu'un de ses lecteurs est illisible, comme une partition système protégée : les autres lecteurs sont indexés normalement et Arke ne recommence plus sans cesse, en monopolisant le processeur et les disques (#1499)
- Un dossier dans lequel des fichiers sont encore en cours de copie ou de déplacement ne peut pas être renommé avant la fin ; Arke le signale désormais, alors que le renommer laissait auparavant deux dossiers contenant chacun une partie des fichiers
- « Développer jusqu'au dossier ouvert » ouvre désormais aussi l'arborescence de la barre latérale sur les lecteurs réseau mappés listés sous Réseau (#1830)
- L'index de recherche de tout l'ordinateur ne se réenregistre plus toutes les quelques secondes sur un disque système occupé (environ 100 Go en 40 minutes) : les changements dans les dossiers qu'il laisse de côté sont ignorés, et le reste est intégré aux moments calmes (#2009)
- Avec « Rechercher sur cet ordinateur » activé, Arke n'occupe plus en permanence une partie d'un cœur de processeur quand rien ne se passe (#2006)
- Avec « Ignorer les dossiers de compilation » activé, les fichiers modifiés dans les dossiers bin et obj d'un projet .NET n'entrent plus dans l'index de tout l'ordinateur (#2007)
- Exclure un dossier de la recherche sur tout l'ordinateur, le réintégrer ou activer « Ignorer les dossiers de compilation » ne reconstruit plus tout l'index : seul ce dossier est retiré ou de nouveau listé, et la recherche ne renvoie plus d'éléments supprimés depuis le dernier enregistrement à la place d'autres
- La recherche sur tout l'ordinateur laisse désormais de côté par défaut ce que Windows et les programmes modifient sans cesse et que personne ne recherche : fichiers temporaires, caches et profils de navigateur sous AppData et ProgramData, ainsi que les dossiers Windows Prefetch, mises à jour, compatibilité, magasin de composants et conteneurs, et les dossiers propres à Arke pour ses paramètres, son journal et son cache. Les dossiers eux-mêmes restent trouvables, et les Paramètres les listent sous « Exclusions système par défaut », où chacun peut être réintégré (#2009)
- « Dossiers les plus mis à jour dans la dernière heure » dans les Paramètres liste les dossiers les plus actifs de chaque lecteur, ne bouge plus pendant la consultation (les nouveaux compteurs attendent « Afficher les dernières »), permet d'en cocher plusieurs et de les exclure d'un coup, garde à part ceux déjà exclus et omet ce que les exclusions système par défaut couvrent déjà
- La reconstruction de l'index de tout l'ordinateur en parcourant les dossiers ralentit d'elle-même lorsque le disque est occupé par autre chose, au lieu de le maintenir à 100 % (#1992)
- Désactiver « Ignorer les dossiers de compilation » ne reconstruit plus l'index de tout l'ordinateur quand le service de recherche l'a créé : seuls les dossiers de compilation sont de nouveau listés
- L'index de la recherche sur tout l'ordinateur enregistre les modifications qu'il suit en ajoutant seulement les nouvelles à son journal, au lieu de les réécrire toutes toutes les quelques minutes, ce qui écrit bien moins sur le disque ; un enregistrement interrompu par une coupure de courant conserve tout ce qui précède (#2009)
- L'index de la recherche sur tout l'ordinateur ne grossit plus avec les noms de fichiers supprimés depuis longtemps : lorsqu'il intègre les modifications, il retire les noms que plus rien n'utilise
- L'index de la recherche sur tout l'ordinateur garde les modifications depuis son enregistrement dans bien moins de mémoire et les recherche aussi vite que le reste ; les dossiers dont le contenu a changé sont toujours dimensionnés à partir de l'index au lieu d'être reparcourus (#2009)
- Lorsque l'index de la recherche sur tout l'ordinateur intègre ses modifications, il écrit le nouvel index au fur et à mesure au lieu d'en créer d'abord une seconde copie en mémoire ; la mémoire n'augmente donc plus à chaque fois de la taille de l'index
- L'index de la recherche sur tout l'ordinateur conserve désormais un fichier par lecteur : ajouter un lecteur n'indexe que celui-ci, un lecteur débranché un moment retrouve son index à son retour et les modifications sur un lecteur ne réécrivent plus l'index des autres. Un index enregistré par une version précédente est utilisé tel quel puis réparti la prochaine fois qu'il intègre ses modifications
- Supprimer un élément n'enregistre plus sans cesse la même suppression dans l'index de recherche, ce qui garde sa liste de changements plus petite
- Renommer ou déplacer un gros dossier ne fait plus relire celui-ci par la recherche sur tout l'ordinateur ni reconstruire l'index : ses fichiers apparaissent immédiatement au nouvel emplacement
- Les dossiers exclus de la recherche sur tout l'ordinateur pendant le démarrage de l'index sont désormais écartés tout de suite, au lieu de seulement après un redémarrage
- La recherche sur cet ordinateur n'indexe plus d'elle-même les lecteurs WebDAV (comme une bibliothèque SharePoint), ces lecteurs ne se déconnectent donc plus ; vous pouvez toujours en ajouter un à la recherche à la main (#1592)
- Arke rend davantage de mémoire lorsqu'il attend dans la zone de notification sans fenêtre ouverte et lorsque Windows manque de mémoire. Ce qu'affiche une fenêtre visible est conservé, et les fenêtres réduites rendent leur mémoire graphique jusqu'à leur restauration
- Lorsqu'il ne reste que l'icône de la zone de notification et qu'aucune copie n'est en cours, Arke libère la carte graphique quand vous êtes absent (verrouillé, écran éteint ou veille), rend la mémoire et les threads que le pilote graphique gardait pour elle, et la reprend à votre retour (#966)
- Rechercher dans les sous-dossiers d'un dossier parcourt chaque élément en dessous, quel qu'en soit le nombre, utilise bien moins de mémoire et la libère dès que vous quittez la recherche (#1912)
- Chaque fenêtre ouverte occupe moins de mémoire graphique, environ 16 Mo de moins pour une fenêtre de 2560×1600
- Lorsqu'on renomme vers un nom déjà utilisé, Arke se comporte comme l'Explorateur de fichiers : un fichier se voit proposer le prochain numéro libre, un dossier la fusion avec celui qui existe, et le renommage de plusieurs éléments saute les numéros déjà pris. Quand un renommage est refusé, le champ de renommage revient avec le nom saisi (#2150)
- Les champs de recherche et de filtre incluent désormais la syllabe coréenne encore en cours de composition, si bien que les résultats suivent chaque touche au lieu d'avoir une syllabe de retard
- Les résultats de recherche de « Ce PC » se mettent à jour tout seuls : les fichiers créés, supprimés, renommés ou déplacés pendant que les résultats sont ouverts apparaissent ou disparaissent sans actualisation, et la sélection ainsi que la position dans la liste restent en place (#2343)
- Dans la vue Colonnes, les dossiers parents restent visibles lorsqu'on entre dans un dossier, autant que la fenêtre peut en contenir, au lieu de défiler hors de la vue ; ils restent aussi à côté d'un dossier vide (#1836)
- « Ce PC » n'indique plus que l'index est en cours de construction une fois terminé, ni après avoir exclu un dossier de la recherche
- Sous Linux, la recherche de « Ce PC » trouve désormais les fichiers dans /home et les autres dossiers qui sont leur propre sous-volume btrfs, comme dans la disposition par défaut de CachyOS, Fedora et openSUSE (#2330)
- Sous Linux, la recherche de « Ce PC » couvre désormais aussi les disques fixes que la barre latérale n'affiche pas, comme un dossier `/home` sur sa propre partition ou un disque `/srv` ou `/var` distinct. Les instantanés, les partages, les disques amovibles et les dossiers propres au système sont exclus
- Lorsqu'on renomme un espace de travail enregistré, le bouton Enregistrer termine désormais le renommage : les onglets ouverts ne sont plus enregistrés comme un autre espace de travail et le nouveau nom n'est plus perdu. (#2051)
- En activant la recherche dans le contenu, les dossiers ne disparaissent plus avant que vous ayez tapé ce que vous cherchez, et la liste garde tous ses éléments jusque-là
- Choisir dans le menu Trier ou dans « Trier par » du menu contextuel la colonne selon laquelle la liste est déjà triée inverse désormais l'ordre, comme dans l'Explorateur de fichiers
- La recherche sur tout l'ordinateur ignore aussi les dossiers de fichiers temporaires là où les variables TEMP et TMP les ont déplacés (#2371)
- Lorsqu'un dossier contenant un dossier système caché est déplacé, l'ancien emplacement n'est plus exclu de la recherche : les modifications dans un dossier normal recréé là sont trouvées, et le contenu du dossier caché déplacé reste ignoré
- Trier une recherche de « Ce PC » par date ou taille passe désormais par tout ce qui correspondait : rechercher `.mp3` puis trier par date pouvait laisser de côté les fichiers les plus récents lorsque plus de 1 000 correspondaient. Une recherche avec uniquement des filtres replace aussi les fichiers des lecteurs réseau à leur place parmi les autres
- Sous Windows 10 1809 (LTSC 2019), la fenêtre peut de nouveau être redimensionnée par ses bords gauche, droit et inférieur ainsi que par ses coins, et pas seulement par le bord supérieur (#1868)
- Le Bureau, les Téléchargements et les autres dossiers utilisateur que vous avez déplacés vers un autre lecteur conservent leurs noms et icônes dans la liste, la barre de chemin et les titres des onglets (#1820)
- Le fichier journal ne contient plus les dossiers que vous ouvrez : les noms personnels dans les chemins sont masqués dès l'écriture (#2027)
- La Corbeille ouverte suit désormais les fichiers supprimés ou restaurés par l'Explorateur et d'autres programmes, sur tous les lecteurs, et Actualiser recharge la corbeille (#1881)
- En glissant des fichiers, appuyer ou relâcher Maj, Ctrl ou Ctrl+Maj change aussitôt la ligne déplacer, copier ou raccourci de la carte de glissement, sans déplacer la souris (#1474)
- Rouvrir un raccourci de dossier depuis l'extérieur d'Arke ramène désormais l'onglet qui affiche déjà sa cible au lieu d'ouvrir un nouvel onglet à chaque fois (#1891)
- Choisir une option dans une liste déroulante des paramètres au clavier ne ferme plus Arke lorsque ce choix fait se mettre à jour la page
- Avec deux écrans, les menus contextuels et les listes déroulantes s'ouvrent sur l'écran où vous avez cliqué, et non de temps en temps sur l'autre (#2180)
- Un double-clic sur la barre de titre envoyé par une macro ou un outil de souris maximise et restaure désormais la fenêtre, comme un vrai double-clic (#1754)
- L'ouverture de dossiers et de partages réseau et le déplacement ou le changement de fenêtres n'écrivent plus sur le disque à chaque fois : les onglets, la position des fenêtres, les dossiers récents et les partages réseau ouverts récemment sont conservés dans un fichier distinct à côté des paramètres et enregistrés uniquement lorsqu'ils changent, lorsque vous passez à un autre programme, fermez une fenêtre, quittez ou que le PC se met en veille ou s'arrête ; le fichier de paramètres n'est écrit que lorsqu'un paramètre change (#977)

## 0.14.1 (2026-12-22)

### Corrections

- Les dossiers que l'arborescence de la barre latérale ouvre pour suivre le dossier actuel restent désormais ouverts lorsque vous passez à un autre dossier, jusqu'à ce que vous les fermiez vous-même (#2192)
- La branche d'un lecteur réseau dans l'arborescence de la barre latérale reste ouverte après avoir quitté le lecteur (#2193)
- Les fichiers collés ou déposés depuis un autre ordinateur via un outil de partage du presse-papiers signalent désormais à l'outil leur arrivée, comme le fait l'Explorateur de fichiers, pour qu'il finisse de les envoyer ; Annuler arrête un collage qui attend encore l'outil (#1705)
- La fenêtre de candidats de la méthode de saisie s'affiche à côté du texte saisi dans chaque zone de texte, y compris la zone de renommage de la liste des fichiers, au lieu d'apparaître au mauvais endroit ou de ne pas s'afficher (#2140)
- Saisir du chinois avec une méthode de saisie dans une zone de texte, y compris la zone de recherche, ne se transforme plus en simples lettres : la méthode de saisie reste active tant que la zone a le focus clavier (D#2075)
- À la fermeture d'une fenêtre, ses graphismes, les gestes du pavé tactile et la prise en charge des lecteurs d'écran sont libérés tant que la fenêtre existe encore, dans l'ordre attendu par Windows ; c'est probablement ce qui laissait parfois Arke ne plus répondre après la fermeture de sa dernière fenêtre, et si cela se reproduit, le journal indique à quelle étape il s'est arrêté (#1409)
- Si une mise à jour échoue en cours de route, par exemple lorsqu'un logiciel de sécurité supprime la nouvelle version, le fichier programme d'Arke ne disparaît plus, ce qui faisait répondre à l'Explorateur « Classe non enregistrée » pour chaque dossier (#2169)
- Après la fermeture des fenêtres d'Arke, les fichiers copiés dans Arke ne bloquent plus les autres programmes sur le presse-papiers, ce qui pouvait empêcher de copier des fichiers depuis une session Bureau à distance (#1888)

## 0.14.0 (2026-12-21)

### Nouveautés

- Dans l’affichage Icônes, un raccourci vers une image ou une vidéo affiche la vignette de sa cible avec la flèche de raccourci, comme dans l’Explorateur de fichiers (#1660)
- Un dossier partagé peut être ajouté comme emplacement réseau sans lettre de lecteur : choisissez « Aucune » pour la lettre ; il apparaît sous Réseau avec son nom et reste après un redémarrage (#1291)
- Paramètres › Navigation › Affichage par défaut comporte un curseur pour la taille d’ouverture des icônes et, avec Photos, pour la taille des images, dans les dossiers sans taille propre (#1287, #1737)
- Un double-clic sur un onglet peut le fermer : activez-le dans Paramètres › Onglets et fenêtres › Onglets. Les onglets épinglés ne se ferment jamais ainsi (#471)

### Corrections

- Ouvrir \\tsclient dans une session Bureau à distance affiche les lecteurs redirigés depuis votre propre ordinateur au lieu d’échouer avec « L’adresse réseau n’est pas valide » (#1804)
- Un onglet sur un lecteur ou un partage réseau affiche l’icône du lecteur au lieu d’un dossier, tout comme les emplacements récents de la barre d’adresse et les menus Précédent et Suivant
- Lorsqu’on compresse des fichiers de même nom avec des extensions différentes, comme `trip.docx` et `trip.pdf`, le zip porte leur nom plutôt que celui de leur dossier
- Lorsqu’une boîte de dialogue est ouverte sur un volet (noms déjà utilisés, confirmation), les touches du volet comme Ctrl+L, F5 ou Ctrl+V n’atteignent plus le volet derrière elle
- Un lien symbolique vers un fichier affiche l’icône ou la vignette de sa cible avec la flèche de raccourci, au lieu d’une page blanche (#1854)
- Sous Windows 11, « Modifier… » dans Propriétés liste à nouveau les applications au lieu de renvoyer seulement vers Paramètres (#1865)
- Sous Windows 10, le choix d’une application pour ouvrir un fichier propose « Toujours utiliser cette application » (#1004), et « Modifier… » dans Propriétés liste les applications au lieu de renvoyer vers Paramètres (#1019)
- Une mise à jour ne recrée plus un raccourci du bureau ou du menu Démarrer que vous avez supprimé ou déplacé (#1712)
- Les onglets affichent l’icône personnalisée d’un dossier, comme les favoris de la barre latérale (#1176)
- Copier un fichier de 256 Mo ou plus vers un lecteur redirigé par Bureau à distance fonctionne au lieu d’échouer avec « Le paramètre est incorrect » (#1804)
- La flèche de raccourci est la même sur chaque élément : sur la vignette d’une image et sur les liens symboliques, c’est désormais aussi la flèche bleue de Windows, comme sur les raccourcis voisins
- Sur un Windows sans son composant PDF, l’aperçu PDF le dit au lieu d’affirmer que le fichier est peut-être protégé ou endommagé, et les vignettes PDF cessent de le demander (#1729)
- Un dossier épinglé à Accès rapide depuis « Plus d’options » apparaît aussitôt dans la barre latérale, sans réactiver la fenêtre (#1735)
- Dans la liste d’historique de la barre d’adresse, un long chemin montre désormais les derniers dossiers et omet le milieu, pour distinguer les emplacements qui commencent pareil ; le chemin complet est dans l’infobulle (#1724)
- Les éléments sélectionnés ressortent davantage dans le thème sombre (#1308)
- Passer un dossier en Photos ou Icônes utilise la taille par défaut de Paramètres › Navigation, sauf si le dossier a sa propre taille (#1737)
- Le rapport de problème masque aussi les noms dans un second chemin sur la même ligne du journal (#1646)
- Ouvrir Accueil dans un côté d’un onglet divisé n’occupe que ce côté, et le dossier de l’autre côté reste visible (#1031)
- Dans un onglet divisé, Accueil dans la barre latérale s’ouvre du côté où vous êtes, même si l’autre côté affiche déjà Accueil (#1031)
- Fermer une division créée en glissant un onglet sur un autre rend les deux onglets, chacun avec son épinglage et son nom ; une division créée avec le bouton ne garde toujours que le côté utilisé (#1300)
- Ouvrir Accueil depuis un onglet épinglé lui donne son propre onglet, comme pour un dossier, et l’onglet épinglé continue d’afficher son dossier (#1558)
- L’indication de la barre d’état pour « Afficher les éléments masqués » nomme la touche que vous avez attribuée à « Afficher les éléments masqués » et l’omet lorsque vous l’avez effacée (#1778)
- Avec « Développer jusqu'au dossier ouvert » activé, l’arborescence sous Ce PC s’ouvre désormais jusqu’au dossier actuel même s’il est aussi un favori, et le favori reste la ligne marquée (#1486)
- Supprimer ou déplacer un gros dossier est plus rapide : sa taille n’est plus recalculée sans cesse pendant qu’il se vide
- Un dossier ouvert depuis le menu Démarrer passe au premier plan ; le menu Démarrer ne reste plus ouvert par-dessus Arke (#1824)
- Maintenir la barre d’espace n’ouvre et ne ferme plus l’Aperçu rapide sans cesse : seul l’appui lui-même le déclenche (#1801)
- En vue divisée, Ctrl+molette et le pincement au-dessus de la partie de l’Aperçu rapide qui recouvre l’autre côté zooment désormais l’aperçu, et non la liste de fichiers de l’autre côté derrière (#1802)
- Les dossiers contenant des dizaines de milliers d’éléments s’ouvrent plus vite
- Les fichiers glissés depuis un programme qui les liste comme fichiers mais nie les avoir, comme WinSCP, sont désormais déposés dans le dossier au lieu que le glisser soit refusé (#699)
- Dans Paramètres, une liste déroulante courte affiche tous ses choix d’un coup au lieu de cacher le dernier derrière un défilement
- Appuyer sur Entrée sur une ligne grisée du menu contextuel garde le menu ouvert au lieu de le fermer, comme le fait un clic (#1431)

## 0.13.2 (2026-12-18)

### Corrections

- « Signaler un problème » ouvre désormais les issues GitHub propres à Arke+, et les liens de retour, les métadonnées des paquets et l'invite d'administrateur pointent vers ce fork.
- Linux : l'installateur télécharge les versions d'Arke+ et indique que `--package` n'est pas disponible car Arke+ n'a pas encore de dépôt de paquets.
- Linux : dans Paramètres › Mises à jour, un paquet installé depuis un fichier de version explique désormais qu'Arke+ n'a pas encore de dépôt de paquets et renvoie vers la page des versions.

## 0.13.1 (2026-12-17)

### Corrections

- Avec le volet d’aperçu ouvert, les flèches haut et bas dans l’Aperçu rapide sur les icônes se déplacent selon les lignes visibles, et non selon la disposition plus large sans le volet (#1483)
- Si le programme d’installation ARM64 est lancé sur un PC x64, il indique quel programme d’installation télécharger à la place, au lieu d’annoncer que Windows n’est pas pris en charge (#1507)
- Quand des noms sont déjà pris, appuyer sur Tout remplacer, Conserver les deux ou Tout ignorer place le focus clavier sur Continuer, si bien qu’Entrée lance la copie au lieu de choisir de nouveau
- Avec un menu contextuel ouvert, Suppr et Maj+Suppr ne suppriment plus les fichiers sélectionnés, comme dans l’Explorateur de fichiers ; Supprimer dans le menu lui-même (D ou son bouton) fonctionne toujours (#845)
- Lancer Arke sur un lecteur depuis un script PowerShell (`Start-Process arke '"D:\"'`) ouvre le lecteur au lieu d’une page d’erreur
- « Envoyer vers » copie désormais toujours, comme dans l’Explorateur de fichiers : les fichiers envoyés vers un raccourci de dossier sur le même lecteur ou partage réseau y étaient déplacés
- Désactiver « Affichage » dans les paramètres du menu contextuel masque désormais aussi « Trier par » dans le menu contextuel du dossier (#1372)
- Un disque USB branché pendant qu’Arke tourne affiche désormais ses vignettes sans redémarrer Arke (#1380)
- Lors de la suppression de fichiers trop volumineux pour la Corbeille sur des lecteurs comme Google Drive, Arke demande désormais s’il faut les supprimer définitivement, comme l’Explorateur de fichiers, au lieu de s’arrêter sur « Une erreur inconnue s’est produite » (#1132)
- Dans l’affichage Photos, les vignettes ne disparaissent plus et ne restent plus vides après un défilement (#1638)
- Après la suppression de plusieurs éléments, celui juste après est sélectionné, et non un élément plus bas dans la liste (#1587)
- Un gros fichier glissé depuis un programme d’archives arrive entier sur un autre lecteur : Arke attend que le programme ait fini de l’extraire au lieu de déplacer ce qui est déjà là (#1656)
- Ouvrir une fenêtre au moment où Arke se met à jour en arrière-plan ne vous fait plus attendre quelques secondes
- Un onglet épinglé de la barre d’onglets affiche désormais son nom entier tant qu’il y a de la place, avec l’épingle juste à côté, au lieu de couper les noms à une largeur fixe (#1513)
- Ouvrir un dossier depuis l’accueil, comme le lecteur C:, ne sélectionne plus le dossier utilisateur qu’il contient (#1506)
- Cliquer sur Annuler ou Fermer dans la notification en bas à droite ne clique plus aussi sur la barre de défilement ou la liste en dessous
- Une très longue ligne dans l’aperçu texte d’un fichier UTF-16 n’est plus coupée au milieu d’un emoji, ce qui affichait un caractère de remplacement (#1573)
- Une adresse web saisie ou collée dans la barre d’adresse s’ouvre dans votre navigateur par défaut, au lieu d’une erreur sur un élément de ce nom. Les adresses d’un serveur WebDAV enregistré s’ouvrent toujours dans Arke ; saisissez une nouvelle adresse avec davs:// (#1627)
- Ctrl+Entrée avec plusieurs dossiers sélectionnés ouvre chacun dans un nouvel onglet, jusqu’à huit à la fois, au lieu d’un seul
- Coller un dossier dans lui-même ou dans un dossier qu’il contient est refusé avant tout déplacement ou toute copie, et Arke en indique la raison
- Après l’ouverture d’un espace de travail enregistré, un seul Ctrl+Maj+T restaure tous les onglets qu’il a remplacés, quel que soit leur nombre
- Ctrl+Z et Ctrl+Y annulent et rétablissent aussi les opérations sur les fichiers depuis l’accueil, la page Corbeille et la barre latérale
- Le menu contextuel ne se ferme plus tout seul lorsqu’une extension de menu d’un programme prend brièvement le focus (#1707)
- Les dossiers cloud contenant des fichiers en ligne uniquement affichent désormais la marque du cloud, comme dans l’Explorateur de fichiers, au lieu de la coche d’un dossier entièrement sur ce PC
- Alt+Entrée n’ouvre plus de fenêtre Propriétés pour les éléments d’un serveur SFTP ou WebDAV, qui parcourait les dossiers et téléchargeait les images sur place ; le menu ne le proposait jamais
- Ctrl+N dans un dossier d’un serveur SFTP ou WebDAV ouvre une nouvelle fenêtre comme le fait le menu pour un dossier de serveur, sans essayer d’y ouvrir ce dossier
- Avec deux volets sur le même dossier d’un serveur SFTP ou WebDAV, une modification faite dans un volet s’affiche désormais aussi dans l’autre
- Sous Linux, l’icône d’Arke apparaît dans le dock juste après l’installation avec `install.sh` (#1704)
- Sous Linux, un lien symbolique vers un dossier est affiché, trié et ouvert comme un dossier (#1703)
- Le raccourci pour rechercher sur ce PC depuis n’importe quel programme peut désormais être enregistré avec Alt et Maj plus une touche de ponctuation, comme Alt+Maj+. (#1688)
- Un nom qui commence par un tiret et est tronqué dans une colonne étroite garde son tiret, au lieu d’afficher seulement les points de suspension (#1345)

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
- Les toasts d'un volet passent désormais au-dessus des notes de bienvenue et de mise à jour au lieu de dessous, et les notes s'empilent dans un même coin. « Rechercher les doublons » signale les fichiers de toute taille non vide (y compris une note répétée de 52 octets) et lit aux lecteurs d'écran ce qui est ignoré. La ligne du volet garde « Nouveau dossier » quand une sélection est active, un onglet fractionné garde le volet recherché encadré, et les boutons de menu japonais ont la place pour leurs libellés ; « Étiquette », « Extensions » et « Copier le lien cloud » n'affichent plus de touches d'accès numériques. Le bouton « Personnaliser » de la page de bienvenue fonctionne avec Développer/Réduire d'UI Automation, les interrupteurs de lecteurs dans Paramètres › Recherche sont grisés tant que la recherche du PC est désactivée, et `arke.exe --api` lit une requête canalisée sans `-`. La capacité d'un lecteur est lue avec sa ligne par les lecteurs d'écran (l'infobulle qui couvrait le « + » de Réseau est supprimée), et la barre d'état pour lecteurs d'écran reste dans la fenêtre.

## 0.12.3 (2026-12-10)

La version Arke 0.12.3 dont ce fork est parti. Les notes complètes sont dans l’[historique upstream](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
