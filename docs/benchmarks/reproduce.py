"""Check aggregate arithmetic or rebuild the 0.1.11 RC6H2 measurements offline.

Python 3.10+, standard library only. No device, account or network access.
"""
import argparse
import csv
import json
from collections import Counter
from math import ceil
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUNS = {"quiet": 30, "recorded": 30, "loops": 53, "rendering": 12}
TRIALS = ("dual-0", "dual-1", "single-0", "single-1")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def load(file):
    return json.loads(file.read_text(encoding="utf-8-sig"))


def read_table(file):
    with file.open(encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f))


def write_table(file, rows):
    with file.open("x", encoding="utf-8", newline="") as f:
        writer = csv.DictWriter(f, list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def p95(values):
    return round(sorted(values)[ceil(0.95 * len(values)) - 1], 2)


def changes(trace, start, stop):
    times = []
    prev = None
    for t, view, frame, digest, *_ in trace["paints"]:
        if view != "camera" or not start <= t < stop:
            continue
        if prev is None or (frame != prev[0] and digest != prev[1]):
            times.append(t)
        prev = frame, digest
    return times


def measure(file, run, trial, seconds):
    d = load(file)
    start = d["play"]
    stop = start + 1000 * seconds
    check(d["end"] >= stop and not d["errors"], f"Incomplete {run}/{trial}")
    views = ["camera", "scene"] if trial.startswith("dual") else ["camera"]
    paints = {v: [p for p in d["paints"] if p[1] == v] for v in views}
    frames = d["frames"]
    check(all(len(p) == len(frames) for p in paints.values()), "Unpaired traces")
    raf = [row for row in d["raf"] if start <= row[0] < stop]
    check(raf, "No UI samples")
    label_errors = sum(len(r) != len(views) + 2 or len(set(r[1:])) != 1 for r in raf)
    indices = [i for i, f in enumerate(frames) if start <= f["painted"] < stop]
    wrong, wraps, confirmed = 0, 0, 0
    elapsed = []
    seen = set()
    for i in indices:
        f = frames[i]
        check(f["time"] <= f["sent"] <= f["arrived"] <= f["ready"] <= f["painted"],
              "Frame timestamps out of order")
        elapsed.append(f["painted"] - f["time"])
        if any(p[i][2] != f["frame"] or p[i][4:] != [960, 540] for p in paints.values()):
            wrong += 1
            continue
        until = frames[i + 1]["painted"] if i + 1 < len(frames) else stop
        if any(f["painted"] <= t < until and labels == [f["frame"]] * (len(views) + 1)
               for t, *labels in raf):
            seen.add(i)
    for i, j in zip(indices, indices[1:]):
        a, b = frames[i]["frame"], frames[j]["frame"]
        if b < a:
            wraps += 1
            confirmed += int((a, b) == (120, 1) and i in seen and j in seen)
    times = changes(d, start, stop)
    gaps = [b - a for a, b in zip(times, times[1:])]
    bins = Counter(int((t - start) // 1000) for t in times)
    counts = [dict(run=run, trial=trial, second=k, changes=bins[k]) for k in range(seconds)]
    return dict(run=run, trial=trial, seconds=seconds,
                targets=sum(start <= t["time"] < stop for t in d["targets"]),
                commits=len(indices), changes=len(times), changes_per_s=round(len(times) / seconds, 3),
                min_1s=min(bins[k] for k in range(seconds)), p95_gap_ms=p95(gaps),
                max_gap_ms=round(max(gaps), 2), p95_target_to_paint_ms=p95(elapsed),
                cache_hits=sum(frames[i]["cache"] for i in indices),
                peak_cache_mib=round(max(frames[i]["cacheBytes"] for i in indices) / 2**20, 2),
                wrong_pairs=wrong, wrong_readouts=label_errors, wraps=wraps, confirmed=confirmed), counts


def trials():
    for run, seconds in RUNS.items():
        for trial in (TRIALS if seconds == 30 else TRIALS[:1]):
            yield run, trial, seconds


def private_checks(src):
    base = src / "docs/dev/evidence/R11"
    manifest = load(base / "install-RC6H2.json")
    check(manifest["tag"] == "RC6H2" and manifest["version"] == "0.1.11", "Build changed")
    files = manifest["files"]
    rows, bins = [], []
    for run, trial, seconds in trials():
        folder = base / "performance" / run
        b = load(folder / "build.json")
        check(b["seconds"] == seconds and b["exe"] == files["blender-workbench-r11.exe"].lower()
              and b["sample"] == files["Kitchen-A.blend"].lower(), "Build or fixture mismatch")
        summary, counts = measure(folder / (trial + ".json"), run, trial, seconds)
        rows.append(summary)
        bins.extend(counts)

    old = base.parent / "R10/RC7alone"
    check(load(old / "build.json")["sample"] == files["Kitchen-A.blend"].lower(), "Fixture changed")
    for trial in TRIALS[:2]:
        d = load(old / (trial + ".json"))
        print("R10 RC7", trial, len(changes(d, d["play"], d["play"] + 30000)), "changes in 30 s")
    pauses = [s for run in ("quiet", "recorded")
              for s in load(base / "performance" / run / "stress.json")]
    check(len(pauses) == 52 and all(s["was"] == s["now"] == s["final"] and s["mismatches"] == 0
                                    for s in pauses), "Pause consistency failed")
    for delay in (0, 50, 100, 200):
        values = [s["align"] for s in pauses if s["ms"] == delay]
        print(f"{delay} ms delay: {len(values)} pauses, max {max(values):.1f} ms, "
              f"{sum(t > 300 for t in values)} over 300 ms")
    large = base / "RC6H2/large"
    fixture = load(large / "checks.json")["fixture"]
    check(fixture["objects"] == 7001 and fixture["distinctMeshes"] == 7000, "Fixture changed")
    d = load(large / "large-objects.json")["measurements"]
    a, b = d["events"][0], d["events"][-1]
    count = sum(a <= t <= b for t in d["changes"])
    print(f"Navigation: {count} changes / {(b-a)/1000:.4f} s = {1000*count/(b-a):.3f}/s")
    items = [i for doc in ("delivery-status", "r11-status")
             for i in load(src / "tests" / (doc + ".json"))["items"]]
    print("Acceptance:", dict(Counter(i["status"] for i in items)))
    print("Failed IDs:", [i["id"] for i in items if i["status"] == "失败"])
    return rows, bins


def verify(where):
    summary, counts = (read_table(where / name) for name in ("playback.csv", "per-second.csv"))
    expected = list(trials())
    check(len(summary) == len(expected) and len(counts) == sum(s for _, _, s in expected),
          "Unexpected number of trials or seconds")
    for row, (run, trial, seconds) in zip(summary, expected):
        key = run, trial
        check((row["run"], row["trial"]) == key and int(row["seconds"]) == seconds, key)
        group = [b for b in counts if (b["run"], b["trial"]) == key]
        check([int(b["second"]) for b in group] == list(range(seconds)), key)
        values = [int(b["changes"]) for b in group]
        rate = sum(values) / seconds
        check(min(values) == int(row["min_1s"]) and sum(values) == int(row["changes"])
              and round(rate, 3) == float(row["changes_per_s"]), key)
        print(f"{run:10} {trial:8} {sum(values):4}/{seconds} = {rate:.3f}/s")
    print("Confirmed / observed wraps:", sum(int(r["confirmed"]) for r in summary), "/",
          sum(int(r["wraps"]) for r in summary))
    return summary, counts


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--source", type=Path, help="Private R11 source folder with archived traces")
    p.add_argument("--out", type=Path, help="New directory for recomputed public summaries")
    args = p.parse_args()
    if args.source is None and args.out is None:
        verify(HERE)
    elif args.source is not None and args.out is not None:
        summary, counts = private_checks(args.source)
        args.out.mkdir(parents=True, exist_ok=False)
        write_table(args.out / "playback.csv", summary)
        write_table(args.out / "per-second.csv", counts)
        actual = verify(args.out)
        for result, name in zip(actual, ("playback.csv", "per-second.csv")):
            check(result == read_table(HERE / name), f"Results differ from {name}")
        print("Recomputed values agree with both published files.")
    else:
        p.error("Supply both --source and --out or neither")
