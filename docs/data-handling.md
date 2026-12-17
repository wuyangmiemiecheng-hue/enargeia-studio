# Data handling

[Home](../README.md) · [Security](../SECURITY.md) · [Setup](quickstart.md)

The scene runs in a local Blender process. A model request has a separate data path. Consider client permissions before attaching a reference or sending project details.

| Action | What to expect | What to check |
|---|---|---|
| Open a working copy | Enargeia uses local files, a project identity and an index. Linked textures can still refer to external locations. | Keep the original file and linked assets backed up. |
| Send a message | The selected [agent client](agent-compatibility.md) may send text, attachments, bounded object summaries and shot context to the service under the signed-in account. | Inspect the confirmation, object names, scope and selected files. Your account limits and provider rules apply. |
| Discuss a shot in Codex | Discussion can use scene context. It does not authorize applying a proposal. | Remove sensitive references before asking even a read-only question. |
| Resume a chat | The Enargeia library preserves local history, drafts and thread mappings. Each client maintains separate state. | A library move does not relocate the provider's credentials or history. |
| Queue a render | A snapshot and resumable frames can occupy a different volume from the final output. | Removing a queue entry can leave files on disk. Verify the contents before cleanup. |
| Check for updates | In 1.1 the default channel sends a manual HTTPS request to the public GitHub Releases API. GitHub receives network information and an application user agent. | This request omits project and chat content. Opening a release page uses your browser. [Source and controls](windows-updates.md) |
| Report a problem | Logs, screenshots, exported diagnostics and scene files may contain identifying details. | Use a synthetic project, review every attachment and follow the security policy. |

## Moving work

Use **Projects & storage**. Move a single project separately from the library. Finish active writes, back up the entire set, preview the move and inspect retained paths. Reopen the destination and check camera animation, textures, drafts, old threads, recovery points and paused jobs before considering any cleanup. Existing conversations can still depend on an old working directory.

The optional integration commands run with the permissions of your local account. Keep the software, dependencies and install locations under your control. This document describes Enargeia's behavior. Service retention and billing are governed by your provider and account settings.
