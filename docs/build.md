# Build the Windows desktop

[Project home](../README.md) · [Install a release](quickstart.md) · [Architecture](architecture.md) · [Benchmark method](benchmarks/README.md)

Run these commands in **PowerShell 7** from the repository root in a clean, trusted checkout. Use a dedicated Windows test account for interactive work. A development build can open the current user's Enargeia library. The versions below describe the **0.1.11 RC6H2** baseline. For current releases, use the lockfiles and release notes from the exact revision being built.

## Toolchain

| Area | Baseline | Purpose |
|---|---|---|
| Windows x64 | Visual Studio 2022 with Desktop development with C++, Windows SDK 10.0.26100 | Native linker and libraries |
| Desktop UI | Node.js 24.14.1, npm 11.11.0 | npm workspaces, React 19, TypeScript, Vite, Tailwind CSS 4 |
| Native host | Rust 1.94.0, `x86_64-pc-windows-msvc` | Tauri 2, account adapter, updater and SQLite |
| Python | Python 3.13.12 on the host | Source checks and test harnesses. Blender has its own embedded Python. |
| Application runtime | Microsoft Edge WebView2, Blender 5.2.4 LTS | GUI and scene tests |
| Media and agent tests | FFmpeg and ffprobe 8.0.1, the selected agent client, dedicated MCP environment | Optional integration tests. See [tool setup](quickstart.md). |

Use Git with the repository's line-ending rules. The Liquid Glass verification script checks raw file content against Git object hashes. If it fails, inspect local modifications and line endings before changing files.

## 1. Install locked dependencies

When reproducing the baseline, select the toolchain for this PowerShell session. The first run downloads the toolchain and missing packages. `npm ci` recreates the root dependency tree.

```powershell
$ErrorActionPreference = 'Stop'
$env:RUSTUP_TOOLCHAIN = '1.94.0-x86_64-pc-windows-msvc'
rustup toolchain install $env:RUSTUP_TOOLCHAIN --profile minimal
if ($LASTEXITCODE -ne 0) { throw 'Rust installation failed' }
rustc.exe -vV
node.exe --version
npm.cmd --version
python.exe --version
npm.cmd ci --no-fund --no-audit
if ($LASTEXITCODE -ne 0) { throw 'Dependency installation failed' }
```

## 2. Run the source checks

The following commands exercise the desktop package and three Rust crates. Keep the sample scene and test fixtures in your checkout. The storage tests now generate a tiny PNG inside their temporary workspace. A private screenshot is no longer a prerequisite. Build from a Git checkout with the license texts and generated third-party notices. To refresh the inventory during release preparation, fetch the locked crates for all three manifests and run `python tools/notices.py --write` in a separate clean checkout after `npm ci`. Review every change to the inventory before committing. Keep the resulting files under `docs/` in the published tree.

```powershell
foreach ($task in 'verify', 'check', 'test', 'build') {
    npm.cmd run $task
    if ($LASTEXITCODE -ne 0) { throw "Desktop task failed — $task" }
}
foreach ($manifest in 'packages/agents/Cargo.toml', 'packages/updater/Cargo.toml', 'apps/desktop/src-tauri/Cargo.toml') {
    cargo.exe test --locked --manifest-path $manifest
    if ($LASTEXITCODE -ne 0) { throw "Rust tests failed — $manifest" }
}
python.exe -I -c "import ast,pathlib; files=[p for d in ('packages/blender-addon','packages/render') for p in pathlib.Path(d).glob('*.py')]; assert files; [ast.parse(p.read_text(encoding='utf-8-sig'),filename=str(p)) for p in files]; print('Python modules parsed',len(files))"
if ($LASTEXITCODE -ne 0) { throw 'Python source check failed' }
```

The UI tests use jsdom. They cover application behavior without measuring GPU compositing, Windows focus or user-perceived latency. The Python step checks syntax without importing Blender. Rust skips tests marked as ignored. Review a skipped test's prerequisites and side effects before running it individually.

For a desktop development session, run the following command and leave its console open. The Tauri configuration starts Vite and the native host together.

```powershell
npm.cmd run tauri -- dev
```

A standalone Vite server has no paired Blender process. Save and quit the development instance before rebuilding the same executable.

## 3. Produce a local installer

Invoke the workspace Tauri CLI directly to build from the locked dependencies. Check the resources declared in `apps/desktop/src-tauri/tauri.conf.json` before packaging. They include the Kitchen-A sample, Python bridge, render worker and third-party notices. Use an empty build target or archive the previous installer first. Tauri may download NSIS components on the first build.

The official Windows build sets the repository link in the environment before compiling Rust. The **About** panel omits the repository button when this variable is absent. Use only the trusted public project URL for official releases. The application ID `studio.enargeia.desktop` keeps the new profile separate from the earlier R11 preview.

```powershell
$env:VITE_ENARGEIA_REPOSITORY = 'https://github.com/wuyangmiemiecheng-hue/enargeia-studio'
$tauri = (Resolve-Path -LiteralPath 'node_modules\.bin\tauri.cmd').Path
Push-Location -LiteralPath 'apps/desktop'
try {
    & $tauri build --bundles nsis -- --locked
    if ($LASTEXITCODE -ne 0) { throw 'NSIS packaging failed' }
} finally {
    Pop-Location
}
```

With default Cargo settings, look under `apps/desktop/src-tauri/target/release/bundle/nsis`. An explicit `CARGO_TARGET_DIR` changes the base, and an explicit target can add a target-triple directory. The direct CLI command creates a local build. To inspect its digest and publisher status, run the following with the default output path.

```powershell
$cfg = Get-Content -Raw 'apps/desktop/src-tauri/tauri.conf.json' | ConvertFrom-Json
$name = '{0}_{1}_x64-setup.exe' -f $cfg.productName, $cfg.version
$file = Join-Path 'apps/desktop/src-tauri/target/release/bundle/nsis' $name
Get-FileHash -Algorithm SHA256 -LiteralPath $file -ErrorAction Stop
Get-AuthenticodeSignature -FilePath $file | Select-Object Status, SignerCertificate
```

For release artifacts, generate the checksum file **after** any signing step. A fresh build can differ from an earlier binary even at the same application version. Verify the installer and the individual installed resources. In the R11 baseline, RC6 and RC6H2 used the same desktop executable with different Blender bridge code.

The standard 1.2 build uses [GitHub Releases](windows-updates.md). Keep `WB_UPDATE_ENDPOINT` and `WB_UPDATE_PUBKEY` unset for that build. Confirm the stable tag, exact installer name and companion checksum before distribution.

## 4. Verify the installed application

For an opt-in check of an installed Windows build, supply the executable, Tauri driver and matching WebView2 Edge driver. Run from the repository root with Node 24.

~~~powershell
node tools/check-installed-attachments.mjs "$env:LOCALAPPDATA\Enargeia\enargeia.exe" "$env:USERPROFILE\.cargo\bin\tauri-driver.exe" "C:\tools\msedgedriver.exe"
~~~

This launches the installed app with a fresh test library, creates random bytes and a two-folder sample under ignored temporary storage, and checks the WebView drop listener, persistence, scoped reads and revocation. It prints the test ID and executable digest. Verify Explorer drag and paste separately. The script never asks a model to interpret the files. Real Agent checks require consent and a separate answer key.

Use an isolated library and sample copies. Record the Git revision, build identifiers, installer and installed component hashes, Windows build, scale, GPU, driver, WebView2 and Blender versions. Keep the original failure if a rerun succeeds.

| Exercise | Observable result |
|---|---|
| Identity | Check the title, original icon, installer, About links and both languages. Replay the opening without leaving About. |
| Window and theme | Change system appearance, maximize, restore, resize and close during a test edit. Check the exit guard and verify both DPI scales. |
| Settings | Switch between Connections, About and Projects & storage. Verify path drafts survive. Test manual update checks online and offline. |
| Empty library and restart | Setup waits for the startup transition. Skipping it leaves the next dialog usable. |
| Sample and camera | Both views show the same frame. Check manual steps, pause, non-looping playback and the exact end-to-start ordering. |
| Object edit | Send a scoped request, change the live selection while waiting and approve the edit. Inspect the original object, then verify undo. |
| Render | Queue two resolutions, change the live scene, then verify each snapshot, frame count, dimensions and complete decode independently. |
| Storage | Move a test project and library separately. Reopen after restart and check drafts, textures and paused jobs. |
| Upgrade | Test installation and uninstallation on a clean system and an existing profile. Check that backups and projects remain accessible. |

For a controlled two-undo test, perform two reversible changes before issuing two undos. A real agent turn can send data and consume quota. Keep it opt-in and separate from routine CI. Avoid publishing raw connection logs, account details, conversation identifiers, absolute personal paths or customer assets.

### Reproducing the historical review checkout

The complete R11 archive also included `tools/doctor.ps1 -RequireBuildTools`, `tools/test.ps1 -Install` and `tools/package.ps1`. Those wrappers depended on additional prototype lockfiles, internal evidence and a delivery index. The original `--final` index check counted 36 functional checks and 45 controls. The 28 R11-specific regressions were tracked separately. A successful local build cannot establish a result for all 109 checks.

Use the [benchmark methodology](benchmarks/README.md) when comparing a release candidate against the historical build. Preserve test duration, scene, viewport layout, overlap with recording or rendering, and measurement definitions.

## Optional integration checks

For the graphical Python harness, use a disposable desktop session. Set `WB_BLENDER` to a trusted Blender executable and `WB_MCP_PYTHON` to the dedicated interpreter described in the setup guide. The Python harness also recognizes `BLENDER`. Tests outside CI may create local project copies, render frames, issue model requests or require unpublished fixtures from a previous run. Review each test's prerequisites before opting in. The historical audit data and personal configuration files are intentionally absent from Git.
