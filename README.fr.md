<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Logo d'Arke"></p>

<h1 align="center">Arke+</h1>

<p align="center"><b>Un explorateur de fichiers pour Windows qui ne se fige jamais.</b><br>
Rendu par GPU, écrit en Rust, un seul petit exe.</p>

<p align="center">
  <a href="https://github.com/ametya/Arke/releases"><img src="https://img.shields.io/github/v/release/ametya/Arke?label=version&color=c2410c" alt="Dernière version"></a>
  <a href="https://github.com/ametya/Arke/stargazers"><img src="https://img.shields.io/github/stars/ametya/Arke?style=flat&label=stars&color=c2410c" alt="Étoiles GitHub"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 et 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <b>Français</b> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Arke affichant un dossier avec le volet d'aperçu et son menu contextuel">
</picture>

<div align="center">

### Télécharger

| | x64 | ARM64 |
| --- | --- | --- |
| **Installateur** | [arke-setup.exe](https://github.com/ametya/Arke/releases/latest/download/arke-setup.exe) | [arke-arm64-setup.exe](https://github.com/ametya/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **Portable** | [arke.exe](https://github.com/ametya/Arke/releases/latest/download/arke.exe) | [arke-arm64.exe](https://github.com/ametya/Arke/releases/latest/download/arke-arm64.exe) |

[Toutes les versions](https://github.com/ametya/Arke/releases)

</div>

> [!IMPORTANT]
> Les versions d’Arke+ sont publiées dans [ametya/Arke Releases](https://github.com/ametya/Arke/releases). L’Arke upstream est dans [Koimsurai/Arke](https://github.com/Koimsurai/Arke). Les sites de téléchargement tiers n’appartiennent à aucun des deux projets ; `arke-explorer.com` et `github.com/arke-file-explorer` diffusent des logiciels malveillants. Vérifiez le SHA-256 sur la page de la version. Les noms de l’exe et du dossier de données restent Arke pour la compatibilité.

## Fork Arke+

**Arke+** est un fork indépendant et modifié d’[Arke](https://github.com/Koimsurai/Arke) avec l’organisation de fichiers, la visualisation du disque, la détection du cloud et des extensions, tout en conservant la réactivité de l’application d’origine. Le reste de ce README décrit le gestionnaire de fichiers commun ; l’état complet du fork est dans [docs/fork-status.md](docs/fork-status.md) (en anglais).

Les archives peuvent aussi être ouvertes comme des dossiers, modifiées comme des dossiers pour les zip et extraites depuis la barre d'outils ou le menu.

Les téléphones et autres appareils USB peuvent être modifiés dans la limite de ce que permettent chaque appareil et stockage : copier, déplacer, renommer, supprimer et créer dossiers et fichiers. Les stockages en lecture seule refusent les modifications d’avance, la suppression est définitive et demande confirmation, l’espace libre est vérifié quand l’appareil l’indique, les écritures incomplètes sont nettoyées et un original déplacé ne part qu’une fois sa copie complète.

Paramètres › Menu contextuel › Personnaliser l’ordre du menu est une page à part : changez de type de menu, réorganisez les lignes par glisser-déposer ou au clavier, masquez des éléments dans un bac, annulez ou réinitialisez, et gérez les commandes Windows épinglées et les programmes « Ouvrir avec ». Les dossiers de la barre latérale suivent le même ordre et les mêmes éléments masqués.

Paramètres › Comptes cloud connecte Dropbox ou Google Drive avec OAuth 2.0 PKCE et vos propres identifiants d’application, pour que Copier le lien cloud crée des liens de partage via leurs API officielles pour les chemins sous les dossiers locaux sélectionnés. Les comptes déconnectés, les racines non sélectionnées et les erreurs d’API utilisent la commande Copier le lien Windows du fournisseur ; OneDrive reste sur l’extension du shell. Les secrets et jetons restent dans le gestionnaire de secrets du système, jamais dans settings.json. Configuration : docs/cloud.md.

Les recherches enregistrées peuvent désormais couvrir plusieurs dossiers choisis : sélectionnez Dossiers dans les options de recherche, ajoutez le dossier affiché ou d’autres, puis recherchez-les avec leurs sous-dossiers. La recherche est enregistrée avec sa liste de dossiers et rouverte depuis Favoris avec les chemins complets.

- **Recherche et organisation :** recherche de doublons en trois étapes (taille → 64 premiers Kio → SHA-256), étiquettes de sept couleurs avec dossiers intelligents et recherches enregistrées pour « Ce PC », un dossier ou plusieurs dossiers choisis et leurs sous-dossiers, avec un nom personnalisé.
- **Visualisation du disque :** barres de taille dans Détails et un Treemap avec exploration depuis le menu contextuel qui affiche toute l’arborescence en tuiles proportionnelles imbriquées.
- **Extensions et cloud :** plugins Lua 5.4 et `.wasm` (avec `wasmi` intégré, aucun runtime externe) et panneaux avec texte, champs texte/interrupteur modifiables et boutons d’action (valeurs dans settings.json, pas dans le gestionnaire de secrets) ; détection de Google Drive monté (`My Drive` / `Shared drives`) et Dropbox (`info.json`).
- **Performances et upstream :** construction des lignes de 100 000 éléments améliorée de 0,15 ms à 0,14 ms, sans changer la cadence ; inclut les améliorations upstream `main` comme l’aperçu Linux, les vignettes et l’indexation HDD plus rapides.

Limites : le Treemap n’imbrique que jusqu’aux tuiles assez grandes pour afficher leurs enfants et regroupe les plus petites tuiles de chaque niveau dans « Autres » ; les panneaux de plugins n’offrent que texte, champs texte/interrupteur modifiables et boutons d’action, pas de mises en page, contrôles, pages de paramètres, sections de barre latérale ou tâches de démarrage arbitraires ; les API cloud se limitent à la création de liens de partage (identifiants d’application personnels, dossiers locaux sélectionnés ; sinon commande du shell), OneDrive reste sur l’extension du shell ; les binaires Windows n’ont pas encore de signature Authenticode.

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,2 s</h3>20 000 fichiers vers la Corbeille<br><sub>Explorateur de fichiers : 47 s</sub></td>
    <td align="center" width="25%"><h3>0,7 s</h3>pour ouvrir un dossier de 100 000 fichiers<br><sub>Explorateur de fichiers : 2–3 s</sub></td>
    <td align="center" width="25%"><h3>10 s</h3>pour indexer un disque de 4 millions de fichiers<br><sub>Everything : 21 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>télémétrie, compte<br>ou publicité<br><sub>gratuit et open source</sub></td>
  </tr>
</table>

## Pourquoi Arke+

- **Il reste réactif.** L'affichage des listes, le tri, les miniatures, la recherche et les opérations
  sur les fichiers s'exécutent tous hors du thread de l'interface. Un partage réseau hors ligne ou un
  dossier de 100 000 fichiers ne vous empêche ni de faire défiler, ni de saisir du texte, ni de changer
  d'onglet.
- **Il trouve tout, instantanément.** Arke tient à jour un index des noms de fichiers de vos lecteurs
  locaux, à jour dès que vous l'ouvrez.
- **Il est conçu pour travailler dans de nombreux dossiers à la fois.** Des onglets dans une barre
  latérale verticale, des espaces de travail, et deux volets qui naviguent de façon synchronisée ou
  comparent leur contenu.
- **Il respecte votre système.** Rien ne change dans Windows tant que vous ne le demandez pas
  ([ce qui peut changer et comment l'annuler](docs/system-changes.md), en anglais). Les extensions de
  shell d'autres programmes s'exécutent dans un processus séparé : une extension défectueuse ne peut
  donc pas faire tomber Arke.

Si Arke vous est utile, une ⭐ sur GitHub aide d'autres personnes à le trouver.

## Fonctionnalités

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Le bouton Supprimer de la barre d'outils est glissé dans la corbeille de l'éditeur de disposition"></picture><br><b>Éditeur de disposition</b><br>Faites glisser les boutons de la barre d'outils et les sections de la barre latérale directement dans la fenêtre, et masquez ce que vous n'utilisez pas.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Défilement dans l'affichage Photos, avec les mois et les années à côté"></picture><br><b>Affichage Photos</b><br>Les images gardent leur propre format, aucune n'est recadrée, avec les mois et les années à côté.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="Un onglet divisé en deux volets, détails à gauche et icônes à droite"></picture><br><b>Affichage divisé</b><br>Deux volets dans un onglet qui naviguent de façon synchronisée ou comparent leur contenu.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="L'aperçu rapide affichant un fichier Markdown"></picture><br><b>Aperçu rapide</b><br>La barre d'espace affiche un aperçu des images, des fichiers raw d'appareils photo, des PDF, des fichiers Office, du Markdown, du code, des archives, des vidéos et de l'audio.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Le menu contextuel d'Arke"></picture><br><b>Un menu contextuel rapide</b><br>Celui d'Arke, avec le menu Windows complet à un clic.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Paramètres du thème et de la couleur d'accentuation, clair et sombre"></picture><br><b>Vos couleurs</b><br>Thèmes clair, sombre et gris foncé, couleurs d'accentuation, et une teinte ou une image d'arrière-plan.</td>
  </tr>
</table>

- **Recherche** : pendant la saisie, dans un dossier ou sur tout l'ordinateur, avec des filtres de
  type, de taille et de date, et aussi dans les fichiers ([syntaxe de recherche](docs/search.md), en
  anglais).
- **Fichiers** : une file d'attente que vous pouvez suspendre, annuler et rétablir, le renommage par
  lots, et une étagère pour rassembler des fichiers.
- **Emplacements** : des partages réseau qui échouent vite quand ils sont hors ligne, l'état de
  OneDrive, les téléphones, SFTP, WebDAV et FTP (expérimental), et les archives zip, 7z, tar et RAR.
- **Windows** : ouvre si vous le voulez les dossiers à la place de l'Explorateur de fichiers, et les
  scripts et lanceurs peuvent dialoguer avec Arke ([intégration](docs/integration.md), en anglais).
- **Clavier et lecteurs d'écran** : tout est accessible au clavier, chaque raccourci peut être modifié
  ([guide du clavier](docs/keyboard.md), en anglais), et Arke fonctionne avec les lecteurs d'écran
  (vérifié avec NVDA).

[Toutes les fonctionnalités](docs/features.md) (en anglais) · [Journal des modifications](CHANGELOG.md)

## Performances

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke ouvrant un dossier de 100 000 fichiers, le faisant défiler, le retriant et le filtrant en même temps, puis signalant un serveur hors ligne en moins d'une seconde pendant que la navigation continue (temps réel)"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/search-compare.gif" alt="Recherche d'un fichier sur tout C: dans l'Explorateur de fichiers, Files et Arke (vitesse 3× ; le chronomètre affiche des secondes réelles)"><br>Trouver un fichier sur C: dans l'Explorateur de fichiers, Files et Arke</td>
    <td width="50%" valign="top"><img src=".github/assets/delete-compare.gif" alt="Envoi du même dossier de 20 000 fichiers (2,48 Go) dans la Corbeille : Arke en 0,2 s, l'Explorateur de fichiers en 47,3 s, puis restauration depuis la Corbeille (vitesse 5× ; les chronomètres affichent des secondes réelles)"><br>20 000 fichiers vers la Corbeille dans Arke et dans l'Explorateur de fichiers</td>
  </tr>
</table>

| | Arke | Pour comparaison |
| --- | --- | --- |
| Construire l'index de tout le disque à partir de zéro (environ 4 millions de fichiers) | environ 10 s, environ 130 Mo de mémoire ensuite | Everything 1.4.1 : 21 s, environ 400 Mo |
| Trouver un fichier n'importe où sur C: | les résultats apparaissent pendant la saisie | Files 4.3 : environ 26 s · Explorateur de fichiers : aucun résultat après 30 s* |
| Ouvrir un dossier de 100 000 fichiers | environ 0,7 s, 128 Mo | File Pilot 0.8.5 : 1,0–1,4 s, 563 Mo · Explorateur de fichiers : 2–3 s |
| Envoyer 20 000 fichiers (2,48 Go) dans la Corbeille | 0,2 s | Explorateur de fichiers : 47,3 s |

\* En dehors des dossiers indexés par la Recherche Windows ; dans ceux-ci, l'Explorateur de fichiers
est bien plus rapide.
[Comment cela a été mesuré](docs/benchmarks.md) (en anglais)

## Installation

Les deux téléchargements sont le même Arke+, avec les mêmes fonctionnalités et mises à jour :

- **Installateur** : ajoute Arke au menu Démarrer et à Paramètres › Applications, pour votre compte
  sans approbation d'administrateur, ou pour tous les utilisateurs.
- **Portable** : un seul exe qui s'exécute depuis n'importe quel dossier. Paramètres › À propos et
  mises à jour › **Supprimer Arke de ce PC** le supprime.

Le paquet `arke` de Scoop installe l’Arke upstream, pas Arke+. Pour Arke+, utilisez les téléchargements ci-dessus.

Arke+ consulte GitHub environ une fois par heure pour savoir s'il existe une nouvelle version et
n'installe que des fichiers signés avec sa propre clé. Les exe n'ont pas de signature de code pour
Windows : SmartScreen peut donc demander une confirmation la première fois.

## FAQ

<details>
<summary><b>L'AGPL me concerne-t-elle si je l'utilise simplement, à la maison ou au travail ?</b></summary>

Non. La licence n'ajoute des obligations que si vous distribuez un Arke modifié (ou le proposez via un
réseau) ; l'utiliser, y compris dans une entreprise, n'en entraîne aucune.

</details>

<details>
<summary><b>Qu'est-ce que cela change sur mon système, et comment le supprimer ?</b></summary>

Rien, sauf si vous le demandez. Le programme d'installation, le service de recherche optionnel et le
paramètre facultatif « Ouvrir les dossiers dans Arke » écrivent dans le registre, et chacun est annulé
quand vous le supprimez ou le désactivez.
[What Arke changes on your system](docs/system-changes.md) (en anglais) liste chaque clé et chaque
fichier. Paramètres › À propos et mises à jour › **Supprimer Arke de ce PC** supprime tout.

</details>

<details>
<summary><b>Pourquoi SmartScreen ou mon antivirus m'avertit-il ?</b></summary>

Les exe n'ont pas de signature de code, et un nouvel exe non signé n'a aucune réputation auprès de
SmartScreen. Chaque version est accompagnée de sommes de contrôle SHA-256 et d'une analyse VirusTotal,
`gh attestation verify arke-<version>.exe -R ametya/Arke` confirme qu'un exe a été compilé par le
workflow de publication de ce dépôt, et vous pouvez aussi le compiler vous-même depuis les sources.

Certains antivirus bloquent chaque nouvelle version jusqu'à ce que vous l'autorisiez. S'il bloque la
nouvelle version après une mise à jour, Arke remet en place la version que vous aviez et vous le
signale ; autorisez `arke.exe` et relancez la mise à jour.

</details>

<details>
<summary><b>Y aura-t-il une version pour Linux ou macOS ?</b></summary>

Pas encore. `crates/core` est en grande partie indépendant de la plateforme, mais les parties qui
rendent Arke rapide sous Windows (l'index MFT, l'intégration au shell) sont propres à Windows. Dites-moi
dans un ticket ce dont vous auriez besoin.

</details>

## Ce qu'Arke ne fera pas

Ces demandes reviennent souvent et sont tranchées ; [les raisons et ce qu'il faut utiliser à la
place](docs/what-arke-wont-do.md) (en anglais).

- **Des plugins qui s'exécutent dans Arke.** Les autres programmes travaillent avec lui via l'
  [API d'intégration](docs/integration.md).
- **Injecter du code dans d'autres programmes**, par exemple pour remplacer leurs boîtes de dialogue
  Ouvrir et Enregistrer.
- **S'exécuter seul en tant qu'administrateur.** Seule l'opération qui en a besoin le demande.
- **Une prise en charge spéciale pour un seul programme.**
- **Un accès réseau que vous n'avez pas demandé**, ou de la télémétrie.
- **Un navigateur web** dans Arke.
- **Un paramètre pour chaque préférence**, ou **tout ce qui ralentit Arke**.
- **Les pull requests**, jusque vers la 1.0.

## Retours

**Paramètres › À propos et mises à jour › Signaler un problème** renseigne un ticket avec vos
versions, les principaux paramètres et les dernières lignes du journal, sans vos noms de compte,
d'ordinateur, de serveur et de fichiers. Si Arke ne démarre pas, le journal se trouve dans
`%LOCALAPPDATA%\Arke\arke.log`. Les idées et les corrections de formulation sont aussi les bienvenues
sous forme de [tickets](https://github.com/ametya/Arke/issues).

## Compiler depuis les sources

Il vous faut Windows 10 ou 11, les outils de build MSVC et rustup.

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
```

[CONTRIBUTING.md](CONTRIBUTING.md) décrit les conventions et le processus de publication,
[docs/architecture.md](docs/architecture.md) l'organisation du code (tous deux en anglais).

## Politique de signature du code

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (signature de code gratuite fournie par SignPath.io,
certificat délivré par la SignPath Foundation). Commits, relecture et approbation :
[Koimsurai](https://github.com/Koimsurai). Seuls les exe compilés par le workflow de publication de ce
dépôt sur GitHub Actions à partir d'un commit étiqueté sont signés, et chaque version est approuvée à
la main avant d'être signée.

## Confidentialité

Arke ne collecte ni n'envoie aucune donnée vous concernant ou concernant vos fichiers. Il ne se
connecte à Internet que pour consulter GitHub à la recherche d'une nouvelle version (désactivable),
pour en télécharger une, et pour atteindre les emplacements réseau que vous ouvrez vous-même
([détails](docs/system-changes.md#network-access), en anglais).

## Remerciements

Arke est construit sur [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), le
framework d'interface de l'éditeur Zed. La syntaxe de recherche suit
[Everything](https://www.voidtools.com/), l'apparence doit beaucoup à l'application
[Files](https://files.community/), et la barre latérale d'onglets est un clin d'œil au navigateur Arc.
Merci à la communauté [LINUX DO](https://linux.do).

Arke a été présenté dans la [lettre technique hebdomadaire n° 420 de Ruan Yifeng](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)
et figure dans [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) et sur
[AlternativeTo](https://alternativeto.net/software/arke/about/).

Le nom vient de la mythologie grecque : Arke est la sœur jumelle d'Iris, toutes deux messagères ailées.

## Licence

[AGPL-3.0](LICENSE). Les mentions relatives aux tiers sont dans
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), les textes des licences des dépendances dans
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
