# Data handling

[Home](../README.md) · [Security](../SECURITY.md) · [Setup](quickstart.md)

The scene runs in a local Blender process. A model request has a separate data path. Consider client permissions before attaching a reference or sending project details.

| Action | What to expect | What to check |
|---|---|---|
| Open a working copy | Enargeia uses local files, a project identity and an index. Linked textures can still refer to external locations. | Keep the original file and linked assets backed up. |
| [Attach files or folders](chat-attachments.md) | The desktop copies files into local storage, including excluded members. The selection limits subsequent client reads. | Review names, content and the scope of each group. Sensitive-file detection can miss secrets. |
| Send a message | The selected [agent client](agent-compatibility.md) may send text, attachments, bounded object summaries and shot context to the service under the signed-in account. | Inspect the confirmation, object names, scope and selected files. Your account limits and provider rules apply. |
| Discuss a shot in Codex | Discussion can use scene context. It does not authorize applying a proposal. | Remove sensitive references before asking even a read-only question. |
| Resume a chat | The Enargeia library preserves local history, drafts and thread mappings. Each client maintains separate state. | A library move does not relocate the provider's credentials or history. |
| Queue a render | A snapshot and resumable frames can occupy a different volume from the final output. | Removing a queue entry can leave files on disk. Verify the contents before cleanup. |
| Check for updates | Since 1.1 the default channel sends a manual HTTPS request to the public GitHub Releases API. GitHub receives network information and an application user agent. | This request omits project and chat content. Opening a release page uses your browser. [Source and controls](windows-updates.md) |
| Report a problem | Logs, screenshots, exported diagnostics and scene files may contain identifying details. | Use a synthetic project, review every attachment and follow the security policy. |

## What happens after you send a file?

The client may receive relative names, extracted text, page images, video frames, subtitles, metadata or raw byte ranges for the selected files. A large selection may take multiple model requests. An image can contain private information outside the area you intend to discuss. Crop or redact it before attaching it.

**Revoke access** prevents new reads under that reference. Other references, past messages, local backups and material already shared with the service can remain. Removing a draft card leaves the original file in place. The app can keep a shared copy while another reference still uses it.

## Moving work

Use **Projects & storage**. Move a single project separately from the library. Finish active writes, back up the entire set, preview the move and inspect retained paths. Reopen the destination and check camera animation, textures, drafts, old threads, recovery points and paused jobs before considering any cleanup. Existing conversations can still depend on an old working directory.

The optional integration commands run with the permissions of your local account. Keep the software, dependencies and install locations under your control. This document describes Enargeia's behavior. Service retention and billing are governed by your provider and account settings.
