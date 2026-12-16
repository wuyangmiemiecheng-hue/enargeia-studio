<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="../../docs/i18n/README.zh-CN.md">简体中文</a> · <a href="../../docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="../../docs/i18n/README.ja.md">日本語</a> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <a href="../../docs/i18n/README.es.md">Español</a> · <b>Français</b> · <a href="../../docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="../../docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Avec votre compte Codex, partez d’une image de référence pour créer une scène 3D modifiable dans Blender. Parcourez la scène, sélectionnez l’objet à retoucher et vérifiez le mouvement de caméra en affichant sa vue à côté d’une vue libre.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Versions pour Windows</b></a> · <a href="../../docs/quickstart.md">Guide de configuration</a> · <a href="../../docs/architecture.md">Architecture</a> · <a href="../../docs/benchmarks/README.md">Mesures de performances</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Animation de démarrage d’Enargeia"></a><br><sub>Aperçu généré à partir du HTML et du CSS de l’écran de démarrage portant le nouveau nom · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">Télécharger le MP4</a></sub></p>

## Pourquoi Enargeia ?

Dans la rhétorique grecque antique, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) désignait une description si vivante que l’auditeur croyait voir la scène. « La caméra frôle le bord de l’îlot de cuisine et dévoile une rangée de portes en noyer. » Dans Enargeia, associez cette phrase à une image de référence, construisez la scène et essayez ce mouvement.

## De l’image de référence au rendu

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · Vérifiez le mouvement de caméra · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　Ébauchez les volumes de la pièce**<br>
Partez d’une copie du projet ou d’un projet vide. Joignez une référence et précisez les proportions à respecter. Vérifiez l’échelle et la profondeur dans la scène. Une seule photo laisse des incertitudes sur les surfaces cachées.

**02　Retouchez un seul objet**<br>
Sélectionnez une porte de placard, joignez la vue actuelle et demandez une teinte noyer plus foncée. Vérifiez la cible et les modifications proposées avant de les appliquer. Vous pouvez reprendre le même fil après avoir redémarré l’application.

> Donne uniquement à la porte de placard sélectionnée une teinte noyer plus foncée. Conserve la rugosité, les autres matériaux et la caméra tels quels.

**03　Vérifiez le mouvement de caméra**<br>
Définissez la position et l’orientation de la caméra au début et à la fin du plan, ou décrivez le mouvement. Réglez la focale avec le curseur et parcourez la chronologie pour comparer le cadrage à la scène. Smooth suit le temps réel. Inspect frames attend l’affichage de chaque image.

**04　Exportez le plan**<br>
Vérifiez les images de test avant de placer un instantané de la scène dans la file de rendu. Exportez une séquence PNG ou une vidéo H.264 sans piste audio au format MP4 ou MOV. Les retouches ultérieures de la scène ne modifient pas l’instantané en attente.

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · Exportez le plan"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Créez votre premier plan

Windows x64 avec WebView2 est requis. Installez Blender séparément. Pour les retouches par l’agent, connectez-vous au client local de Codex et installez MCP for Blender. La vidéo nécessite FFmpeg avec libx264 ainsi que ffprobe.

L’application s’exécute sur votre ordinateur. Même en mode discussion, les requêtes à Codex peuvent transmettre au service vos consignes, les ressources sélectionnées et le contexte de la scène via votre compte. Conservez une sauvegarde et vérifiez chaque modification.

L’interface est disponible en anglais et en chinois simplifié. Les liens de langue ci-dessus changent la langue de ce guide. L’intégration de Codex a été vérifiée. Le regroupement automatique dans la barre latérale du client officiel reste à vérifier.

[Guide de configuration](../../docs/quickstart.md) · [Versions pour Windows](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Architecture

L’interface utilise React 19 et TypeScript dans Tauri 2. Le code Rust vérifie la cible de chaque opération et gère la bibliothèque SQLite. Le processus Blender associé évalue la scène. Un processus distinct calcule le rendu de chaque instantané de la file.

[Architecture](../../docs/architecture.md) · [Notes techniques](../../docs/field-notes.md) · [Compiler sous Windows](../../docs/build.md) · [Traitement des données](../../docs/data-handling.md)

## Mesures de performances

Essai antérieur sous Windows avec une RTX 3060, deux vues de 960 × 540 et une chronologie à 24 i/s. La version 0.1.11 RC6H2 a affiché 23,900 puis 23,967 paires d’images actualisées par seconde. Avec plusieurs tâches simultanées, ce débit est tombé à 12,667. Ces mesures ne concernent pas la version v1.0.0.

![Effet de la capture d’écran vidéo sur la première et la deuxième lecture](../../docs/benchmarks/playback.svg)

Sur les 109 vérifications de la version précédente, 70 ont réussi, 27 étaient en cours, 6 restaient à refaire, 2 ont échoué et 4 étaient bloquées. La navigation dans les grandes scènes et la synchronisation des vues à la mise en pause en cas de forte latence restent limitées.

[Mesures de performances](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [Problèmes connus](../../docs/known-issues.md)

## Contribuer · Sécurité

[Contribuer](../../CONTRIBUTING.md) · [Sécurité](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

Le code autonome du projet est sous licence MIT. Les composants Python pour Blender sont sous licence GPL-3.0-or-later. Les composants tiers conservent leurs propres conditions. [Licences et crédits](../../docs/licensing.md)

Projet indépendant de [五羊咩咩成](https://orcid.org/0009-0007-7914-0207), sans affiliation avec la Blender Foundation ni avec OpenAI.
