"""Render the two historical playback comparisons. Python 3.10+, no packages."""
import argparse
from html import escape

from reproduce import HERE, check, verify

PAPER, GRID, TEXT, MUTED = "#101c2c", "#31465f", "#f3f8ff", "#b7cade"
TEAL, AMBER = "#63dddf", "#ffb273"


class Chart:
    def __init__(self, title, description, subtitle, height):
        self.lines = [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="960" height="{height}" '
            f'viewBox="0 0 960 {height}" role="img" aria-labelledby="title desc">',
            f'<title id="title">{escape(title)}</title>',
            f'<desc id="desc">{escape(description)}</desc>',
            f'<rect width="960" height="{height}" rx="18" fill="{PAPER}"/>',
            '<g font-family="Segoe UI, Inter, DejaVu Sans, sans-serif">',
        ]
        self.text(32, 43, title, 25, bold=True)
        self.text(32, 71, subtitle, 15, MUTED)
        self.text(928, 41, "R11  /  0.1.11 RC6H2", 14, MUTED, "end")
        self.line(32, 94, 928, 94)

    def text(self, x, y, value, size=15, color=TEXT, anchor="start", bold=False):
        weight = 600 if bold else 400
        self.lines.append(
            f'<text x="{x:.2f}" y="{y}" text-anchor="{anchor}" font-size="{size}" '
            f'font-weight="{weight}" fill="{color}">{escape(str(value))}</text>'
        )

    def line(self, x, y, xx, yy, color=GRID, width=1, dashed=False):
        dash = ' stroke-dasharray="5 5"' if dashed else ""
        self.lines.append(
            f'<path d="M{x:.2f} {y} L{xx:.2f} {yy}" stroke="{color}" '
            f'stroke-width="{width}"{dash}/>'
        )

    def bar(self, x, y, width, color):
        self.lines.append(f'<rect x="{x}" y="{y}" width="{width:.2f}" '
                          f'height="11" rx="3" fill="{color}"/>')

    def point(self, x, y, peak=False):
        if peak:
            self.lines.append(f'<path d="M{x:.2f} {y-8}l8 8-8 8-8-8z" fill="{AMBER}"/>')
        else:
            self.lines.append(f'<circle cx="{x:.2f}" cy="{y}" r="7" fill="{TEAL}"/>')

    def export(self):
        return "\n".join([*self.lines, "</g>", "</svg>", ""])


def opening(counts):
    chart = Chart(
        "The opening five seconds vs. the full run",
        "Camera-only and dual-view trials, first and repeat passes. With capture enabled, "
        "the first dual-view trial averaged 12.4 visible camera changes per second over "
        "the first five seconds and 20.600 over the full thirty seconds.",
        "Kitchen-A   /   Visible camera changes per second   /   First pass and repeat",
        504,
    )
    chart.bar(32, 115, 24, TEAL)
    chart.text(65, 126, "No capture")
    chart.bar(186, 115, 24, AMBER)
    chart.text(219, 126, "Window capture")
    chart.text(928, 126, "24 fps project  ·  960 × 540 per view", 14, MUTED, "end")
    for left, label in [(192, "First 5 seconds"), (578, "Full 30 seconds")]:
        chart.text(left, 166, label, 17, bold=True)
        for mark in (0, 6, 12, 18, 24):
            x = left + mark * 11.5
            chart.text(x, 191, mark, 13, MUTED, "middle")
            chart.line(x, 198, x, 425)
    trials = [("dual", "Dual view"), ("single", "Camera only")]
    for i, (key, label) in enumerate(trials):
        for repeat in (0, 1):
            y = 220 + 61 * (2 * i + repeat)
            chart.text(32, y - 3, label, 16, bold=True)
            chart.text(32, y + 16, "Repeat" if repeat else "First pass", 14, MUTED)
            for left, seconds in [(192, 5), (578, 30)]:
                for run, offset, color in [("quiet", -10, TEAL), ("recorded", 10, AMBER)]:
                    sample = [int(c["changes"]) for c in counts
                              if c["run"] == run and c["trial"] == f"{key}-{repeat}"
                              and int(c["second"]) < seconds]
                    check(len(sample) == seconds, (key, repeat, run, seconds))
                    rate = sum(sample) / seconds
                    check(0 <= rate <= 24, "Revisit rate scale for a different fixture")
                    chart.bar(left, y + offset - 6, rate * 11.5, color)
                    value = f"{rate:.1f}" if seconds == 5 else f"{rate:.3f}"
                    chart.text(left + 349, y + offset + 5, value, 16, color, "end", True)
    chart.line(32, 312, 928, 312)
    chart.line(32, 444, 928, 444)
    chart.text(32, 479, "The first 5 seconds are part of each 30-second trial. Each row pairs two separate runs.",
               15, MUTED)
    return chart.export()


def pacing(summary):
    rows = {(r["run"], r["trial"]): r for r in summary}
    cases = [("quiet", "No capture"), ("recorded", "Window capture"),
             ("rendering", "Render + UI activity")]
    chart = Chart(
        "How long does the camera image hold?",
        "Gaps between changes in the camera image on the first dual-view pass. "
        "The 95th percentile rose from 43.3 ms without capture to 81.2 ms while "
        "recording and 141.7 ms under mixed load. The longest gap was 199.9 ms.",
        "Kitchen-A   /   Dual view, first pass   /   Time between visible camera changes in milliseconds",
        444,
    )
    chart.point(39, 122)
    chart.text(56, 127, "95th percentile")
    chart.point(217, 122, True)
    chart.text(234, 127, "Longest gap")
    chart.line(506, 121, 540, 121, MUTED, 1.5, True)
    chart.text(550, 127, "One frame at 24 fps  ·  41.7 ms", 15, MUTED)

    def x(ms):
        return 252 + 3.18 * ms

    for mark in range(0, 201, 50):
        chart.text(x(mark), 167, mark, 14, MUTED, "middle")
        chart.line(x(mark), 180, x(mark), 363)
    frame = 1000 / 24
    chart.line(x(frame), 204, x(frame), 363, MUTED, 1.5, True)
    commits = mismatches = 0
    for i, (run, title) in enumerate(cases):
        row = rows[run, "dual-0"]
        p95, peak = (float(row[k]) for k in ("p95_gap_ms", "max_gap_ms"))
        check(0 <= p95 < peak <= 200, "Revisit gap scale for a different fixture")
        commits += int(row["commits"])
        mismatches += int(row["wrong_pairs"])
        y = 213 + 68 * i
        chart.text(32, y - 4, title, 16, bold=True)
        chart.text(32, y + 17, row["seconds"] + " s trial", 14, MUTED)
        chart.line(x(0), y, x(200), y, GRID)
        chart.line(x(p95), y, x(peak), y, "#6989a9", 4)
        for value, is_peak in [(p95, False), (peak, True)]:
            chart.point(x(value), y, is_peak)
            chart.text(x(value), y - 14, f"{value:.1f}", 16,
                       AMBER if is_peak else TEAL, "middle", True)
    chart.line(32, 385, 928, 385)
    chart.text(32, 420, f"{commits:,} paired updates", 16, bold=True)
    chart.text(263, 420, f"{mismatches} mismatched pairs", 16, TEAL, bold=True)
    chart.text(928, 420, "Matching frames can still arrive late.", 15, MUTED, "end")
    return chart.export()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if either checked-in figure differs")
    args = parser.parse_args()
    summary, counts = verify(HERE)
    for filename, svg in (("opening-window.svg", opening(counts)),
                          ("frame-pacing.svg", pacing(summary))):
        output = HERE / filename
        if args.check:
            check(output.read_text(encoding="utf-8") == svg, f"Figure differs: {filename}")
        else:
            output.write_text(svg, encoding="utf-8", newline="\n")
        print("Verified" if args.check else "Wrote", filename)
