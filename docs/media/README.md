# Demo assets

**Enargeia · 显境**<br>
Let words become visible.

## Opening

[![Enargeia opening](intro.gif)](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4)

[Opening MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4) · [Project guide](../../README.md) · [Shot walkthrough](../quickstart.md)

The opening uses the desktop application's own blue room, orange camera path and keyframe. Its animation was rendered from the startup HTML and CSS, with the application underneath omitted. The MP4 preserves the 2.05-second sequence. The GIF holds the completed wordmark for an additional three seconds between loops. This asset illustrates the design. Measure startup latency from an installed build.

To watch it in the application, open **Settings → About → Replay opening**. The replay is confined to the identity panel and respects the system's reduced-motion preference.

## Follow a shot

Open the [sample scenes](../../examples/kitchen/README.md) side by side and review the same frame, then try a different focal length.

### One finish, matching views

![Oak and olive on the same kitchen door](finish-comparison.gif)

At 31 mm and frame 60, compare [Kitchen-A and Kitchen-B](../../examples/kitchen/README.md). All 47 meshes match by stable ID in geometry and transform. The third door changes from `Tall_03` to `Tall_03_Renamed`. Oak becomes Olive. The two files already contain these states.

### What the lens changes

![Fixed camera with different focal lengths](lens-preview.gif)

The camera stays at Shot.01 frame 60. The study renders 49 focal lengths between 24 and 50 mm, then plays the sequence back in reverse. Both studies are annotated Blender 4.3.2 Workbench renders of the sample files. Neither ran a model request or measured interactive performance.

### The installed 1.1 workspace

![Dark workspace](workspace-overview.png)

![Light workspace](workspace-light.png)

![Settings navigation and return](settings-navigation.gif)

![Connection checks with local identifiers masked](connections.png)

The 1.1.0 Windows candidate opened a disposable Kitchen-A copy at Shot.01, frame 60, 31 mm. The installed executable came from build `64fa9cd`. The test installation used separate NSIS registration and an isolated library. Its application and resources match the candidate installer byte for byte. The subsequent close-warning fix does not change these screens.

| Capture | Presentation |
|---|---|
| Dark and light workspaces | 1600 × 914 PNG, Windows 10 22H2 at 125% scaling |
| [Dark](titlebar-dark.png) and [light](titlebar-light.png) controls | 1600 × 78 crops from the application window |
| Connections | 1600 × 914 PNG with local paths, identifiers and sign-in details masked |
| Settings navigation | 900 × 676 GIF, 102 frames at 10 fps. The same window switches between Appearance, Connections, About and Playback. Local identifiers are masked. |

WebDriver operated the installed desktop. Windows Graphics Capture recorded the application window. These media show the interface and the detected tools on the test machine. No model submitted an edit during this recording. The maintainer provides these application captures for the project under the [asset terms](../licensing.md).

## Media archive

The camera output below comes from a historical Windows recording. The workspace and dual-view captures show the 1.1.0 candidate.

| Asset | Origin and presentation |
|---|---|
| [Application mark](workbench.svg) | Existing project SVG. Distinct from the Blender Foundation logo. |
| [Opening](intro.gif) | 820 × 410, 41 GIF frames with a reading pause. The linked H.264 MP4 is 1440 × 720 at 60 fps, 123 frames, silent. |
| [Dual view](dual-view.gif) | Installed Enargeia 1.1.0 candidate, Kitchen-A, both viewports during playback. Window capture, 960 × 548, 67 GIF frames. |
| [Camera output](output.gif) | Historical 0.1.11 RC6H2 HD output, 120 source frames over five seconds, reduced to 640 pixels wide at 10 fps for the README. |

These previews illustrate composition and workflow. For timing data use the [instrumented runs](../benchmarks/README.md). Original recordings, third-party photos and client files are not required to run the application. Artwork, sample scenes and preview media are excluded from the root MIT grant. Contact the maintainer before redistributing them.


## Camera review

![Free and camera views during playback](dual-view.gif)

## Five-second result

![Camera output from Kitchen-A](output.gif)

[Historical 1.0 dual view MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/dual-view.mp4) · [1080p MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/kitchen-hd.mp4) · [4K MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/kitchen-uhd.mp4)

## Distribution

The maintainer has authorized the inclusion of Kitchen-A, Kitchen-B and their demonstration images and videos with Enargeia. These self-contained samples are separate from the application code license. No external stock photographs or customer projects are required.
