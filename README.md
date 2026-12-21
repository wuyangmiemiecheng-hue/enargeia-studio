<h1 align="center"><img src="docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><b>English</b> · <a href="docs/i18n/README.zh-CN.md">简体中文</a> · <a href="docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="docs/i18n/README.ja.md">日本語</a> · <a href="docs/i18n/README.ko.md">한국어</a> · <a href="docs/i18n/README.es.md">Español</a> · <a href="docs/i18n/README.fr.md">Français</a> · <a href="docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Build an editable Blender scene from a reference image with your choice of AI agent. Walk through the room, select an object to revise and check your camera move alongside a free view.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows releases</b></a> · <a href="docs/quickstart.md">Setup guide</a> · <a href="docs/architecture.md">Architecture</a> · <a href="docs/benchmarks/README.md">Benchmarks</a></p>

<p align="center"><a href="docs/media/README.md#opening"><img src="docs/media/intro.gif" width="820" alt="Enargeia opening sequence"></a><br><sub>Enargeia · Opening sequence · <a href="docs/media/README.md#opening">Opening MP4</a></sub></p>

## Why Enargeia?

In ancient Greek rhetoric, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) meant describing a scene so vividly that listeners could almost see it. “The camera glides past the kitchen island, revealing a row of walnut cabinet doors.” Pair that line with a reference image in Enargeia, build the room and try the shot.

## From reference to render

<p align="center"><a href="docs/media/README.md"><img width="940" src="docs/media/workspace-overview.png" alt="In the free view the camera travels along the counter. The adjacent view shows its framing at frame 60."></a><br><sub>Kitchen-A · Shot.01 · Frame 60 · 31 mm · Enargeia 1.1 on Windows</sub></p>

[Explore the sample files](examples/kitchen/README.md) · [View the demos](docs/media/README.md)

**Compare a brief with its references in 1.2**

Drag a folder or ZIP into chat, paste files from Explorer with **Ctrl+V**, or choose several files with **+**. Open the group and check which items the agent may read. You can ask about the files before opening Blender.

> Compare the focal lengths in `A/notes.txt` and `B/notes.txt`. Which one matches the shot list? Cite each path and the row you used.

Check the sources below the reply. A preview or an excerpt may cover only part of a file. For an unfamiliar binary format, ask for a byte range. [File support, privacy and limits](docs/chat-attachments.md)

**01　Block out the room**<br>
Start with a copy or a blank project. Attach a reference and give the dimensions you know. Walk through the scene to check scale and depth. A single image leaves hidden surfaces uncertain.

> The counter is 900 mm high. Keep the doors, handles and worktop as separate objects so I can change one finish at a time.

**02　Revise one object**<br>
Select a cabinet door, attach the current view and describe the finish. Check the target and proposed edits. Continue in the same conversation after a restart, or start a separate thread for the camera.

> Give the selected door an olive finish. Keep its roughness, all other materials and the camera unchanged.

<p align="center"><a href="examples/kitchen/README.md"><img src="docs/media/finish-comparison.gif" width="800" alt="Wipe between the oak and olive finishes on the third tall door, with matching geometry and camera"></a><br><sub>Kitchen-A and Kitchen-B · 47 matching meshes · one changed material assignment · rendered example files</sub></p>

Check the third door from the left at frame 60. The two sample files give it different names. Its part ID stays the same, so you can verify that the change landed on the right door.

**03　Check the move**<br>
Set the opening and closing views or describe a move. Drag the focal length and scrub the timeline. Smooth follows the clock. Inspect frames waits for each frame.

A longer lens crops the scene more tightly. To change the perspective between the island and the cabinets, move the camera itself. Drag an editable lens to preview, release to commit or press Esc to cancel.

<p align="center"><img src="docs/media/lens-preview.gif" width="768" alt="A fixed Blender camera moves from a 24 mm to a 50 mm lens and back"><br><sub>Fixed camera at frame 60 · 24 → 50 → 24 mm · Blender optics study</sub></p>

**04　Deliver the clip**<br>
Test frames 1, 60 and 120 of the five-second shot. Check the door color, camera clearance and framing before queuing a snapshot. The queue keeps that version even if you edit the live scene. Choose a PNG sequence or silent H.264 in MP4 or MOV.

<p align="center"><img src="docs/media/output.gif" width="640" alt="Kitchen-A · Deliver the clip"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Supported agents

Choose a local client when you start a conversation. Keep a thread for materials and another for the camera move. Open the sample and render it without making a model request.

<p align="center"><a href="docs/agent-compatibility.md"><img src="docs/media/agent-clients.svg" width="460" alt="Codex · Windows 1.0 verification. Claude Code · optional adapter."></a></p>

- **Codex** supports project conversations, discussion mode and scoped edit proposals. The [1.0.0 Windows test](docs/agent-compatibility.md) covered a material change and reopening two conversations. The 1.1 run checked local drafts without sending model requests.
- **Claude Code** has an optional adapter. Check the local client, sign in and confirm the billing route before sending. Full Windows verification is pending.

[Compare client capabilities](docs/agent-compatibility.md) · [What leaves your computer](docs/data-handling.md)

## Start with a shot

Windows x64 with WebView2. Install Blender separately. Agent edits use a signed-in local agent client and MCP for Blender. Video work needs FFmpeg with libx264 and ffprobe.

Agent requests can send prompts, selected assets and scene context to the service under your account, including in discussion mode. Keep a backup. Review each proposed edit.

The desktop UI supports English and Simplified Chinese. The languages above apply to the project guide.

[Setup guide](docs/quickstart.md) · [Windows releases](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

### What's connected

| Component | Role | Tested scope |
|---|---|---|
| [Agent client](docs/agent-compatibility.md) | Conversations, scene questions and edit proposals | The available modes and session checks depend on your chosen client. |
| Blender | Editable scene, paired views, camera, undo and renders | 5.2.4 on the reference Windows machine. |
| MCP for Blender | Routes an approved operation to the paired process | 2.2.7 with matching add-on 1.8. |
| FFmpeg and ffprobe | Inspect inputs, extract reference frames and encode the result | H.264 via libx264, 8-bit 4:2:0, no audio. |

### Try a second pass

> Move the camera sideways over five seconds. Keep the upper shelf level and the island in frame. Leave the lens fixed.

Clear the previous object selection before a camera-wide request. Compare the first, middle and last frames, then try a different camera pass in a new conversation. You can open the native Blender window whenever a manual adjustment is more precise.

### Keep the workspace in view

Choose Light, Dark or System in **Settings → Appearance**. The window controls follow the workspace theme. Your scene colors stay the same.

![Dark window controls](docs/media/titlebar-dark.png)
![Light window controls](docs/media/titlebar-light.png)

Check Blender, MCP and FFmpeg in **Connections**, then return to **Projects & storage** without closing Settings. Under **About**, you can [check the official releases](docs/windows-updates.md) when you choose.

<p align="center"><img src="docs/media/settings-navigation.gif" width="730" alt="Switching between Appearance, Connections, About and Playback without closing Settings"><br><sub>Recorded in Enargeia 1.1 on Windows · local details masked · <a href="docs/media/README.md">How the demos were made</a></sub></p>

[Data handling](docs/data-handling.md) · [Keyboard and workflow guide](docs/quickstart.md) · [Build on Windows](docs/build.md)

[Changelog](CHANGELOG.md) · [Upgrade and rollback](CHANGELOG.md#compatibility-and-rollback)

## Under the hood

The application uses React 19 and TypeScript inside a Tauri 2 desktop host. Rust checks operation identity and maintains the SQLite library. The paired Blender process evaluates the scene. A separate worker renders each queued snapshot.

An engineer debugging a wrong edit needs to know which **object**, **frame** and **scene revision** the user meant. The [architecture guide](docs/architecture.md) follows those three identifiers from selection to a rendered file. The [engineering notes](docs/field-notes.md) show what went wrong when those boundaries were tested.

## Benchmarks

### Windows playback study · 1.0.0 → 1.1.0

In dual view with recording off, 1.0.0 showed 23.756 camera changes/s and 1.1.0 showed 23.733. With screen capture enabled, 1.1.0 showed 23.200/s. Each rate describes one machine.

![Windows playback study](docs/benchmarks/1.1.0/dual-view.svg)

[Windows playback study](docs/benchmarks/1.1.0/README.md) · [CSV](docs/benchmarks/1.1.0/summary.csv) · [P95](docs/benchmarks/1.1.0/frame-gaps.svg)

### Historical measurements

On the historical 0.1.11 RC6H2 build, two 960 × 540 views ran on an RTX 3060 with a 24 fps timeline. These results describe that specific configuration and build.

| Playback window | Visible changes/s | p95 frame gap | Confirmed wraps |
|---|---:|---:|---:|
| Dual view, first run | 23.900 | 43.3 ms | 6/6 |
| Dual view, repeat | 23.967 | 44.0 ms | 6/6 |
| Dual view while recording, first run | 20.600 | 81.2 ms | 6/6 |
| Dual view under mixed load | 12.667 | 141.7 ms | 2/2 |

All 58 observed wraps across ten windows included both endpoints. The dedicated 10-loop test is included in that total. First-pass performance during the first five seconds of screen capture fell to 12.4 changes/s. A recording's nominal frame rate can hide a slow start.

![First run and repeat with and without capture](docs/benchmarks/playback.svg)

**Which view should you record?** During the first five seconds with capture enabled, the camera-only run showed 118 changes. The dual-view run showed 62. Try a camera-only pass to judge the opening of a move.

![First five seconds compared with each complete trial](docs/benchmarks/opening-window.svg)

**How long did a frame stay on screen?** The 95th-percentile gap rose from 43.3 ms in the first dual-view pass to 81.2 ms with capture and 141.7 ms during a concurrent render. These gaps can hide a brief change in framing.

![Frame intervals by workload](docs/benchmarks/frame-pacing.svg)

[One-second counts](docs/benchmarks/per-second.csv) · [Rebuild the two figures](docs/benchmarks/plot_playback.py)

The historical checklist recorded 70 passes out of 109 entries, with 27 in progress, six to retest, two failed and four blocked. Large-scene navigation and delayed pause alignment remain important limits. See [scope and known issues](docs/known-issues.md) for the conditions and [release notes](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) for the current build.

[Benchmarks](docs/benchmarks/README.md) · [CSV](docs/benchmarks/playback.csv) · [Architecture](docs/architecture.md)

## Contributing · Security

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Roadmap](docs/roadmap.md) · [MIT](LICENSE) · [GPL-3.0+](LICENSES/GPL-3.0-or-later.txt)

MIT for the original standalone code. The Blender-side Python components are distributed under GPL-3.0-or-later. Other components retain their own terms. [Licensing & credits](docs/licensing.md)

An independent project by [五羊咩咩成](https://orcid.org/0009-0007-7914-0207). No affiliation with the Blender Foundation, OpenAI or Anthropic.
