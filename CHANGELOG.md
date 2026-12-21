# Changelog

## 1.2.0

- Add [chat attachments](docs/chat-attachments.md) for ordinary local files, mixed selections, folders and archives. Drag, paste from Explorer or use the **+** menu. Review and exclude individual members, including same-named files in different folders.
- Keep managed copies with the project or library. Reuse a selection from history, revoke a reference or retry a failed import without changing the original. The [privacy guide](docs/data-handling.md) explains which copies can remain.
- Inspect text, PDF pages, Office content, images, media and stored scene data within the available decoder limits. Read raw bytes at a chosen offset even when no specialized reader is available.
- Supply selected content to [agent clients](docs/agent-compatibility.md) in numbered batches. Review the file sources under each reply. Compatible new Codex threads can request additional reads. The optional Claude Code adapter uses prepared content and still needs live Windows verification.
- Existing 1.1 installations can [check for updates](docs/windows-updates.md) from **Settings → About**. Back up projects and the library, verify the installer digest and run the installer manually.

## [1.1.0](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/tag/v1.1.0) · 2026-12-17

- Check the latest stable Windows release from **Settings → About**. The default channel opens GitHub for manual download. Upgrade existing 1.0 installations manually.
- Move minimize, maximize or restore and close into the workspace bar. Use the current light, dark or system appearance.
- Switch between Connections and the other four settings pages in place. First-time setup still follows the opening sequence.
- Compare supported agent clients, inspect the sample cabinet and lens studies and reproduce the historical charts. The [Windows study](docs/benchmarks/1.1.0/README.md) compares 1.0 and 1.1 with and without screen capture and during a background render. The English guide and eight translations include installed Windows captures.

## [1.0.0](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/tag/v1.0.0) · 2026-12-16

The first public Windows x64 edition of **Enargeia · 显境**. The linked release records the publication date, source revision, Windows checks and downloadable files.

### Workspace

- A blue room and orange camera path introduce the workspace. Click or press Esc to skip. Replay the opening in **Settings → About** without interrupting your scene. The title switches between English and Simplified Chinese.
- Start from an empty scene or work on a copy of Kitchen-A. Keep project conversations, inspect the proposed target and approve selected changes before Blender writes them.
- Scrub two linked views, adjust camera focal length and switch between smooth playback and frame inspection. Rendering uses a saved snapshot so subsequent edits can continue independently.
- Review storage locations and move a project or library while retaining the original copy. Resume supported jobs and check the resulting frames.

### Compatibility and rollback

Install alongside the R11 preview. Enargeia has a separate application ID and data directory. It does not import the old database, sign you in, move provider conversations or delete existing projects. Back up the project, library and linked textures before moving anything. Check a copy in Enargeia before editing. For rollback, save new work separately, close Enargeia and reopen the previous installation with its original library. Never replace one version's database with another.

### Scope

The interface supports English and Simplified Chinese. The nine project introductions cover the same workflow. Blender, the signed-in Codex client, MCP for Blender and FFmpeg are separate installations. Automatic updates are disabled. See [setup](docs/quickstart.md), [known issues](docs/known-issues.md) and [component licensing](docs/licensing.md).

### Before 1.0

The [historical 0.1.11 RC6H2 study](docs/benchmarks/README.md) preserves the preview measurements, including slow navigation and delayed pause alignment. Measurements for an installed 1.0 build are published separately in its release notes.
