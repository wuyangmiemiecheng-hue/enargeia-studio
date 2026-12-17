"""Regenerate the 1.1 camera study with Python 3.10+ and no network."""
import argparse
import csv
import io
import math
from pathlib import Path
from statistics import mean

ROOT = Path(__file__).resolve().parent
KEY = ('version', 'condition', 'pass')
SCENARIOS = {'quiet': 'Capture off', 'recorded': 'Capture on',
             'render': 'Rendering', 'loops': 'Long run'}


def read(name):
    with (ROOT / name).open(encoding='utf-8', newline='') as stream:
        return list(csv.DictReader(stream))


def key(row):
    return tuple(row[k] for k in KEY)


def percentile(values):
    return sorted(values)[math.ceil(len(values) * .95) - 1]


def summarize():
    """Use a nearest-rank percentile of consecutive changes within each pass."""
    events, counters = {}, {}
    for row in read('camera-changes.csv'):
        events.setdefault(key(row), []).append(int(row['time_us']))
    for row in read('resources.csv'):
        counters.setdefault(key(row), []).append(row)
    checks = read('checks.csv')
    if not checks or len(checks) != len(events) or set(events) != set(counters):
        raise ValueError('Unequal measurement groups')
    rows = []
    for raw in checks:
        case = key(raw)
        times = events[case]
        load = counters[case]
        duration = int(raw['seconds'])
        gaps = [(b - a) / 1000 for a, b in zip(times, times[1:])]
        if min(gaps) <= 0 or times[0] < 0 or times[-1] >= 1_000_000 * duration:
            raise ValueError(f'Invalid sample window {case}')
        opening = sum(t < 5_000_000 for t in times)
        first = [g for g, t in zip(gaps, times[1:]) if t < 5_000_000]
        rows.append({
            **{k: raw[k] for k in KEY}, 'seconds': duration,
            'changes': len(times), 'changes_per_s': round(len(times) / duration, 3),
            'opening_changes': opening, 'opening_per_s': round(opening / 5, 2),
            'opening_p95_ms': round(percentile(first), 2),
            'p95_gap_ms': round(percentile(gaps), 2), 'max_gap_ms': round(max(gaps), 2),
            'requests_minus_commits': int(raw['requests']) - int(raw['commits']),
            **{k: int(raw[k]) for k in ['wrong_pairs', 'wrong_labels', 'confirmed', 'wraps']},
            'tree_cpu_mean_pct': round(mean(float(p['tree_cpu']) for p in load), 2),
            'peak_rss_mib': max(float(p['tree_rss_mib']) for p in load),
            'gpu_mean_pct': round(mean(float(p['gpu_percent']) for p in load), 1),
            'gpu_used_mib_peak': max(int(p['device_used_mib']) for p in load)
        })
    return rows


def chart(rows, metric, title, suffix):
    """Keep each pass visible. Each pair of bars shares a zero baseline."""
    records = {key(x): x[metric] for x in rows}
    groups = [(c, p) for c in SCENARIOS for p in ('1', '2', '3')
              if any(k[1:] == (c, p) for k in records)]
    high = max(24, math.ceil(max(records.values()) / 4) * 4)
    height = 150 + len(groups) * 62
    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 880 {height}" role="img" aria-labelledby="label desc">',
        f'<title id="label">{title}</title>',
        '<desc id="desc">Kitchen-A dual view on a Windows 10 machine. See summary.csv for exact results.</desc>',
        '<style>text{font:15px system-ui,sans-serif;fill:#d4dfed}.title{font-size:23px;font-weight:bold}.small{font-size:13px;fill:#a8bacf}</style>',
        '<rect width="100%" height="100%" rx="16" fill="#101927"/>',
        f'<text class="title" x="26" y="37">{title}</text>',
        '<text x="26" y="64" class="small">Kitchen-A  /  Shot.01  /  2 × 960 × 540  /  24 fps timeline</text>',
    ]
    colors = {'1.0.0': '#98b1d3', '1.1.0': '#56d5c5'}
    for n, (v, color) in enumerate(colors.items()):
        x = 644 + n * 105
        lines.append(f'<circle cx="{x}" cy="55" r="6" fill="{color}"/><text x="{x+15}" y="60">{v}</text>')
    for k in range(5):
        x = 212 + 133*k
        lines.append(f'<path d="M{x} 99 V{height-44}" stroke="#2c3c50"/><text x="{x}" y="92" class="small" text-anchor="middle">{high*k/4:g}</text>')
    for i, (case, rep) in enumerate(groups):
        y = 113 + i*62
        lines.append(f'<text x="26" y="{y+19}">{SCENARIOS[case]} · {rep}</text>')
        for j, (ver, color) in enumerate(colors.items()):
            val = records.get((ver, case, rep))
            if val is None:
                continue
            width = round(532 * float(val) / high, 1)
            top = y + j*21
            lines += [f'<rect x="212" y="{top}" width="{width}" height="13" rx="3" fill="{color}"/>',
                      f'<text x="{222+width}" y="{top+12}" class="small">{val:g} {suffix}</text>']
    lines.append(f'<text x="26" y="{height-20}" class="small">Windows 10 · RTX 3060 · capture passes shared a session per build and mode · no cross-pass averaging of percentiles</text>')
    return '\n'.join(lines + ['</svg>', ''])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    rows = summarize()
    data = io.StringIO()
    writer = csv.DictWriter(data, fieldnames=list(rows[0]), lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
    files = {'summary.csv': data.getvalue(),
             'dual-view.svg': chart(rows, 'changes_per_s', 'Visible camera changes per second', '/s'),
             'frame-gaps.svg': chart(rows, 'p95_gap_ms', '95th percentile of camera change intervals', 'ms')}
    for name, value in files.items():
        path = ROOT / name
        if args.check:
            if path.read_text(encoding='utf-8') != value:
                raise ValueError(f'Unexpected content in {name}')
        else:
            path.write_text(value, encoding='utf-8', newline='\n')
    print(f'{len(rows)} windows, {sum(r["changes"] for r in rows)} observed changes')


if __name__ == '__main__':
    main()
