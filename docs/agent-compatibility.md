# Choose an agent for the shot

[Project home](../README.md) · [Connect the tools](quickstart.md) · [Data handling](data-handling.md) · [How edits reach Blender](architecture.md)

![Codex tested on Windows in 1.0.0 and Claude Code optional](media/agent-clients.svg)

Enargeia connects to an agent client on your computer. You choose the client when you start a conversation. For example, keep the lighting discussion in one thread and the camera move in another. Inspect the same Blender project as you work. Only one agent task can run at a time.

## Capabilities at a glance

| Task | Codex | Claude Code |
|---|---|---|
| Sign in | Use the local Codex client with ChatGPT sign-in. | Sign in to the local Claude Code CLI. Enargeia checks its reported authentication status. |
| Start a conversation | **Chat history → New Codex session** | **Chat history → Check other clients → New Claude Code session** |
| [Share references](chat-attachments.md) | The desktop prepares selected text, images or byte ranges in batches. Choose an image-capable model for visual comparisons. | The adapter receives prepared batches, including text, byte ranges and supported images. Confirm account use and billing before sending. |
| Ask for another page or byte range | A compatible new thread can use the restricted `read_reference` tool for files in the current message. Older threads may rely on the initial material alone. | The adapter supplies prepared content without a model-callable reader. Review the supplied excerpts and the preview. |
| Review edits | Checks the selected object, scene revision and proposed operations. | Returns a structured proposal for Enargeia to validate. A live end-to-end edit still needs confirmation on Windows. |
| Discuss without proposing a write | Use the dedicated discussion mode. | This client has no dedicated discussion mode in Enargeia. |
| Resume | Project-bound thread, client account and working directory checks. | The adapter validates the local session marker before requesting CLI resume. |
| Evidence | The [published 1.0.0 Windows test record](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/verification-windows.md) documents a material change and reopening two conversations. | Built-in integration. No equivalent installed-client verification has been published. |

**1.0 tested** refers to that specific release. The 1.1 candidate retained unsent drafts across an isolated upgrade. Session resumption with a live model and grouping in the official client sidebar remain unverified in 1.1. **Optional** identifies another implemented adapter. A detected executable alone cannot demonstrate that sign-in, a model request, an edit and a restart all work. Check the [release notes](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) for the exact versions tested.

The [1.2 attachment guide](chat-attachments.md) separates available readers from provider behavior. **File sources** records what the client received for the selected items. Verify an answer against the linked page, table, frame or bytes. No live Windows result is claimed for the Claude Code attachment workflow.

## A safe first request

1. Open a working copy of Kitchen-A. At frame 60, select `Tall_03` and attach the current view.
2. Start a conversation with one of the clients. Ask it to change only the selected door to an olive green. Keep the roughness, lens and camera motion unchanged.
3. Read the scope and proposed change. If it includes another door or camera, reject it. Confirm the intended change and inspect the same frame, then undo.
4. Start another conversation for the camera. Return to the first conversation and confirm the reference still points to that door.

Model requests can send text, image data and scene context to a provider and consume your account allowance. Use a scene you are allowed to share. Opening examples, inspecting a shot and running a render do not require a model turn.

## Separate integrations

| Component | Responsibility |
|---|---|
| Blender | Editable scene, evaluated poses, native viewport and rendering |
| MCP for Blender | Connection for approved scene operations |
| FFmpeg and ffprobe | Media inspection, reference extraction and encoding |
| Local agent | Interpretation, conversation and proposed changes |

## Adding a client

Start with the [agent dispatcher](../packages/agents/src/lib.rs), [Codex adapter](../packages/agents/src/codex.rs) and [Claude Code adapter](../packages/agents/src/claude.rs). The dispatcher accepts explicit client identifiers. A terminal executable on PATH alone cannot add support.

A client contribution should include discovery and sign-in checks, an explicit consent boundary, image validation, structured output, cancellation and safe session resumption. Test rejection of an unknown client, invalid session, missing model access and a changed selection. Use a synthetic project and remove identifiers before sharing evidence. Add a badge only after the implementation is included and describe which Windows checks have run.

[Contribution guide](../CONTRIBUTING.md) · [Private vulnerability reporting](../SECURITY.md)
