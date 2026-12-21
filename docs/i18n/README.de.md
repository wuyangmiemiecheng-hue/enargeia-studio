<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (BR)</a> · <b>Deutsch</b></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia ist ein 3D-Arbeitsbereich für Windows, der mehrere KI-Agenten unterstützt. Beschreibe anhand eines Referenzbilds eine bearbeitbare Blender-Szene. Prüfe Änderungen am ausgewählten Objekt, gestalte die Kamerafahrt und exportiere die Aufnahme.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows-Versionen</b></a> · <a href="../quickstart.md">Einrichtung</a> · <a href="../architecture.md">Architektur</a> · <a href="../benchmarks/README.md">Benchmarks</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · Startanimation"></a><br><sub>Startanimation · <a href="../media/README.md#opening">MP4</a></sub></p>

## Warum Enargeia?

In der antiken griechischen Rhetorik bezeichnete [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) eine so lebendige Schilderung, dass die Zuhörenden die Szene vor Augen hatten. „Die Kamera gleitet an der Kante der Kücheninsel vorbei und gibt den Blick auf eine Reihe von Schranktüren aus Nussbaumholz frei.“ In Enargeia kannst du diesen Satz mit einem Referenzbild kombinieren, den Raum aufbauen und die Kamerafahrt ausprobieren.

## Vom Referenzbild zum fertigen Render

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Aufnahme unter Windows mit Enargeia 1.1 · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Aufnahme unter Windows mit Enargeia 1.1 · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · Drehvorgaben mit Referenzdateien abgleichen

Ziehe einen Ordner oder ein ZIP-Archiv in den Chat, füge im Explorer kopierte Dateien mit **Strg+V** ein oder wähle über **+** mehrere Dateien aus. Klappe die Gruppe auf und prüfe, welche Dateien der Agent lesen darf. Du kannst schon vor dem Öffnen von Blender Fragen zum Material stellen.

> Vergleiche die Brennweiten in `A/notes.txt` und `B/notes.txt`. Welche stimmt mit der Einstellungsliste überein? Nenne beide relativen Pfade und die verwendete Tabellenzeile.

Prüfe die Quellen unter der Antwort. Eine Vorschau oder ein Auszug kann nur einen Teil der Datei zeigen. Bei unbekannten Binärformaten kannst du einen bestimmten Bytebereich anfordern. [Dateiformate, Datenschutz und Grenzen](../chat-attachments.md)

### 01 · Raum grob modellieren

Öffne das Beispiel Kitchen-A und gehe in Animation zu Bild 60. Vergleiche die freie Ansicht mit dem Bildausschnitt der Kamera. Dafür ist kein Modellaufruf nötig.

Beginne mit einer Projektkopie oder einem leeren Projekt. Hänge ein Referenzbild an und beschreibe die wichtigsten Proportionen. Prüfe Maßstab und Tiefe in der Szene. Wie verdeckte Flächen aussehen, bleibt bei einem einzelnen Foto ungewiss.

Führe getrennte Chats für Modellierung und Kamerafahrt. Im ursprünglichen Chat kannst du die Bearbeitung später fortsetzen.

### 02 · Ein einzelnes Objekt überarbeiten

Wähle die Tür eines Hochschranks aus und hänge die aktuelle Ansicht an. Prüfe Zielobjekt und Umfang der Änderung, bevor du sie übernimmst.

> Färbe nur die gewählte Tür olivgrün. Behalte die Spaltmaße, die Dicke, die Rauheit und die Kameraposition bei.

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　Vergleich der vorbereiteten Szenen Kitchen-A und Kitchen-B. Das gleiche Bild zeigt die Tür in Eiche und Olivgrün."></a><br><sub>Shot.01 · F060 · Oak → Olive　/　Vergleich der vorbereiteten Szenen Kitchen-A und Kitchen-B. Das gleiche Bild zeigt die Tür in Eiche und Olivgrün.</sub></p>

### 03 · Kamerafahrt prüfen

Lege Position und Ausrichtung der Kamera zu Beginn und am Ende fest oder beschreibe die Fahrt. Bewege den Brennweitenregler und ziehe den Abspielkopf über die Zeitleiste, um Bildausschnitt und Szene zu vergleichen. Smooth folgt der Echtzeit. Inspect frames wartet, bis das jeweilige Bild angezeigt wird.

Hebe vor der Anfrage zur Kamerafahrt die Objektauswahl auf und entferne die Anhänge, die sich nur auf die Schranktür beziehen.

> Lege eine neue Aufnahme an. Bewege die Kamera in fünf Sekunden um 35 cm nach rechts. Halte den Horizont waagerecht und die Kücheninsel im Bild.

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Brennweitenänderung bei fester Kameraposition in Blender. Achte darauf, wann die Türkanten ins Bild kommen und wieder verschwinden."></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Brennweitenänderung bei fester Kameraposition in Blender. Achte darauf, wann die Türkanten ins Bild kommen und wieder verschwinden.</sub></p>

### 04 · Clip exportieren

Prüfe die Testbilder, bevor du eine Momentaufnahme der Szene in die Renderwarteschlange stellst. Exportiere eine PNG-Sequenz oder ein H.264-Video ohne Ton als MP4 oder MOV. Spätere Änderungen an der Szene wirken sich nicht auf die Momentaufnahme in der Warteschlange aus.

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · Clip exportieren"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Unterstützte Agenten

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — Projektbezogene Chats, Änderungen am ausgewählten Objekt und das Fortsetzen eines Chats wurden unter Windows getestet. Die automatische Gruppierung in der Seitenleiste des offiziellen Clients ist noch ungeprüft.
- **Claude Code** — Integrierter Adapter. Melde dich im lokalen Client an, prüfe die Verbindung und starte im Chatverlauf eine Claude-Code-Sitzung. Bestätige vor dem Senden das Konto und den Abrechnungsweg. Der vollständige Ablauf unter Windows ist noch zu prüfen.

[Funktionen und Grenzen der einzelnen Clients](../agent-compatibility.md)

## Die erste Einstellung

Installiere WebView2 und Blender unter Windows x64. Melde dich für KI-gestützte Änderungen im gewählten Client an und richte MCP for Blender ein. Für den Videoexport sind FFmpeg mit libx264 und ffprobe erforderlich.

In Version 1.1 folgen Titelleiste und Fenstertasten dem hellen oder dunklen Design. In den Einstellungen kannst du von Connections aus direkt zu den anderen Bereichen wechseln. Unter About lässt sich die neueste stabile Version auf GitHub abrufen.

![Fenstersteuerung im dunklen Design](../media/titlebar-dark.png)
![Fenstersteuerung im hellen Design](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Aufnahme unter Windows mit Enargeia 1.1 · Zwischen „Verbindungen“ und anderen Einstellungen wechseln"></a><br><sub>Aufnahme unter Windows mit Enargeia 1.1 · Zwischen „Verbindungen“ und anderen Einstellungen wechseln</sub></p>

Die Szene wird lokal gespeichert. Bei Anfragen an den Agenten können auch im Diskussionsmodus Anweisungen, ausgewählte Dateien und Szenendaten an den Anbieter übermittelt werden. Prüfe die Anhänge und lege eine Sicherungskopie an.

Die Benutzeroberfläche ist auf Englisch und vereinfachtem Chinesisch verfügbar. Die Sprachlinks oben wechseln die Sprache der Anleitung.

[Einrichtung](../quickstart.md) · [Windows-Versionen](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Architektur

Die Oberfläche basiert auf React 19 und TypeScript in Tauri 2. Rust prüft das Ziel jeder Aktion und verwaltet die SQLite-Bibliothek. Der verbundene Blender-Prozess wertet die Szene aus. Ein separater Prozess rendert die Momentaufnahmen aus der Warteschlange.

[Architektur](../architecture.md) · [Entwicklungsnotizen](../field-notes.md) · [Unter Windows kompilieren](../build.md) · [Datenverarbeitung](../data-handling.md)

## Benchmarks

### Wiedergabe unter Windows · 1.0.0 → 1.1.0

Auf demselben PC zeigte die Doppelansicht ohne Aufnahme 23,756 Bildänderungen pro Sekunde in 1.0.0 und 23,733 in 1.1.0. Bei laufender Bildschirmaufnahme waren es 23,200 in 1.1.0.

![Wiedergabe unter Windows](../benchmarks/1.1.0/dual-view.svg)

[Wiedergabe unter Windows](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### Frühere Messungen

Frühere Messung unter Windows mit einer RTX 3060, zwei Ansichten mit je 960 × 540 Pixeln und einer Zeitleiste mit 24 fps. Build 0.1.11 RC6H2 erreichte 23,900 und 23,967 aktualisierte Bildpaare pro Sekunde. Bei mehreren gleichzeitigen Aufgaben sank der Wert auf 12,667. Die Werte gelten für den Testrechner und die Beispielszene von R11.

In den ersten fünf Sekunden der ersten Wiedergabe mit zwei Ansichten wurden ohne Bildschirmaufnahme 23,4 Bildpaare pro Sekunde aktualisiert, mit Aufnahme 12,4. Für eine fünfsekündige Kamerafahrt beschreibt dieses Zeitfenster den ersten Eindruck besser als der Mittelwert über 30 Sekunden.

![Die ersten fünf Sekunden beim ersten und zweiten Durchlauf](../benchmarks/opening-window.svg)

![Einfluss der Bildschirmaufnahme auf die erste und zweite Wiedergabe](../benchmarks/playback.svg)

Das 95. Perzentil des Bildabstands lag beim ersten Durchlauf mit zwei Ansichten bei 43,3 ms, während der Bildschirmaufnahme bei 81,2 ms und beim gleichzeitigen Rendern bei 141,7 ms. Um das Tempo der Kamerafahrt zu beurteilen, pausiere die Aufnahme und das Rendern im Hintergrund.

![Bildabstände unter verschiedenen Lastbedingungen](../benchmarks/frame-pacing.svg)

Von 109 Prüfungen des früheren Builds waren 70 bestanden, 27 liefen noch, 6 mussten wiederholt werden, 2 waren fehlgeschlagen und 4 blockiert. Die Navigation in großen Szenen und die Synchronisierung beim Pausieren unter hoher Latenz bleiben eingeschränkt.

[Benchmarks](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [Bekannte Probleme](../known-issues.md)

## Mitwirken · Sicherheit

[Mitwirken](../../CONTRIBUTING.md) · [Sicherheit](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

Für den eigenständigen Originalcode gilt die MIT-Lizenz. Die Blender-seitigen Python-Komponenten stehen unter GPL-3.0-or-later. Für Komponenten Dritter gelten deren eigene Bedingungen. [Lizenzen und Danksagung](../licensing.md)

Ein unabhängiges Projekt von [五羊咩咩成](https://orcid.org/0009-0007-7914-0207). Es besteht keine Verbindung zur Blender Foundation, zu OpenAI oder zu Anthropic.
