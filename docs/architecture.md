# Inside Enargeia

[Project home](../README.md) · [First shot](quickstart.md) · [Build](build.md) · [Measurements](benchmarks/README.md)

A director points at a cabinet door, asks for a darker finish, changes the viewing angle and queues a render. The system must remember **which object** the request targeted, **which frame** the operator saw and **which version** the render should use. Each question has a different source of truth.

The process map includes both local agent adapters. Performance measurements below refer to the historical **0.1.11 RC6H2** build.

## Process boundaries

```mermaid
flowchart TD
    UI["React workspace in WebView2"] -->|"Commands and references"| Host["Tauri host in Rust"]
    Host -->|"Thread and turn"| Agent["Selected agent client"]
    Agent -->|"Answer or proposal"| Host
    Host -->|"Approved operations"| Adapter["MCP adapter over stdio"]
    Adapter -->|"One session request"| Scene["Paired Blender process"]
    Host -->|"Navigate and seek"| Scene
    Scene -->|"View pixels and receipts"| Host
    Host -->|"Validated frame packet"| UI
    Host -->|"Project and job state"| Index["SQLite library"]
    Host -->|"Frozen scene and settings"| Worker["Blender render worker"]
    Worker -->|"PNG frames"| Output["Verification and optional H.264 encoding"]
```

The working scene lives in a graphical Blender process. Enargeia starts a dedicated instance with factory settings, disables automatic execution of embedded scripts and loads its own Python bridge. The native Blender window can be shown for detailed editing. The desktop uses two views of the evaluated scene, so a free inspection angle can change independently of the shooting camera. The render worker opens a separate snapshot.

## 1. Preserve the target across a conversation

At send time, the desktop captures the project, scene revision, active camera, selection and attachments. An attached viewport carries its own frame and selection. A later click cannot silently redirect that reference. A scoped request restricts edits to the allowed object IDs. A missing or ambiguous target calls for another selection.

Enargeia records the [chosen client](agent-compatibility.md) with a local conversation. The Claude Code adapter checks a UUID session marker before resuming the CLI. The Codex adapter binds a conversation to a thread, account and working directory. A follow-up resumes that binding. A deliberately new chat creates a separate thread. If ownership or the directory no longer matches, the local history remains available and the application can refuse the resume. The official client's project grouping and ordering are outside this binding.

### Keep file access inside the chat

The [reference store](../apps/desktop/src-tauri/src/references.rs) copies local files in blocks, hashes them and publishes the immutable copies under digest names in the existing flat asset directory. SQLite stores versioned manifests keyed by project, local chat and reference ID. An archive member name never serves as a destination path. The manifest retains the hierarchy, the per-file digest and the exclusion list. Library migration verifies the scratch chat's live copies alongside the index. Project migration uses the existing asset inventory.

The [host](../apps/desktop/src-tauri/src/reference_bridge.rs) checks the selected members against the manifest before assigning file numbers for the turn. Each file number resolves to a specific member. A client can request content using that number on a compatible thread. It cannot specify a filesystem path. Reading raw bytes checks the digest of each touched block. Opening a file for a decoder checks its full digest.

The [adapters](../packages/agents/src/references.rs) preserve file numbering across batches. Intermediate requests gather observations in the same conversation. A final response can propose an operation, subject to the existing scene and selection checks. See the [format and resource limits](chat-attachments.md).

### Why summarize the scene?

A full object list can exceed the input budget before the user asks a question. The desktop prioritizes selected and named objects, budgets ordinary context to 128 objects and 96 KiB, and samples up to 17 poses along the motion path. The summary carries the total object count and a partial-list indication. A model should ask for a selection if it lacks the necessary object details.

In a historical read-only test with 7,000 independent meshes and one camera, the complete object table was 2,180,903 bytes. The submitted context, including the question, was 40,976 bytes with 128 object records. The answer identified the total count, selected panel and camera. Those two sizes describe different payloads. This single successful lookup does not establish general reasoning accuracy or interactive navigation speed.

### Separate intent from execution

Both clients can return structured proposals. The Claude Code path checks account use before submission. Dedicated discussion turns are available through Codex. The Codex integration runs the App Server with a read-only sandbox. A discussion turn can use the scene summary but cannot apply operations. An edit turn can return a human-readable answer plus a proposed list of operations. Enargeia checks the proposal against its operation schema, the user's permission setting, target scope and current scene state.

| Operation | Intended use | Important limit |
|---|---|---|
| `create` | Assemble editable geometry, lights and cameras | Primitive shapes and supported object types |
| `material` | Change linear RGB and optional roughness | A color change adds no wood-grain texture |
| `move` or `delete` | Adjust the identified object | Requires its stable ID |
| `camera` | Create or select a shot, adjust optics and set keys | The proposal must describe animated poses explicitly |
| `lift` | Change height over a bounded interval | Requires an interior peak between start and end |

The host sends an approved model edit through a private stdio adapter for MCP for Blender. That adapter accepts a fixed probe or dispatch command. Blender executes the paired callback on its main thread. The model cannot supply arbitrary Python through the edit schema. Direct controls such as viewport navigation and lens dragging use the paired bridge without generating a model turn.

Write requests carry an operation ID. The host records write state and checks the receipt. A lost reply after dispatch leaves the outcome uncertain. Inspect the scene before retrying. Stopping a conversation during a write can leave the edit applied and queued follow-ups paused.

**Code trail** — `apps/desktop/src/agent.ts`, `packages/agents/src/lib.rs`, `packages/agents/src/claude.rs`, `packages/agents/src/codex/session.rs`, `packages/agents/src/operations.rs`, `packages/agents/src/transport.py` and `packages/blender-addon/mcp_bridge.py`.

## 2. Present a complete camera frame

A frame number alone is ambiguous. Two projects can both display frame 60. A camera can also change between request and response. A playback ticket records the project, Blender instance, scene version, camera identity, view configuration, playback pass and request number.

1. The scheduler requests a frame. Blender evaluates the scene and produces one or two RGBA surfaces.
2. The native host reads the surfaces from synchronized shared memory, with a file fallback. It checks the `WB03` headers against the ticket and waits for all requested views.
3. The host passes metadata and image blocks through a read-only WebView2 shared buffer or a binary response. The client validates the packet against the current request before drawing.
4. The visible frame and timeline readout advance together. Pause returns Blender to the displayed frame before capture or a subsequent edit.

**Smooth** uses elapsed time to coalesce overdue intermediate frames. **Inspect frames** advances in order, accepting slower playback. At a loop boundary the scheduler waits for the end frame to paint before retiring the pass and requesting the first frame. Repeated manual steps accumulate against the latest pending target while the displayed frame remains unchanged until confirmation.

### The loop experiment

In earlier R10 traces, an old response could arrive after the next pass started and be correctly rejected, leaving the end composition unseen. Both view labels could still agree. The regression therefore checks the ordered pair of painted frames **120 → 1** and the corresponding readouts. One dedicated RC6H2 run observed ten complete wraps in ten attempts. See [benchmark methods and caveats](benchmarks/README.md) for recording and concurrent-load conditions.

The Blender bridge caches eligible solid-shaded views within a playback stream. It checks the scene signature, frame and camera matrix and assigns new packet identities on a hit. The cache is bounded by 192 entries or 512 MiB, whichever binds first. A changed context invalidates reuse. Rigid-body worlds and frame-change handlers disable this path. Final rendering never consumes these preview pixels.

**Code trail** — `apps/desktop/src/core.ts`, `apps/desktop/src/playback.ts`, `apps/desktop/src-tauri/src/playback.rs`, `apps/desktop/src-tauri/src/framebus.rs` and `packages/blender-addon/viewport.py`.

## 3. Deliver the version that was queued

A job freezes the working scene and output settings at submission. Later changes belong to later jobs. Blender writes intermediate PNG files. A completion record binds each verified frame to the job, snapshot, settings and content digest. On resume, the host can preserve valid work and replace damaged or missing frames.

For video, FFmpeg encodes a silent H.264 stream. The host checks geometry, frame count, rate and duration with ffprobe, then requests a complete video decode. For PNG sequences it verifies the copied frame digests. A publication record stores the intended destination and content digest before the final move. An existing destination is preserved.

The historical export test queued two resolutions, changed the live scene, then verified 120-frame HD and UHD outputs against the earlier job settings. Three affected HD frames were repaired while 117 other HD frames and all 120 UHD frames were retained. A few sampled pixels provide evidence of isolation. They cannot measure photographic accuracy, color fidelity across displays or agreement at every pixel.

**Code trail** — `apps/desktop/src-tauri/src/render.rs`, `apps/desktop/src-tauri/src/render/integrity.rs` and `packages/render/worker.py`.

## 4. Keep project identity independent of a drive letter

The native host resolves storage paths. A stable UUID identifies a project even when two projects have the same title. The Enargeia library uses SQLite in write-ahead logging mode for application state and an operation journal. A profile pointer identifies a relocated library.

| Storage area | Typical contents | Effect of changing the default |
|---|---|---|
| Project | Working copy, imported references and recovery points | Future projects use the selected parent |
| Library | Project records, drafts, chat bindings and job state | Existing data needs a verified move |
| Render cache | Job snapshots, frame files and completion records | Future jobs use the selected location |
| Output | Delivered movies and PNG sequences | Existing deliveries stay where they were saved |

Moving data is a separate operation. Enargeia previews the plan, pauses competing writes, creates a consistent database snapshot and verifies staged copies before committing the new location. The old copy is retained. The previous working directory can still be needed by an existing Codex thread. Official Codex history, account data and external Blender assets have independent lifecycles.

The migration tests include controlled process interruption. A forced process exit does not reproduce physical power loss or a failing drive. Keep backups of the profile, library, projects, externally linked assets and custom job directories together.

**Code trail** — `apps/desktop/src-tauri/src/db.rs`, `apps/desktop/src-tauri/src/storage.rs` and `apps/desktop/src-tauri/src/storage/migration.rs`.
