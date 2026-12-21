# Tested scope and known issues

[Home](../README.md) · [Performance study](benchmarks/README.md) · [Roadmap](roadmap.md)

## 1.2 attachment boundaries

- A local copy, a successful preview and a correct answer are different checks. Follow the [file support table](chat-attachments.md) when interpreting source details. Verify OCR against the page and inspect the original scene before relying on extracted mesh bounds.
- A long text may reach the model as excerpts. Search and request missing ranges where the client supports further reads. The optional Claude Code adapter does not offer the on-demand read tool and still needs an installed, signed-in Windows test.
- Ordinary ZIP files have a built-in reader. Encrypted or ambiguous archives can remain excluded originals. The optional 7z and RAR path requires a local 7-Zip installation. Format support varies by decoder.
- A revocation applies to the selected reference. It cannot recall content already sent. Review [what stays on disk](data-handling.md) before sharing a project or moving a library.

## 1.1 compatibility notes

- The standard update checker looks up metadata and opens the [official release page](windows-updates.md) on request.
- Test the unified title bar on your Windows version and scaling settings. Use Win + Arrow for keyboard snapping. Window behavior can vary by OS and WebView2 version.
- The [two agents](agent-compatibility.md) have different feature and test coverage. Keep the original client for an existing conversation.

### Candidate checks on Windows 10

The 1.1.0 candidate ran on Windows 10 build 19045 with two displays at 125% scaling. Native pointer input moved the window. The three controls, double-click on empty space, dialog focus and the unsaved-project guard were exercised. The higher scale checks used WebView overrides. Mixed system DPI, physical resizing after Snap, Windows 11 Snap Layouts and the system IME candidate window still need coverage.

The installer payload was exercised under separate NSIS test registrations, including an upgrade from a 1.0.0 test installation. Clean-account testing with the untouched installer and a full removal cycle remain outstanding. The local builds are unsigned. Keep a restorable backup. See the [playback and pause measurements](benchmarks/1.1.0/README.md) for capture overhead and delayed frame alignment.

## Historical engineering baseline

**0.1.11 RC6H2, 16 December 2026.** The internal review covered builds and harnesses at different stages. The checklist is a record of evidence coverage. It is not a probability of success, a regression-free guarantee or a v1.0 test report.

| Group | Total | Passed | In progress | Retest | Failed | Blocked |
|---|---:|---:|---:|---:|---:|---:|
| Original workflows | 36 | 13 | 17 | 2 | 1 | 3 |
| Controls | 45 | 38 | 6 | 1 | 0 | 0 |
| R11 regressions | 28 | 19 | 4 | 3 | 1 | 1 |
| Total | 109 | 70 | 27 | 6 | 2 | 4 |

### Observed limits

| Symptom | Condition | Practical response |
|---|---|---|
| Slow viewport navigation | T34. 7,001 independent objects, 10.533 visible changes/s. Mixed-load dual playback was 12.667 pairs/s in another run. | Try one view, stop screen capture and separate heavy renders from camera review. |
| Delayed alignment after pause | R11 checklist entry. Up to 114.2 ms in normal trials and 418 ms with injected delay, above the 300 ms target. | Wait for the image and frame display to settle before saving a reference. |
| Conversation is visible locally but missing from a folder | Continuation and a second conversation have evidence. Official desktop folder grouping after a restart remains unconfirmed. | Keep the existing thread and account. Check the linked conversation information before creating a replacement. |
| Old paths remain after moving a library | Linked textures, old threads, backup copies and provider data may still use the original location. | Keep the original paths until you have checked the project, old conversation and recovery. |

### Additional verification

Cross-display scaling, native drag-and-drop, IME composition, fresh Windows installations, account changes, genuine power loss and a full disk were not fully covered together. The historical installer was unsigned. Consult the [actual release](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) for the signature status and tests of the file you are installing. Report reproducible issues with a minimal scene and no private data.
