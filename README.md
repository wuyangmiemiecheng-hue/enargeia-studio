<h1 align="center"><img src="docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><b>English</b> · <a href="docs/i18n/README.zh-CN.md">简体中文</a> · <a href="docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="docs/i18n/README.ja.md">日本語</a> · <a href="docs/i18n/README.ko.md">한국어</a> · <a href="docs/i18n/README.es.md">Español</a> · <a href="docs/i18n/README.fr.md">Français</a> · <a href="docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Build an editable Blender scene from a reference image with your own Codex account. Walk through the room, select an object to revise and check your camera move alongside a free view.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows releases</b></a> · <a href="docs/quickstart.md">Setup guide</a> · <a href="docs/architecture.md">Architecture</a> · <a href="docs/benchmarks/README.md">Benchmarks</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="docs/media/intro.gif" width="820" alt="Enargeia opening sequence"></a><br><sub>Preview rendered from the new startup screen’s HTML and CSS · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">Download MP4</a></sub></p>

## Why Enargeia?

In ancient Greek rhetoric, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) meant describing a scene so vividly that listeners could almost see it. “The camera glides past the kitchen island, revealing a row of walnut cabinet doors.” Pair that line with a reference image in Enargeia, build the room and try the shot.

## From reference to render

<p align="center"><a href="docs/media/README.md"><img src="docs/media/dual-view.gif" width="940" alt="Kitchen-A · Check the move · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　Block out the room**<br>
Start with a copy or a blank project. Attach a reference and give the dimensions you know. Walk through the scene to check scale and depth. A single image leaves hidden surfaces uncertain.

**02　Revise one object**<br>
Select a cabinet door, attach the current view and describe the finish. Check the target and proposed edits. Continue in the same conversation after a restart, or start a separate thread for the camera.

> Darken just the selected cabinet door to a walnut brown. Keep the roughness, other materials and camera unchanged.

**03　Check the move**<br>
Set the opening and closing views or describe a move. Drag the focal length and scrub the timeline. Smooth follows the clock. Inspect frames waits for each frame.

**04　Deliver the clip**<br>
Render test frames before queuing a snapshot. The queue keeps that version even if you edit the live scene. Choose a PNG sequence or silent H.264 in MP4 or MOV.

<p align="center"><img src="docs/media/output.gif" width="640" alt="Kitchen-A · Deliver the clip"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Start with a shot

Windows x64 with WebView2. Install Blender separately. Agent edits use a signed-in local Codex client and MCP for Blender. Video work needs FFmpeg with libx264 and ffprobe.

Codex requests can send prompts, selected assets and scene context to the service under your account, including in discussion mode. Keep a backup. Review each proposed edit.

The desktop UI supports English and Simplified Chinese. The languages above apply to the project guide. Automatic project grouping in the official Codex sidebar remains unverified.

[Setup guide](docs/quickstart.md) · [Windows releases](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

### What's connected

| Component | Role | Tested scope |
|---|---|---|
| Codex | Conversations, scene questions and edit proposals | Local client with a user account. Project-bound threads and deliberate new sessions. |
| Blender | Editable scene, paired views, camera, undo and renders | 5.2.4 on the reference Windows machine. |
| MCP for Blender | Routes an approved operation to the paired process | 2.2.7 with matching add-on 1.8. |
| FFmpeg and ffprobe | Inspect inputs, extract reference frames and encode the result | H.264 via libx264, 8-bit 4:2:0, no audio. |

### Try a second pass

> Move the camera sideways over five seconds. Keep the upper shelf level and the island in frame. Leave the lens fixed.

Clear the previous object selection before a camera-wide request. Compare the first, middle and last frames, then try a different camera pass in a new conversation. You can open the native Blender window whenever a manual adjustment is more precise.

[Data handling](docs/data-handling.md) · [Keyboard and workflow guide](docs/quickstart.md) · [Build on Windows](docs/build.md)

[Changelog](CHANGELOG.md) · [Upgrade and rollback](CHANGELOG.md#compatibility-and-rollback)

## Under the hood

The application uses React 19 and TypeScript inside a Tauri 2 desktop host. Rust checks operation identity and maintains the SQLite library. The paired Blender process evaluates the scene. A separate worker renders each queued snapshot.

An engineer debugging a wrong edit needs to know which **object**, **frame** and **scene revision** the user meant. The [architecture guide](docs/architecture.md) follows those three identifiers from selection to a rendered file. The [engineering notes](docs/field-notes.md) show what went wrong when those boundaries were tested.

## Benchmarks

On the historical 0.1.11 RC6H2 build, two 960 × 540 views ran on an RTX 3060 with a 24 fps timeline. These results describe that setup. They do not measure the v1.0.0 installer.

| Playback window | Visible changes/s | p95 frame gap | Confirmed wraps |
|---|---:|---:|---:|
| Dual view, first run | 23.900 | 43.3 ms | 6/6 |
| Dual view, repeat | 23.967 | 44.0 ms | 6/6 |
| Dual view while recording, first run | 20.600 | 81.2 ms | 6/6 |
| Dual view under mixed load | 12.667 | 141.7 ms | 2/2 |

All 58 observed wraps across ten windows included both endpoints. The dedicated 10-loop test is included in that total. First-pass performance during the first five seconds of screen capture fell to 12.4 changes/s. A recording's nominal frame rate can hide a slow start.

![First run and repeat with and without capture](docs/benchmarks/playback.svg)

The historical checklist recorded 70 passes out of 109 entries, with 27 in progress, six to retest, two failed and four blocked. Large-scene navigation and delayed pause alignment remain important limits. See [scope and known issues](docs/known-issues.md) for the conditions and [release notes](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) for the current build.

[Benchmarks](docs/benchmarks/README.md) · [CSV](docs/benchmarks/playback.csv) · [Architecture](docs/architecture.md)

## Contributing · Security

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Roadmap](docs/roadmap.md) · [MIT](LICENSE) · [GPL-3.0+](LICENSES/GPL-3.0-or-later.txt)

MIT for the original standalone code. The Blender-side Python components are distributed under GPL-3.0-or-later. Other components retain their own terms. [Licensing & credits](docs/licensing.md)

An independent project by [五羊咩咩成](https://orcid.org/0009-0007-7914-0207). No affiliation with the Blender Foundation or OpenAI.
