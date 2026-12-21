# Enargeia third-party components and notices

The original standalone desktop code uses the MIT license. The Blender Python API integration uses GPL-3.0-or-later. Third-party terms remain in force. See [licensing and credits](licensing.md).

- [Inventory](THIRD-PARTY-INVENTORY.json) covers 750 distinct package records, including development, test, build and optional dependencies.
- [Notices](THIRD-PARTY-NOTICES.txt) contains 351 distinct texts. Text hashes use UTF-8, LF line endings and trimmed outer whitespace.
- A version match indicates a locally available package. Its presence in this report does not establish that it ships in the installer.
- Cargo license metadata comes from locally available matching crates. Missing metadata and multi-license choices require review.

| Source | Locked or bundled | Matched locally | With notices | Unavailable locally |
| --- | ---: | ---: | ---: | ---: |
| npm | 213 | 132 | 132 | 81 |
| cargo | 536 | 536 | 495 | 0 |
| vendored | 1 | 1 | 1 | 0 |

## Interface components

Liquid Glass by Bilal Abdullah Gürşen uses the [upstream MIT license](../apps/desktop/src/components/liquid-glass/LICENSE). The source files listed in each included upstream manifest are checked against Git blob hashes for commit `ce60ac1563d41a28db965233eeb793e6608b7774`.

## Desktop npm dependencies

| Package | Version | Declared terms |
| --- | --- | --- |
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT |
| @tauri-apps/plugin-dialog | 2.9.0 | MIT OR Apache-2.0 |
| @ui-sdk/core | 0.1.0-beta.13 | Apache-2.0 |
| @ui-sdk/react | 0.1.0-beta.13 | Apache-2.0 |
| react | 19.2.8 | MIT |
| react-dom | 19.2.8 | MIT |
| scheduler | 0.27.0 | MIT |

## Windows x64 distribution

The [supplement manifest](../LICENSES/third-party/manifest.json) maps reviewed upstream notices to exact package versions and packaging tools. File hashes use LF line endings. The combined notices accompany the installer, including the NSIS, loader and plug-in terms.

- For alternatives, use the MIT option where offered, except where a separate Apache-2.0 selection is identified. Preserve all terms joined by AND, including the Unicode data terms in unicode-ident, both licenses in dpi, and both BSD and MIT in brotli.
- The generated notice text identifies the Apache-2.0 selections, bundled SQLite and independently acquired license texts. The convert_case package declares MIT in its metadata. Its upstream notice comes from a later commit because that crate predates a standalone license file.
- The x64 WebView2 loader in webview2-com-sys 0.38.2 matches [Microsoft.Web.WebView2 1.0.3650.58](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3650.58). The Rust wrapper and the loader carry separate notices.
- The [NSIS 3.13 distribution and source](https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/) and [Tauri NSIS utilities 0.6.1](https://github.com/tauri-apps/nsis-tauri-utils/releases/tag/nsis_tauri_utils-v0.6.1) supply installer components.

### MPL-2.0 source archives

Obtain the unmodified Rust sources directly below. Verify their SHA-256 hashes using the corresponding Cargo lockfile. The npm Lightning CSS packages listed in the inventory are build dependencies.

- [cssparser-0.29.6.crate](https://static.crates.io/crates/cssparser/cssparser-0.29.6.crate)
- [cssparser-macros-0.6.1.crate](https://static.crates.io/crates/cssparser-macros/cssparser-macros-0.6.1.crate)
- [dtoa-short-0.3.5.crate](https://static.crates.io/crates/dtoa-short/dtoa-short-0.3.5.crate)
- [option-ext-0.2.0.crate](https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate)
- [selectors-0.24.0.crate](https://static.crates.io/crates/selectors/selectors-0.24.0.crate)

## Local matches without separate notice files

These records are part of the cross-platform locks. The list excludes matches with reviewed supplements. Check the target dependency tree and review these packages again before shipping another platform.

| Source | Package | Version | Declared terms |
| --- | --- | --- | --- |
| cargo | block2 | 0.6.2 | MIT |
| cargo | dispatch | 0.2.0 | MIT |
| cargo | dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| cargo | dlopen2 | 0.8.2 | MIT |
| cargo | dlopen2_derive | 0.4.3 | MIT |
| cargo | libappindicator-sys | 0.9.0 | Apache-2.0 OR MIT |
| cargo | ndk | 0.9.0 | MIT OR Apache-2.0 |
| cargo | ndk-context | 0.1.1 | MIT OR Apache-2.0 |
| cargo | ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 |
| cargo | objc2 | 0.6.4 | MIT |
| cargo | objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-core-video | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-encode | 4.1.0 | MIT |
| cargo | objc2-exception-helper | 0.1.1 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-foundation | 0.3.2 | MIT |
| cargo | objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-javascript-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-osa-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-security | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | objc2-web-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| cargo | r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| cargo | tao-macros | 0.1.3 | MIT OR Apache-2.0 |
| cargo | wasip2 | 1.0.2+wasi-0.2.9 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wasip3 | 0.4.0+wasi-0.3.0-rc-2026-01-06 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wasm-encoder | 0.244.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wasm-metadata | 0.244.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wasmparser | 0.244.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 |
| cargo | winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 |
| cargo | wit-component | 0.244.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | wit-parser | 0.244.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cargo | zune-core | 0.4.12 | MIT OR Apache-2.0 OR Zlib |
| cargo | zune-jpeg | 0.4.21 | MIT OR Apache-2.0 OR Zlib |

## Scope and verification

Run `python tools/notices.py --check-windows` after the locked fetch to verify the Windows x64 normal and build dependency closure. The check uses offline Cargo metadata and requires the release inventory. It verifies notice coverage. The legal status of individual files requires separate review.

External tools such as Blender, Codex, MCP for Blender, FFmpeg, ffprobe and WebView2 retain their own terms. Review external tools, Python packages, system components and installer prerequisites separately.

Use `python tools/notices.py --write` in a clean checkout with matching packages to regenerate these reports. Run `python tools/notices.py` to scan the source tree or `python tools/notices.py --archive source.zip` to compare an archive to the current tree.

Check artwork, scene files, compressed content, build outputs and redistribution rights manually. Keep private projects, evidence and credentials outside public source archives.
