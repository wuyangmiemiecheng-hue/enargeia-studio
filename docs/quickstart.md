# Your first camera move

[Project home](../README.md) · [How the desktop works](architecture.md) · [Build from source](build.md)

Start with an editable kitchen, check one cabinet finish, and export a five-second camera move. You can also try the sample without sending a model request.

If you used the R11 preview, keep the existing installation and back up its library and projects. Enargeia starts with a separate profile. An empty project list can mean you have opened the new profile. Start with a copy of a scene and check its textures before moving anything. The new installation does not import old conversations automatically.

## 1. Prepare a Windows workstation

Use Windows x64 with Microsoft Edge WebView2 Runtime. The historical **0.1.11 RC6H2** setup used Blender 5.2.4 LTS and FFmpeg 8.0.1. These versions identify a tested combination. Check the [release notes for your version](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) for the actual installer, compatibility, signing status and outstanding issues.

| What you want to do | What to prepare |
|---|---|
| Explore a scene | Install Blender separately. Locate its `blender.exe`. |
| Ask questions or propose edits | Install and sign in to a [supported local agent](agent-compatibility.md). The two adapters have different account and discussion options. Choose an image-capable model for photos. |
| Apply approved proposals | Use a dedicated Python environment with `mcp-for-blender==2.2.7`. Enargeia checks for the matching add-on 1.8 and protocol 15. |
| Extract video frames or deliver H.264 | Put `ffmpeg.exe` and `ffprobe.exe` in the same folder. For chat previews, both executables need the `fd` protocol. The encoder build needs `libx264` for video output. |

Download the x64 installer and its matching `.exe.sha256` from the same trusted release. In PowerShell, open a folder containing just that installer and checksum, then check them before running anything.

```powershell
$files = @(Get-ChildItem -File -Filter '*_x64-setup.exe')
if ($files.Count -ne 1) { throw 'Use a folder with one Enargeia installer.' }
$setup = $files[0].FullName
$want = ((Get-Content -LiteralPath "$setup.sha256" -Raw -ErrorAction Stop).Trim() -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $setup -Algorithm SHA256 -ErrorAction Stop).Hash
if ($want -notmatch '^[0-9a-fA-F]{64}$' -or $actual -ne $want) { throw 'Checksum mismatch' }
Get-AuthenticodeSignature -FilePath $setup | Select-Object Status, SignerCertificate
$actual
```

A matching digest checks the download against the published file. Confirm publisher identity and signing status separately. Stop if the source is unclear or the results disagree with the release notes. Save existing projects, quit the application and keep a complete backup before upgrading. Install under your usual Windows account.

Use **Settings → About → Check for updates** to look up the latest stable version. [How updates work](windows-updates.md)

## 2. Connect the tools

For a new MCP environment, run the following in PowerShell with Python available on your path. Keep the environment in a permanent location. This example uses your local application data folder. You can set `$venv` to another unused local path.

```powershell
$venv = Join-Path $env:LOCALAPPDATA 'WorkbenchTools\mcp-2.2.7'
if (Test-Path -LiteralPath $venv) { throw 'Choose an unused directory' }
python.exe -m venv "$venv"
if ($LASTEXITCODE -ne 0) { throw 'Virtual environment creation failed' }
$python = Join-Path $venv 'Scripts\python.exe'
& $python -m pip install 'mcp-for-blender==2.2.7'
if ($LASTEXITCODE -ne 0) { throw 'MCP installation failed' }
$python
```

1. Open the connection guide at launch. Choose **Settings → Connections** to check again without leaving Settings. Save and close any open project before changing tool paths.
2. Select **Browse** to locate Blender. Use **Detect again** if you installed it while Enargeia was open.
3. Expand **Setup and repair**. Choose **MCP environment** and select the `Scripts\python.exe` printed above. Select **Choose FFmpeg** and select `ffmpeg.exe`. Check the H.264 indicator.
4. Select **Check connections**. Check your chosen agent and MCP separately. MCP can show **Installed** until a project is open. Choose **Try sample**, wait for Blender, then check again for **Connected**. Enargeia starts its own Blender session and handles the bridge.

### Check the brief before you open a scene

In chat, use **+ → Choose files** or **Choose folders**, paste from Explorer with **Ctrl+V**, or drag in a ZIP. Open the card and check the selected members. After sending, expand **File sources** below the reply and choose a file to inspect it. For a worked example, try [checking two lens notes against a shot list](chat-attachments.md).

**Before sending a message**, review the attachments, scene summary and target in the confirmation window. Agent requests use your account allowance and can send project context to the model service. Discussion also sends context. Use materials you have permission to share.

## 3. Build or open a scene

**Fast path.** Use the Kitchen-A sample. Go straight to step 4 to preview the existing shot without a model call. For an existing file, choose **Import copy…** and keep the original and any linked files available.

**From a photo.** Choose **New project**, select a writable local parent folder and check the path shown under **New working copy**. To keep projects off your system drive, select a different drive here. Choose **Use as default folder** only if future projects should use it too.

Open **Settings → Appearance** and keep **Ask before edits** selected. In chat, use **+ → Choose files** to attach a room photo. Replace the example dimension with a real measurement from your scene.

> Build a first-pass kitchen from this photo. The island is 2.0 m wide. Use separate, named objects for the walls, cabinet fronts, worktop and island. Add a camera matching the photo. Tell me which dimensions you estimated.

Check the proposed changes and choose **Allow once** if they match your intent. Once Blender finishes, orbit around the island and look behind the cabinets. One photograph leaves depth and hidden surfaces uncertain. Verify the large shapes before spending time on details.

| Control | Action |
|---|---|
| Middle mouse drag | Orbit |
| Shift + middle mouse drag | Pan |
| Wheel | Zoom |
| Z with the viewport focused | Choose shading |
| Shift + backtick | Walk, then Enter to confirm or Esc to cancel |

Select a single door. Send a second message in the same conversation.

> Change only the selected cabinet front to a deeper walnut brown. Keep its roughness, dimensions and position unchanged.

Check the selected name and ID before confirming. This request changes a color. A wood-grain texture needs its own material work. With Codex, choose **Switch to discussion** for a read-only question. To change agents or start another thread, open **Chat history** and [choose a client](agent-compatibility.md). Enargeia keeps its own history. The official client's sidebar can organize conversations differently.

## 4. Frame the move

In **Animation**, start with **Side by side**. Inspect the scene on one side and the camera composition on the other. Kitchen-A already contains an animated shot. To create a new one, clear the object selection and remove any object-specific attachments. Optionally attach two reference images as **Start** and **End**.

> Create a new camera called Island Slide. Keep the existing shot. Set frames 1–120 at 24 fps, 1920 × 1080. Use a 32 mm lens. Move 0.35 m to camera right with a level horizon. Keep the island in frame and avoid the stools.

Review and approve the proposed camera changes. Check the first, middle and final frame. With the timeline focused, Space toggles playback and the arrow keys step through frames. For an editable, unanimated lens, drag to preview, release to commit or press Esc to cancel.

- **Smooth** follows the project clock and can skip intermediate frames under load.
- **Inspect frames** shows each frame in order and may take longer than the shot duration.
- Pause and let the image settle before using **Attach frame** to ask for a correction.

## 5. Test, export and save

In **Render**, confirm the camera, output folder and filename. Choose frames 1–120 inclusive at 24 fps for a five-second clip. Enter `1, 60, 120` in the test-frame field and choose **Render test frames**. Review framing and material response. Repeat the tests after changing the camera, scene or output settings.

For a silent H.264 clip, choose MP4 or MOV, even pixel dimensions and opaque output. Both use 8-bit 4:2:0. Choose an 8-bit PNG sequence when you need individual frames. Check disk space for both the frame cache and the finished file. Choose **Add to queue**, then **Start queue**. Each queued job uses its own snapshot. Editing the live scene afterwards requires a new job to include those changes.

Use **Open folder** to review the file. Open the menu named after your project at the top left and choose **Save**. Keep a separate copy before major changes.

## If something goes wrong

| Symptom | Next step |
|---|---|
| Enargeia finds the agent but MCP stays offline | Check the Python environment and add-on version, open the sample and repeat the connection check. |
| A previous conversation cannot resume | Verify the original account and working directory. Finish any active turn in the other client. Preserve local history and start a new thread if needed. |
| A scene change has an uncertain result | Inspect the object in Blender and review **Recovery points** before retrying. A stop request may arrive after a write starts. |
| A linked texture blocks rendering | Pack the external resource in Blender, save the working copy and queue a fresh job. Retain the original asset. |
| The output name is already in use | Keep the existing file and use **Retry with new name**. Removing a queue entry keeps its files. |
| A project or library is offline | Reconnect its drive. Use **Recent projects → Locate folder** for a relocated project. Avoid replacing a missing library with an empty one. |

### Moving existing work

**Projects & storage** separates the current project, Enargeia library, render frame cache and final output. Changing defaults affects future projects or jobs. To move existing work, save it, hide the paired Blender window, finish active work and back up all locations together. Use **Preview move** for each project or library, check the paths retained in place, then confirm. Restart after moving the library.

Keep the original profile, working directories, external textures and backups until you have checked the scene, drafts, old conversations and paused renders. Each client manages its own credentials and provider history. A library move does not relocate every project or merge older databases.


### Replay the opening

In **Settings → About**, use **Replay opening** to see the mark and camera path again. The preview leaves the current project and camera untouched. The control is hidden when the system requests reduced motion. You can also see the [opening and shot examples](media/README.md).
