<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia est un espace de création 3D pour Windows compatible avec plusieurs agents d’IA. Décrivez une image de référence pour construire une scène Blender modifiable. Vérifiez les retouches, dirigez la caméra et exportez votre plan.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Versions pour Windows</b></a> · <a href="../quickstart.md">Guide de configuration</a> · <a href="../architecture.md">Architecture</a> · <a href="../benchmarks/README.md">Mesures de performances</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · Animation de démarrage"></a><br><sub>Animation de démarrage · <a href="../media/README.md#opening">MP4</a></sub></p>

## Pourquoi Enargeia ?

Dans la rhétorique grecque antique, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) désignait une description si vivante que l’auditeur croyait voir la scène. « La caméra frôle le bord de l’îlot de cuisine et dévoile une rangée de portes en noyer. » Dans Enargeia, associez cette phrase à une image de référence, construisez la scène et essayez ce mouvement.

## De l’image de référence au rendu

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Capture d’Enargeia 1.1 sous Windows · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Capture d’Enargeia 1.1 sous Windows · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · Comparer les consignes de tournage aux documents de référence

Glissez un dossier ou une archive ZIP dans la discussion, collez des fichiers depuis l’Explorateur avec **Ctrl+V** ou sélectionnez-en plusieurs avec **+**. Dépliez le groupe pour vérifier les fichiers que l’agent pourra lire. Vous pouvez poser vos questions avant même d’ouvrir Blender.

> Compare les focales indiquées dans `A/notes.txt` et `B/notes.txt`. Laquelle correspond à la liste des plans ? Précise les deux chemins relatifs et la ligne du tableau que tu as consultée.

Vérifiez les sources sous la réponse. Un aperçu ou un extrait peut ne couvrir qu’une partie du fichier. Pour un format binaire inconnu, demandez une plage d’octets. [Fichiers pris en charge, confidentialité et limites](../chat-attachments.md)

### 01 · Ébauchez les volumes de la pièce

Ouvrez l’exemple Kitchen-A et passez à l’image 60 dans Animation. Comparez la vue générale et le cadrage de la caméra. Cette étape ne nécessite aucun appel au modèle.

Partez d’une copie du projet ou d’un projet vide. Joignez une référence et précisez les proportions à respecter. Vérifiez l’échelle et la profondeur dans la scène. Une seule photo laisse des incertitudes sur les surfaces cachées.

Utilisez deux conversations, l’une pour la modélisation, l’autre pour la caméra. Revenez au fil initial pour poursuivre les retouches.

### 02 · Retouchez un seul objet

Sélectionnez la porte d’un meuble haut et joignez la vue actuelle. Vérifiez l’objet ciblé et la portée de la proposition avant de l’appliquer.

> Passe uniquement la porte sélectionnée au vert olive. Conserve les jeux entre les portes, l’épaisseur, la rugosité et la position de la caméra.

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　Comparaison des scènes préparées Kitchen-A et Kitchen-B. La même image présente une finition chêne puis vert olive."></a><br><sub>Shot.01 · F060 · Oak → Olive　/　Comparaison des scènes préparées Kitchen-A et Kitchen-B. La même image présente une finition chêne puis vert olive.</sub></p>

### 03 · Vérifiez le mouvement de caméra

Définissez la position et l’orientation de la caméra au début et à la fin du plan, ou décrivez le mouvement. Réglez la focale avec le curseur et parcourez la chronologie pour comparer le cadrage à la scène. Smooth suit le temps réel. Inspect frames attend l’affichage de chaque image.

Avant de demander un mouvement de caméra, désélectionnez les objets et retirez les pièces jointes propres à la porte.

> Crée un autre plan. Déplace la caméra de 35 cm vers la droite en cinq secondes. Garde l’horizon droit et l’îlot dans le cadre.

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Variation de la focale à position fixe dans Blender. Observez les bords des portes qui entrent et sortent du cadre."></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Variation de la focale à position fixe dans Blender. Observez les bords des portes qui entrent et sortent du cadre.</sub></p>

### 04 · Exportez le plan

Vérifiez les images de test avant de placer un instantané de la scène dans la file de rendu. Exportez une séquence PNG ou une vidéo H.264 sans piste audio au format MP4 ou MOV. Les retouches ultérieures de la scène ne modifient pas l’instantané en attente.

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · Exportez le plan"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Agents compatibles

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — Les conversations par projet, la modification d’un objet sélectionné et la reprise d’une conversation ont été testées sous Windows. Le regroupement automatique dans la barre latérale du client officiel reste à vérifier.
- **Claude Code** — Adaptateur intégré. Connectez-vous au client local, vérifiez la connexion et ouvrez une session Claude Code dans l’historique. Confirmez le compte et le mode de facturation avant l’envoi. Le parcours complet reste à valider sous Windows.

[Fonctions et limites de chaque client](../agent-compatibility.md)

## Créez votre premier plan

Installez WebView2 et Blender sous Windows x64. Pour les retouches par IA, connectez-vous au client choisi et configurez MCP for Blender. L’export vidéo nécessite FFmpeg avec libx264 et ffprobe.

Dans la version 1.1, la barre de titre et les boutons de la fenêtre suivent le thème clair ou sombre. Ouvrez Connections dans les réglages et changez de rubrique sans fermer le panneau. Depuis About, consultez la dernière version stable sur GitHub.

![Commandes de fenêtre en thème sombre](../media/titlebar-dark.png)
![Commandes de fenêtre en thème clair](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Capture d’Enargeia 1.1 sous Windows · Passage de la rubrique Connexions aux autres réglages"></a><br><sub>Capture d’Enargeia 1.1 sous Windows · Passage de la rubrique Connexions aux autres réglages</sub></p>

La scène reste sur votre ordinateur. Les requêtes à l’agent, y compris en mode discussion, peuvent transmettre au fournisseur les consignes, les ressources choisies et le contexte de la scène. Contrôlez les pièces jointes et conservez une sauvegarde.

L’application est disponible en anglais et en chinois simplifié. Les liens en haut de page changent la langue du guide.

[Guide de configuration](../quickstart.md) · [Versions pour Windows](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Architecture

L’interface utilise React 19 et TypeScript dans Tauri 2. Le code Rust vérifie la cible de chaque opération et gère la bibliothèque SQLite. Le processus Blender associé évalue la scène. Un processus distinct calcule le rendu de chaque instantané de la file.

[Architecture](../architecture.md) · [Notes techniques](../field-notes.md) · [Compiler sous Windows](../build.md) · [Traitement des données](../data-handling.md)

## Mesures de performances

### Lecture sous Windows · 1.0.0 → 1.1.0

Sur le même PC, sans enregistrement en double vue, on observe 23,756 changements d’image par seconde en 1.0.0 et 23,733 en 1.1.0. Pendant la capture vidéo, la version 1.1.0 en affiche 23,200.

![Lecture sous Windows](../benchmarks/1.1.0/dual-view.svg)

[Lecture sous Windows](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### Mesures antérieures

Essai antérieur sous Windows avec une RTX 3060, deux vues de 960 × 540 et une chronologie à 24 i/s. La version 0.1.11 RC6H2 a affiché 23,900 puis 23,967 paires d’images actualisées par seconde. Avec plusieurs tâches simultanées, ce débit est tombé à 12,667. Ces résultats concernent la machine et la scène utilisées pour les essais de R11.

Pendant les cinq premières secondes de lecture à deux vues, le nombre de paires d’images actualisées par seconde était de 23,4 sans enregistrement et de 12,4 avec capture vidéo. Pour un plan de cinq secondes, cet intervalle reflète mieux la première impression que la moyenne sur 30 secondes.

![Les cinq premières secondes de la première et de la deuxième lecture](../benchmarks/opening-window.svg)

![Effet de la capture d’écran vidéo sur la première et la deuxième lecture](../benchmarks/playback.svg)

Le 95ᵉ centile de l’intervalle entre deux images atteint 43,3 ms lors de la première lecture à deux vues, 81,2 ms pendant la capture vidéo et 141,7 ms pendant un rendu simultané. Pour juger du rythme du plan, suspendez la capture et le rendu en arrière-plan.

![Intervalle entre images selon la charge](../benchmarks/frame-pacing.svg)

Sur les 109 vérifications de la version précédente, 70 ont réussi, 27 étaient en cours, 6 restaient à refaire, 2 ont échoué et 4 étaient bloquées. La navigation dans les grandes scènes et la synchronisation des vues à la mise en pause en cas de forte latence restent limitées.

[Mesures de performances](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [Problèmes connus](../known-issues.md)

## Contribuer · Sécurité

[Contribuer](../../CONTRIBUTING.md) · [Sécurité](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

Le code autonome du projet est sous licence MIT. Les composants Python pour Blender sont sous licence GPL-3.0-or-later. Les composants tiers conservent leurs propres conditions. [Licences et crédits](../licensing.md)

Projet indépendant de [五羊咩咩成](https://orcid.org/0009-0007-7914-0207), sans affiliation avec la Blender Foundation, OpenAI ou Anthropic.
