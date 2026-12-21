# Working with chat attachments in Enargeia 1.2

[Project home](../README.md) · [简体中文](i18n/chat-attachments.zh-CN.md) · [Choose an agent](agent-compatibility.md) · [Data handling](data-handling.md)

You can discuss a folder of reference material before opening Blender. To edit a scene, open a working copy and check the selected objects and frame before approving an operation. Attaching a `.blend` file leaves the active scene untouched.

## Try one comparison

1. Prepare a folder containing `A/notes.txt`, `B/notes.txt` and a shot list in CSV. Put a different focal length in each note. Use material you have permission to share.
2. Drag the folder or its ZIP into chat. You can also use **+ → Choose files** or **Choose folders**. To paste files copied in Explorer, focus the message field and press **Ctrl+V**. A screenshot can be pasted the same way.
3. Open the card. Search the relative paths, select the files the agent may read and check the previews. Files flagged as sensitive start unchecked. Review all other files too. Wait for import to finish and resolve failed cards.
4. Ask the agent to compare the notes with the shot list. Name the paths in your question if several folders contain the same filename.

> Which note agrees with the focal length for shot 03? Give the relative paths of both notes and quote the matching row in the shot list.

5. Open **File sources** below the reply. Select a source and compare the answer with the stored content. Check the row, page or frame yourself before changing the scene.
6. For a fresh read in the same chat, use **+ → Reuse previous attachments** or **Copy to draft** from history. Narrow the selection to the sources you want to revisit. An earlier mention alone may only give the model its previous observations.

## What the status means

| Status | What you can conclude |
|---|---|
| Attached | Enargeia has a managed copy. You can inspect it locally before sending. |
| Content provided | The adapter recorded content for this file. Confirm the answer against the source before relying on it. |
| Partial read | The response may use an excerpt, a page, one frame, a byte range or another limited representation. Open the source for details. |
| Unparsed | There was no usable decoded content. Try a specific byte range or a different export. |
| Read or parse failed | The read failed. Check access, limits and the required decoder. A different file in the same request can still succeed. |
| No recorded reads | There is no read receipt for this reply. Do not assume the model saw the files. |

A receipt describes data provided to the client. Model interpretation needs separate evidence, such as a value, path and cell address that agree with the source. A hundred receipts cannot establish that every image was described correctly.

## What can be read

The importer accepts ordinary local files regardless of extension. A filename and a content signature help choose a reader. The original bytes remain available within the selected scope even when a preview fails.

| Source | Available content | Limits to check |
|---|---|---|
| Text, code, configuration, CSV, TSV and files without extensions | Search, line ranges and successive text chunks. Detection covers UTF-8, byte order marks and GB18030. | Encoding detection can be ambiguous. The first model input may contain only the beginning and end of a long document. Search additional windows for matches in the middle. |
| PDF | A rendered page and Windows OCR when available. Page numbers start at 1. | Check digits against the image. Search applies to the selected page. A scan or an unavailable language pack can leave only the image. |
| DOCX, XLSX, PPTX | Word body and table text, stored cell values and addresses by worksheet, slide text in presentation order. | No recalculation, macros, external links, embedded objects or speaker notes. Older binary Office formats may need a new export. |
| PNG, JPEG, WebP, BMP, GIF and TIFF | Raster images. The reader can apply orientation and scale large images. | Expect a single frame or page for animated and multipage inputs. For camera RAW and PSD the reader looks for an embedded JPEG. Sensor data and layers need specialized software. |
| Video and audio | Stream metadata, an image at a requested time and available embedded subtitles. The local inspector can play a short audio excerpt. | Requires FFmpeg and ffprobe with `fd` support. An audio preview stays in the inspector. The adapter omits the audio clip and does not transcribe speech. |
| Blender, glTF, GLB, OBJ and FBX | Supported 64-bit little-endian Blender files expose stored objects, cameras and available local mesh bounds. Other readers can inspect stored nodes, bounds, vertex text or binary FBX identifiers. | Stored bounds exclude evaluated modifiers and object transforms. External resources remain unopened. CAD and proprietary formats may provide only text or raw bytes. |
| Folder, ZIP, TAR, TAR.GZ, 7z and RAR | Searchable relative paths and individually selectable files. Two files named `notes.txt` in different folders remain distinct. | ZIP uses the built-in reader. TAR accepts ordinary entries. 7z and RAR use an optional local 7-Zip installation. See the safeguards below. |
| Unknown binary, extensionless or empty file | Length and raw bytes. Use **Read bytes** for a local check. An empty file reports zero bytes. | Start offsets at zero. A hexadecimal range establishes byte values only. |

For a binary file, try “Starting at offset 32, read 8 bytes. Return the hex bytes in order.” For a video, ask about a timestamp such as **2.5 s**. For a PDF, name the page and check the image in the inspector.

## Which client reads the files?

The desktop prepares selected content locally. The host passes numbered sources and relative names to the client. A large selection can require several requests in the same conversation and consume more of your account allowance. Intermediate batches gather observations. Only the final response may propose scene changes.

- **Codex** checks for support for a restricted `read_reference` tool. On a compatible new thread, this can retrieve additional pages, lines, search results, frames or byte ranges from the current message. An older thread or client may rely on the host's initial excerpts and images.
- **Claude Code** receives host-prepared batches through the optional adapter. It has no equivalent live tool for arbitrary follow-up reads. Installed Windows verification with a signed-in Claude Code client is pending.

Use an image-capable model for visual questions. Review the [client comparison](agent-compatibility.md) and the [Windows release notes](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) for the builds and workflows that have been exercised.

## Keep control of the copies

The desktop stores a snapshot. If the original changes, attach the new version. Moving or deleting the original does not update the snapshot. Removing a draft card leaves the source intact. History and queued messages can retain their own references. Changing the selection on a reused draft preserves the earlier message.

**Revoke access** blocks later reads through that reference. Other references, backups, conversation text and material already sent to a provider can persist. Exclusion controls what the agent may read. Excluded members and the original archive may still occupy local storage. Back up the project and the library together, and check the copies after moving them.

Sensitive-name and content checks are heuristic. Keep credentials and unrelated folders out of the selection. Check names as well as content before sending. Relative paths can identify a person or project. A read-only discussion can still send data to the provider.

## Limits and recovery

| Situation | Recommended action |
|---|---|
| A local file is locked, missing or inaccessible | Close the program using it. Choose **Retry** or **Locate**. Use a regular local file or directory without symbolic links or reparse points. |
| A group is too large | Split the group. Each input is limited to 8 GiB. Folders and archives allow up to 2,048 entries including directories, with a maximum depth of 48. Each message can select up to 4,096 files. A pasted browser file is limited to 32 MiB. Use Explorer or the file picker for larger originals. |
| An archive cannot be expanded | Choose a decrypted, single-volume ZIP with ordinary names and no links. ZIP64 directories, conflicting Windows names and unsafe paths are refused. Expanded content is capped at 1 GiB. Nested archives remain files. An unexpanded original carries a warning and is excluded by default. |
| A 7z or RAR has no preview | Check for `C:\Program Files\7-Zip\7z.exe`. This optional reader has a 256-file limit, a 90-second budget and a 512 MiB process limit. If necessary, export a standard ZIP. |
| A preview is too large | PDF, image and Blender readers each cap input at 64 MiB. Blender also caps decompressed data at 64 MiB. Image previews are limited to 36 megapixels and 12 MiB of encoded output. Request an original PNG, JPEG or WebP for close inspection within 20 MiB encoded, 36 megapixels and 128 MiB decoded. Use a smaller export or read bytes in chunks of at most 65,536. |
| An import stalls or storage is low | Cancel it, free space and retry. Keep room for the source archive, its expanded files and temporary copies. Two imports can run at once. Each has a five-minute time budget. |

[Storage and authorization](../apps/desktop/src-tauri/src/references.rs) · [Format readers](../apps/desktop/src-tauri/src/decode.rs) · [Host-side selection](../apps/desktop/src-tauri/src/reference_bridge.rs) · [Client batches](../packages/agents/src/references.rs) · [Filesystem tests](../apps/desktop/src-tauri/src/references/tests.rs)
