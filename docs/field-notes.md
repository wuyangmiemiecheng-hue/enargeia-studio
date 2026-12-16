# Engineering notes from one kitchen shot

[Home](../README.md) · [Architecture](architecture.md) · [Playback data](benchmarks/README.md)

This case study uses development builds through **0.1.11 RC6H2**. It describes experiments on one Windows workstation. Each experiment addresses a different failure a camera operator might notice.

## 1. The playhead reached the last frame. Did the audience see it?

A five-second move at 24 fps contains 120 frames. A renderer can keep two views in sync while skipping exactly the same frame on both sides. Counting matching labels would miss the error.

In a historical R10 diagnostic, F120 was targeted across 36 dual-view wraps and was never painted. Five requests did not leave before the next cycle. The other 31 returned after the cycle changed. Accepting those late replies would have put out-of-date images on screen.

The later design retains identity and version checks, bounds preview storage and tracks the last and first frames as a pair at a wrap. Smooth playback can skip intermediate samples. Frame inspection waits for each requested image. The later ten-window study observed 58 complete transitions, including ten in one continuous 53-second test. The run mixes differed. These figures document an observed failure and a follow-up check, not a population-wide success rate.

**Reproduce the check.** In a disposable 120-frame shot, record frame requests, both paints, the playhead and the loop counter. Match each completed F120 to the next F001. Repeat during screen capture and under other load. Report time to first visible change separately from steady playback.

## 2. What happens if the artist selects another object?

In the installed kitchen test, a reference at F060 targeted the object named `Tall_03`. While the operation was pending, the workspace moved to F061, swapped views and changed selection. The write still targeted the referenced object.

A stable identifier and scene revision give the host a way to check what the proposal refers to. A queued request can become stale after an earlier edit. In that case the draft should remain recoverable. Reopen the scene and inspect the changed material before treating a model reply as a completed edit.

## 3. Can the artist keep working during a render?

The HD and UHD jobs captured the original scene before a color edit and before the working width changed to 800 pixels. Both outputs retained their queued dimensions and contained 120 frames at 24 fps. A sample on frame 60 produced RGB values of (113, 96, 86) for HD and (113, 95, 85) for UHD. A later live-scene comparison gave (97, 104, 98).

That spot check is consistent with snapshot isolation. It does not certify every pixel. The recovery test retained 117 unaffected HD frames and all 120 UHD frames. Check a repair by comparing unaffected file hashes, decoding the composed video and reopening the source project.

## 4. How much context does a scene question need?

One scene contained 7,000 independent meshes and one camera. Its serialized object table occupied 2,180,903 bytes. A bounded selection of 128 entries plus the question fit into 40,976 bytes. A read-only answer identified the correct object count, selected panel and camera in that trial. The two payloads contain different information. Treat these as byte measurements, not token costs or an accuracy score.

Navigation in the same large scene averaged 10.533 visible changes/s. Compact model context helped the question fit. It did not remove viewport costs.

## Reading the evidence

- [Setup and measurement scripts](benchmarks/README.md) document the clock, denominators, aggregate data and limitations.
- [Scope and known issues](known-issues.md) separates observations from work still to verify.
- [Contributing](../CONTRIBUTING.md) explains how to share a reproducible report without sharing an account or client scene.
