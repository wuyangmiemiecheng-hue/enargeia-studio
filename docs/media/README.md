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

### 1.1 interface previews

![Dark workspace](workspace-overview.png)

![Light workspace](workspace-light.png)

![Settings navigation and return](settings-navigation.gif)

The React components ran in Chromium with simulated desktop responses. The two viewports use stills rendered from Kitchen-A. The settings demonstration combines component captures with a pointer overlay. Use installed Windows builds to verify title-bar behavior, network access and timing.

## Media archive

The older Windows session shows a Simplified Chinese interface.

| Asset | Origin and presentation |
|---|---|
| [Application mark](workbench.svg) | Existing project SVG. Distinct from the Blender Foundation logo. |
| [Opening](intro.gif) | 820 × 410, 41 GIF frames with a reading pause. The linked H.264 MP4 is 1440 × 720 at 60 fps, 123 frames, silent. |
| [Dual view](dual-view.gif) | Historical 0.1.11 RC6H2 playback recording, 98–103 seconds, converted to 12 fps GIF. |
| [Camera output](output.gif) | Historical 0.1.11 RC6H2 HD output, 120 source frames over five seconds, reduced to 640 pixels wide at 10 fps for the README. |

These previews illustrate composition and workflow. For timing data use the [instrumented runs](../benchmarks/README.md). Original recordings, third-party photos and client files are not required to run the application. Artwork, sample scenes and preview media are excluded from the root MIT grant. Contact the maintainer before redistributing them.


## Camera review

![Free and camera views during playback](dual-view.gif)

## Five-second result

![Camera output from Kitchen-A](output.gif)

[Dual view MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/dual-view.mp4) · [1080p MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/kitchen-hd.mp4) · [4K MP4](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/kitchen-uhd.mp4)

## Distribution

The maintainer has authorized the inclusion of Kitchen-A, Kitchen-B and their demonstration images and videos with Enargeia. These self-contained samples are separate from the application code license. No external stock photographs or customer projects are required.
