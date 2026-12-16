<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="../../docs/i18n/README.zh-CN.md">简体中文</a> · <a href="../../docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="../../docs/i18n/README.ja.md">日本語</a> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <a href="../../docs/i18n/README.es.md">Español</a> · <a href="../../docs/i18n/README.fr.md">Français</a> · <a href="../../docs/i18n/README.pt-BR.md">Português (BR)</a> · <b>Deutsch</b></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Erstelle mit deinem Codex-Konto aus einem Referenzbild eine bearbeitbare 3D-Szene in Blender. Geh durch den Raum und wähle ein Objekt aus, um es zu ändern. Vergleiche beim Prüfen der Kamerafahrt die Kameraansicht mit der freien Ansicht direkt daneben.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows-Versionen</b></a> · <a href="../../docs/quickstart.md">Einrichtung</a> · <a href="../../docs/architecture.md">Architektur</a> · <a href="../../docs/benchmarks/README.md">Benchmarks</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Startanimation von Enargeia"></a><br><sub>Vorschau aus dem HTML- und CSS-Code des Startbildschirms mit neuem Namen · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">MP4 herunterladen</a></sub></p>

## Warum Enargeia?

In der antiken griechischen Rhetorik bezeichnete [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) eine so lebendige Schilderung, dass die Zuhörenden die Szene vor Augen hatten. „Die Kamera gleitet an der Kante der Kücheninsel vorbei und gibt den Blick auf eine Reihe von Schranktüren aus Nussbaumholz frei.“ In Enargeia kannst du diesen Satz mit einem Referenzbild kombinieren, den Raum aufbauen und die Kamerafahrt ausprobieren.

## Vom Referenzbild zum fertigen Render

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · Kamerafahrt prüfen · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　Raum grob modellieren**<br>
Beginne mit einer Projektkopie oder einem leeren Projekt. Hänge ein Referenzbild an und beschreibe die wichtigsten Proportionen. Prüfe Maßstab und Tiefe in der Szene. Wie verdeckte Flächen aussehen, bleibt bei einem einzelnen Foto ungewiss.

**02　Ein einzelnes Objekt überarbeiten**<br>
Wähle eine Schranktür aus, hänge die aktuelle Ansicht an und bitte um einen dunkleren Nussbaumton. Prüfe vor dem Anwenden das Zielobjekt und die vorgeschlagenen Änderungen. Nach einem Neustart kannst du denselben Chat fortsetzen.

> Gib nur der ausgewählten Schranktür einen dunkleren Nussbaumton. Lass die Rauheit, die übrigen Materialien und die Kamera unverändert.

**03　Kamerafahrt prüfen**<br>
Lege Position und Ausrichtung der Kamera zu Beginn und am Ende fest oder beschreibe die Fahrt. Bewege den Brennweitenregler und ziehe den Abspielkopf über die Zeitleiste, um Bildausschnitt und Szene zu vergleichen. Smooth folgt der Echtzeit. Inspect frames wartet, bis das jeweilige Bild angezeigt wird.

**04　Clip exportieren**<br>
Prüfe die Testbilder, bevor du eine Momentaufnahme der Szene in die Renderwarteschlange stellst. Exportiere eine PNG-Sequenz oder ein H.264-Video ohne Ton als MP4 oder MOV. Spätere Änderungen an der Szene wirken sich nicht auf die Momentaufnahme in der Warteschlange aus.

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · Clip exportieren"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Die erste Einstellung

Du benötigst Windows x64 mit WebView2. Installiere Blender separat. Für Änderungen durch den Agenten brauchst du den lokalen Codex-Client mit angemeldetem Konto und MCP for Blender. Die Videoverarbeitung benötigt FFmpeg mit libx264 und ffprobe.

Die App läuft lokal. Bei Anfragen an Codex können deine Anweisungen, ausgewählte Dateien und der Szenenkontext über dein Konto an den Dienst übermittelt werden, auch im Diskussionsmodus. Bewahre eine Sicherungskopie auf und prüfe jede Änderung.

Die App-Oberfläche ist auf Englisch und vereinfachtem Chinesisch verfügbar. Die Sprachlinks oben führen zu Übersetzungen dieses Leitfadens. Die Codex-Integration wurde geprüft. Die automatische Gruppierung in der Seitenleiste des offiziellen Clients steht noch zur Prüfung aus.

[Einrichtung](../../docs/quickstart.md) · [Windows-Versionen](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Architektur

Die Oberfläche basiert auf React 19 und TypeScript in Tauri 2. Rust prüft das Ziel jeder Aktion und verwaltet die SQLite-Bibliothek. Der verbundene Blender-Prozess wertet die Szene aus. Ein separater Prozess rendert die Momentaufnahmen aus der Warteschlange.

[Architektur](../../docs/architecture.md) · [Entwicklungsnotizen](../../docs/field-notes.md) · [Unter Windows kompilieren](../../docs/build.md) · [Datenverarbeitung](../../docs/data-handling.md)

## Benchmarks

Frühere Messung unter Windows mit einer RTX 3060, zwei Ansichten mit je 960 × 540 Pixeln und einer Zeitleiste mit 24 fps. Build 0.1.11 RC6H2 erreichte 23,900 und 23,967 aktualisierte Bildpaare pro Sekunde. Bei mehreren gleichzeitigen Aufgaben sank der Wert auf 12,667. Für v1.0.0 liegen hier keine Messwerte vor.

![Einfluss der Bildschirmaufnahme auf die erste und zweite Wiedergabe](../../docs/benchmarks/playback.svg)

Von 109 Prüfungen des früheren Builds waren 70 bestanden, 27 liefen noch, 6 mussten wiederholt werden, 2 waren fehlgeschlagen und 4 blockiert. Die Navigation in großen Szenen und die Synchronisierung beim Pausieren unter hoher Latenz bleiben eingeschränkt.

[Benchmarks](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [Bekannte Probleme](../../docs/known-issues.md)

## Mitwirken · Sicherheit

[Mitwirken](../../CONTRIBUTING.md) · [Sicherheit](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

Für den eigenständigen Originalcode gilt die MIT-Lizenz. Die Blender-seitigen Python-Komponenten stehen unter GPL-3.0-or-later. Für Komponenten Dritter gelten deren eigene Bedingungen. [Lizenzen und Danksagung](../../docs/licensing.md)

Ein unabhängiges Projekt von [五羊咩咩成](https://orcid.org/0009-0007-7914-0207). Es besteht keine Verbindung zur Blender Foundation oder zu OpenAI.
