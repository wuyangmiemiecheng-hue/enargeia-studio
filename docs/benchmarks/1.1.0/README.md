# A camera move under three workloads

**Enargeia 1.0.0 and 1.1.0 · 17 December 2026 · one Windows desktop**

With screen recording off, the two builds showed 23.756 and 23.733 visible changes per second over 90 seconds each. While recording, the rates were 23.578 and 23.200. The small differences between builds on an idle timeline do not demonstrate a speedup. A render in another project had a larger effect. For checking the timing of a five-second shot, finish or pause background work first. Use **Inspect frames** to review each pose.

![Dual-view changes per second](dual-view.svg)

## Individual passes

Each opening rate covers the first five seconds. The long run checks ten loops in a separate 1.1 session. Paired views refer to the free view and the camera view. Gaps are measured between changes in camera content.

| Build | Load | Pass | s | First 5 s · /s | All · /s | p95 ms | Max ms | Pair errors | Label errors | Wraps seen / attempted |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1.0.0 | quiet | 1 | 30 | 21.6 | 23.6 | 47.7 | 81.7 | 0 | 0 | 5/5 |
| 1.0.0 | quiet | 2 | 30 | 23.0 | 23.833 | 44.0 | 137.4 | 0 | 0 | 6/6 |
| 1.0.0 | quiet | 3 | 30 | 23.0 | 23.833 | 43.9 | 114.2 | 0 | 0 | 6/6 |
| 1.0.0 | recorded | 1 | 30 | 20.0 | 23.367 | 54.1 | 98.6 | 0 | 0 | 5/5 |
| 1.0.0 | recorded | 2 | 30 | 22.2 | 23.733 | 48.3 | 75.9 | 0 | 0 | 6/6 |
| 1.0.0 | recorded | 3 | 30 | 21.6 | 23.633 | 47.5 | 73.8 | 0 | 0 | 6/6 |
| 1.0.0 | render | 1 | 30 | 7.4 | 9.767 | 178.2 | 252.0 | 0 | 0 | 5/5 |
| 1.0.0 | render | 2 | 30 | 22.0 | 23.667 | 47.6 | 75.9 | 0 | 0 | 5/5 |
| 1.0.0 | render | 3 | 30 | 22.2 | 23.733 | 46.6 | 74.8 | 0 | 0 | 5/5 |
| 1.1.0 | quiet | 1 | 30 | 21.4 | 23.567 | 47.9 | 83.3 | 0 | 0 | 5/5 |
| 1.1.0 | quiet | 2 | 30 | 22.8 | 23.767 | 44.0 | 99.1 | 0 | 0 | 6/6 |
| 1.1.0 | quiet | 3 | 30 | 23.2 | 23.867 | 44.1 | 54.0 | 0 | 0 | 6/6 |
| 1.1.0 | recorded | 1 | 30 | 18.4 | 23.067 | 56.6 | 91.1 | 0 | 0 | 5/5 |
| 1.1.0 | recorded | 2 | 30 | 19.0 | 23.167 | 55.8 | 88.5 | 0 | 0 | 6/6 |
| 1.1.0 | recorded | 3 | 30 | 20.6 | 23.367 | 53.0 | 76.2 | 0 | 0 | 6/6 |
| 1.1.0 | render | 1 | 30 | 16.8 | 21.9 | 80.7 | 128.0 | 0 | 0 | 5/5 |
| 1.1.0 | render | 2 | 30 | 21.4 | 23.567 | 47.8 | 85.0 | 0 | 0 | 5/5 |
| 1.1.0 | render | 3 | 30 | 16.6 | 21.933 | 74.0 | 127.6 | 0 | 0 | 5/5 |
| 1.1.0 | loops | 1 | 53 | 20.4 | 23.66 | 47.3 | 104.1 | 0 | 0 | 10/10 |

![95th percentile of camera changes](frame-gaps.svg)

## Pausing on a frame

During 20 rapid pause tests without an added delay on 1.1, the 95th percentile of time to the next UI refresh was 7.8 ms. Alignment to the final painted frame took 82.6 ms at p95 and 104.9 ms at most. Six separate stress checks added 50, 100 or 200 ms of delay to the RPC or camera path. The longest observed alignment was 486.8 ms. These injected delays are diagnostic conditions. They are excluded from the interactive comparison above. [Pause samples](pause.csv)

## Measurement method

- Kitchen-A, Shot.01, frames 1–120 at 24 fps. Each view writes 960 × 540 pixels. Reference sample SHA-256 is 393456f31dfd6ece6ee7a829c2c24032c9eb776e1d47f7b154fa19c51a386c48.
- Windows 10 Pro build 19045, 125% scaling, Intel Core i5-14600K, GeForce RTX 3060, driver 581.80, WebView2 158.0.4370.61, Blender 5.2.4 LTS. Separate NSIS test registrations kept the installed payloads and libraries apart. The 1.0.0 and 1.1.0 executables matched their respective installers. The candidate build was 6559c4c.
- The accepted sessions ran sequentially. Capture off covered 1.0 then 1.1. Rendering covered 1.0 then 1.1. The long loop ran on 1.1. Synchronized capture sessions ran on 1.0 then 1.1. An initial 1.1 capture spanned just 89.53 seconds of a planned 90 seconds. An initial 1.0 capture overlapped a separate window test. Both preliminary sessions are excluded from the capture comparison. Two further pairs of rendering runs followed synchronized capture, in the order 1.1, 1.0, 1.0, 1.1. The repeat waited for the capture callback and checked frame timestamps on both sides of every pass.
- Each quiet or recorded session has one first pass followed by two repeats in the same running application. Passes share cache state. Windows Graphics Capture recorded only the application window, resized to 960 pixels wide and encoded with FFmpeg/libx264. Rendering used three independently launched 30-second playback windows per build. A 120-frame render started in another sample project immediately before playback. It could finish before the end of the window. The first and last frame write times vary between runs. These windows mix simultaneous playback and rendering with subsequent playback alone. See [render progress](render-progress.csv) for PNG modification times in milliseconds relative to each playback command.
- The observer tracks actual Canvas2D writes. Each camera sample combines an embedded frame index with a sparse pixel digest. Count the first sample and each subsequent sample whose index and digest both changed since the previous write. An undetected pixel change is possible. Writes can occur between display refreshes. These observations describe the application. The physical display refresh rate was outside the scope of this test.
- For each paint, compare the frame index of both views and the transaction. On each animation-frame callback compare the timeline and both on-screen labels. A confirmed wrap needs indices 120 and 1 in order, both with matching labels at a refresh. The public table lists all observed backward transitions. Requests minus commits is a windowed counter difference. It can include work crossing a boundary and should not be interpreted as a precise physical drop count.
- All rates in the opening paragraph use total event count divided by observed seconds. Each displayed p95 is the nearest-rank percentile of consecutive change intervals within one pass. No per-pass percentiles are averaged. CPU is an approximate share of all logical processors over the sampled app process tree. RSS sums working sets including shared pages. GPU utilization and VRAM are device-wide. Two-second samples can miss brief peaks. Other desktop work, cache state, thermals and test instrumentation can affect the results.

## Reproduction

Run **python rebuild.py --check** here with Python 3.10 or later. Run without the flag to regenerate the summary and both SVGs. Inputs are numeric observations with local paths and session identifiers removed. The private raw traces are identified by SHA-256 in checks.csv.

[Changes in microseconds after Play](camera-changes.csv) · [Frame checks](checks.csv) · [Resource samples](resources.csv) · [Summary](summary.csv) · [Rebuild script](rebuild.py)

[Historical RC6H2 study](../README.md) · [Project guide](../../../README.md)
