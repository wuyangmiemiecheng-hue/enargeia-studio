# Contributing to Enargeia

A small reproducible shot is one of the best contributions you can make. Tell us which frame you expected to see, which frame appeared, and whether pausing or switching views changed the result.

[Build locally](docs/build.md) · [How the parts fit](docs/architecture.md) · [Benchmark method](docs/benchmarks/README.md) · [Report a security issue privately](SECURITY.md)

## Pick the right channel

- For a regression, include the last working version and the first affected version. Use a clean sample or a minimal scene you can share.
- For a workflow idea, describe the shot, the action you take today and what should happen instead. Include a sketch if it will help.
- For a translation, edit a guide under `docs/i18n`. Check its language links and keep numbers, licensing language and measured limitations in sync with the English README.
- For a suspected vulnerability, follow [SECURITY.md](SECURITY.md). Keep details out of public issues, commits and pull requests.

## Develop on Windows

Fork the repository, clone your fork and create a short-lived branch such as `fix/loop-endpoint`. Follow the [Windows build instructions](docs/build.md) for the pinned toolchain. From the repository root, run the checks relevant to your changes.

```powershell
npm ci
npm run verify
npm run check
npm test
npm run build
cargo test --locked --manifest-path packages/agents/Cargo.toml
cargo test --locked --manifest-path packages/updater/Cargo.toml
cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml
```

Use a separate test library and disposable project copies. Keep local account access and model calls out of unattended jobs. Label results from mocks, an installed desktop build and a live Blender process separately. Mention skipped tests and their prerequisites.

## Review by change type

| Area | Include with the pull request |
|---|---|
| Viewports and timeline | A 120-frame shot at 24 fps. Report paired frame changes, p95 gaps, loop endpoints, pause alignment and recording status. |
| Agent edits | Select A, send, switch to B. Check that only A changes. Test stale replies, interruption, undo and reopening. |
| Storage and exports | Use a separate data root. Attempt a move with an unavailable destination. Check recovery, the old copy, output collisions and the queued snapshot. |
| Interface | English and Simplified Chinese, light and dark, keyboard access, long paths, reduced motion and Windows scaling. |
| Dependencies | Update the matching lockfile, review source and distribution terms, regenerate notices and verify the installed resources. |

## Naming and review

Group each change around a behavior. For example, `fix(settings): preserve the selected tool path across tabs` tells a reviewer what to test. Keep behavioral changes separate from a version bump. Preserve the names of published installers, platform manifests and the sample project files.

- Use descriptive names for components, for example `WindowControls.tsx`. Pair behavior tests with their domain, such as `window-controls.test.tsx`.
- Give each new figure a subject, such as `frame-pacing.svg`. Document the units, scene, build and source data. Keep MP4 files in release assets.
- After editing the guides, run `python tools/check_guides.py`. It checks local paths, the nine entry pages and both generated charts. Check external links and visual layout separately.
- For [agent support](docs/agent-compatibility.md), describe sign-in, feature differences and installed-client evidence. Include a scoped change and resume test before labeling an integration verified.

## Code and review

Keep each pull request focused. Follow the surrounding TypeScript, Rust and Python conventions. Avoid hand-editing the vendored Liquid Glass sources. Update their upstream provenance and integrity checks together if a change is essential. Keep tests deterministic and give every failure a useful message. Never remove a stale-result check to make playback appear faster.

Explain how to reproduce the original behavior, why the fix works and how it can be rolled back. Do not include access tokens, local chat history, client media, personal file paths or an entire project archive. Scrub screen recordings frame by frame. Include the origin and permission for every asset you submit.

## Terms and conduct

Contribute material only if you have the right to share it under the applicable [component license](docs/licensing.md). Keep upstream notices intact. Discuss the work respectfully and avoid sharing private details about other contributors. The maintainer can close unsafe or abusive submissions.
