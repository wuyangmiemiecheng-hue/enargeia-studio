# How evenly can you preview a camera move?

[Compare installed 1.0.0 and 1.1.0 builds on Windows](1.1.0/README.md)

**Historical baseline · 0.1.11 RC6H2 · 16 December 2026**<br>
These measurements describe one installed Windows build during development of v1.0. The results refer only to that historical build. The newer study uses separate measurements for both releases.

For a five-second kitchen shot, the two views stayed aligned through **58 observed loop boundaries**. The first dual-view pass averaged **23.900 changes/s** without window capture. While recording, its opening five seconds averaged **12.4 changes/s**. If the opening move looks uneven, preview it once with capture off. Use frame inspection to check framing at a specific point.

[Playback summary](playback.csv) · [One-second counts](per-second.csv) · [Reproduction script](reproduce.py) · [Figure source](plot_playback.py)

## What the first five seconds reveal

![First and repeat dual-view passes. The first five seconds averaged 23.4 changes per second without capture and 12.4 with capture. On repeat those rates were 23.8 and 20.0.](playback.svg)

The first pass with capture rose from 62 changes over the first five seconds to 556 over the next 25 seconds, or **22.24/s**. Its 30-second average of 20.600/s hides the slow opening. On the repeat pass the first five seconds reached 100 changes. The two trials per condition cannot isolate a cache effect from other system activity.

## Should I record one view or both?

![The opening and full-run rates for first and repeat passes with one or two views. During capture, the first five seconds averaged 23.6 changes per second with only the camera and 12.4 with both views.](opening-window.svg)

During the first five seconds of window capture, the camera-only run showed **118 changes** and the dual-view run showed **62**. Over the full 30 seconds the corresponding rates were **23.833/s** and **20.600/s**. For a short recording intended to show the camera move, try the camera alone. Keep the second view open when you need to judge the camera path against scene geometry.

Each bar represents a measurement on the same kitchen scene. The left panel uses seconds 0–4 of the runs in the right panel. These are overlapping windows. The slightly higher first-pass result for a single view with capture comes from one pair of trials and does not establish a performance benefit.

## Can two views agree and still stutter?

![First dual-view pass. Without capture, P95 and maximum camera gaps were 43.3 and 72.2 ms. With recording they were 81.2 and 153.3 ms. With rendering and UI activity they were 141.7 and 199.9 ms.](frame-pacing.svg)

The three runs above logged **1,487 paired updates** and **zero mismatched pairs**. A correct pair tells you both views show the same moment. To judge smoothness, look at how long the previous image stayed on screen.

At 24 fps, one frame spans about **41.7 ms**. Under mixed load the 95th percentile of the gaps between changed camera paints reached **141.7 ms**, about **3.4 frame periods**. The longest gap approached a fifth of a second. Try reviewing the camera move before starting a render.

The mixed run lasted 12 seconds and also included UI automation. The other two ran for 30 seconds each. Longer trials have more opportunities to record an extreme value. The chart uses the published gap values from the summary CSV. The one-second counts alone cannot recover individual paint times.

## Test setup

| Component | Setting |
| --- | --- |
| System | Windows 10 Pro x64, build 19045, 125% display scaling |
| Graphics and runtime | NVIDIA GeForce RTX 3060, WebView2 159, Blender 5.2.4 |
| Shot | Kitchen-A, Shot.01, frames 001–120 at 24 fps, loop enabled |
| Canvases | Camera only or scene plus camera, each 960 × 540 |
| Timing | First pass, then repeat in the same test library. Each window starts at the play event. |
| Capture | Windows.Graphics.Capture on the app window. A separate 12-second run had rendering and other UI automation active. |

### Playback results

| Workload | Pass | Seconds | Camera changes | Changes/s | Lowest 1 s | P95 gap, ms | Longest gap, ms | Wraps confirmed |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dual | First | 30 | 717 | 23.900 | 21 | 43.3 | 72.2 | 6/6 |
| Dual | Repeat | 30 | 719 | 23.967 | 23 | 44.0 | 66.5 | 6/6 |
| Dual + capture | First | 30 | 618 | 20.600 | 9 | 81.2 | 153.3 | 6/6 |
| Dual + capture | Repeat | 30 | 694 | 23.133 | 18 | 58.2 | 88.1 | 6/6 |
| Camera only | First | 30 | 710 | 23.667 | 18 | 47.8 | 82.3 | 5/5 |
| Camera only | Repeat | 30 | 720 | 24.000 | 24 | 43.2 | 48.3 | 6/6 |
| Camera + capture | First | 30 | 715 | 23.833 | 21 | 44.8 | 82.5 | 5/5 |
| Camera + capture | Repeat | 30 | 718 | 23.933 | 22 | 47.0 | 67.7 | 6/6 |
| Dual loop test | First | 53 | 1,268 | 23.925 | 20 | 43.5 | 70.6 | 10/10 |
| Dual + mixed load | First | 12 | 152 | 12.667 | 9 | 141.7 | 199.9 | 2/2 |

The dedicated **10/10** loop test is included in the **58/58** total. The ten windows cover 305 seconds. A loop counts only when the transition occurs inside the window. The mixed-load run combined a render with other UI activity, so its slowdown cannot be assigned to rendering alone.

### What changed between builds

The earlier R10 RC7 build delivered 638 and 644 changes in matching 30-second dual-view runs using the same sample file. RC6H2 delivered 717 and 719, a relative increase of **12.4%** and **11.6%**. These are descriptive comparisons on one setup. The runs took place at different times with uncontrolled background activity.

The playback scheduler in RC6H2 keeps a bounded cache of image pairs for the current playback sequence. It presents the last pair before moving to the next loop, then requests the first pair. A late response from an obsolete camera or project must still be discarded. In the first dual-view pass, 597 of 717 commits reported cache hits. The maximum reported frame cache size was **474.61 MiB**, consistent with 120 pairs of 960 × 540 four-byte images. This metric excludes other application memory and GPU allocations.

## Where the build fell short

Two acceptance items failed. The wider checklist combined multiple R11 builds and test environments. Of its 109 items, 70 passed, 27 were in progress, 6 awaited retesting, 2 failed and 4 were blocked.

- **T34 · Interactive navigation and load.** The RC6H2 navigation test used 7,001 objects with 7,000 distinct meshes. It recorded 169 changes in 16.0444 s, or **10.533/s**, with a P95 gap of 103.4 ms. The moving viewport measured 840 × 400. This is a separate navigation workload. The kitchen playback results cannot predict large-scene orbit performance.
- **R11 · Pause alignment.** All 52 pauses retained the selected frame, but four missed the 300 ms alignment goal. The slowest UI feedback was 11.8 ms. The user can see the button change before Blender has finished aligning the scene for a precise frame reference.

| Added delay | Pauses | Maximum time to align | Over 300 ms |
| ---: | ---: | ---: | ---: |
| 0 ms | 40 | 114.2 ms | 0 |
| 50 ms | 4 | 160.0 ms | 0 |
| 100 ms | 4 | 272.7 ms | 0 |
| 200 ms | 4 | 418.0 ms | 4 |

The delay tests add latency to either the request path or camera path. They exercise an artificial stress condition. The maximum of four trials does not estimate the frequency of delays in everyday use.

## Measurement rules

1. Keep events at or after the play event and strictly before the end of the measurement window. Count the first camera paint. Count each subsequent camera paint only when both its frame number and sampled pixel digest differ from the immediately preceding paint. A digest samples pixels and can miss subtle changes.
2. Divide the count by elapsed seconds. The time series uses consecutive one-second bins. A frame crossing a bin boundary can give an individual bin 25 changes even when the project rate is 24 fps.
3. Compute P95 from the gaps between consecutive changed camera paints using nearest rank. In the CSV, target-to-paint time starts at the requested frame event and ends at application paint. It excludes physical display latency.
4. For each commit, check that each required canvas has the expected frame number and size. Check the visible timeline and viewport labels at animation callbacks. The traces contained zero mismatched pairs and zero mismatched readouts.
5. At every backwards frame transition, check for adjacent commits of 120 then 1. Require a matching UI sample after each commit and before the next one. This checks observed transitions only. A correct wrap can coexist with skipped intermediate frames in smooth playback.

## Reproduce the calculations

Use Python 3.10 or newer. The script uses the standard library and runs offline. From this directory, verify the published rates, one-second minima and totals with the following command.

```sh
python reproduce.py
python -B plot_playback.py --check
```

The second command checks that the two comparison figures match the CSV files. Run `python -B plot_playback.py` to regenerate [opening-window.svg](opening-window.svg) and [frame-pacing.svg](frame-pacing.svg). Keep the original historical tables together. Store a later build’s measurements separately.

The public tables contain only aggregate measurements. They do not contain enough information to independently reconstruct paint intervals or verify individual frame identities. Maintainers who have the private R11 archive can supply its extracted `source` directory and a **new** output directory.

```sh
python reproduce.py --source /path/to/unpacked/source --out ./recomputed
```

This mode checks the recorded executable and fixture digests against the installation manifest, recalculates ten playback windows from the event traces, and compares both generated CSVs to the published files. It also prints the older baseline, pause summaries, navigation calculation and acceptance counts. It does not launch Blender or collect new measurements.

For a new release, rerun the same shot and capture conditions against the actual packaged build. Record the build identifier, sample digest, viewport dimensions, timing method and concurrent load. Keep a separate row for every trial, including failed runs. Publish only reviewed summaries and keep the historical build label attached to these results.
