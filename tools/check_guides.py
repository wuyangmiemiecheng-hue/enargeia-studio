"""Validate repository links, guide coverage and deterministic playback figures offline."""
from pathlib import Path
import html
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
LANGUAGES = ("zh-CN", "zh-TW", "ja", "ko", "es", "fr", "pt-BR", "de")
LINK = re.compile(r'''(?:\]\(\s*<?|(?:href|src)=["'])([^>\s"')]+)''')
REQUIRED = ("agent-clients.svg", "workspace-overview.png", "lens-preview.gif",
            "finish-comparison.gif", "frame-pacing.svg", "dual-view.svg",
            "settings-navigation.gif", "titlebar-dark.png", "titlebar-light.png")


def main():
    guides = [ROOT / "README.md"] + [ROOT / "docs/i18n" / f"README.{lang}.md" for lang in LANGUAGES]
    paths = sorted({*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md"),
                    *(ROOT / "examples").rglob("*.md"), *guides})
    errors = []
    checked = 0
    for page in paths:
        rel = page.relative_to(ROOT)
        if not page.is_file():
            errors.append(f"Missing {rel}")
            continue
        content = page.read_text(encoding="utf-8-sig")
        links = LINK.findall(re.sub(r"^```.*?^```", "", content, flags=re.M | re.S))
        if page in guides:
            # Keep the opening sequence ahead of all walkthroughs in every language.
            images = [v for v in links if v.endswith((".gif", ".png", ".jpg", ".webp"))]
            if not images or not images[0].endswith("/intro.gif") or len([v for v in images if v.endswith("/intro.gif")]) != 1:
                errors.append(f"{rel} must open with the Enargeia animation once")
            if "workflow-windows.mp4" in content or "/download/v1.0.0/" in content:
                errors.append(f"{rel} has a superseded walkthrough or pinned release")
            attachment_guide = (
                "chat-attachments.zh-CN.md" if page.name == "README.zh-CN.md"
                else "chat-attachments.md"
            )
            if not any(link.split("/")[-1] == attachment_guide for link in links):
                errors.append(f"{rel} needs the 1.2 attachment guide")
            for asset in REQUIRED:
                if not any(link.endswith("/" + asset) for link in links):
                    errors.append(f"{rel} needs {asset}")
        for link in links:
            parsed = urlsplit(html.unescape(link))
            if parsed.scheme in ("https", "http", "mailto") or not parsed.path:
                continue
            checked += 1
            target = (page.parent / unquote(parsed.path)).resolve()
            if (parsed.scheme or parsed.netloc or not target.is_relative_to(ROOT)
                    or not target.exists()):
                errors.append(f"{rel} -> {link}")
                continue
            # Windows can open a path with incorrect case that GitHub cannot.
            parent = ROOT
            for part in target.relative_to(ROOT).parts:
                if part not in {p.name for p in parent.iterdir()}:
                    errors.append(f"Case mismatch in {rel} -> {link}")
                    break
                parent /= part
    if errors:
        raise SystemExit("\n".join(errors))
    print(f"Verified {len(paths)} documents, {len(guides)} guides, {checked} local references", flush=True)
    subprocess.run([sys.executable, "-B", str(ROOT / "docs/benchmarks/1.1.0/rebuild.py"), "--check"],
                   check=True, cwd=ROOT)
    subprocess.run([sys.executable, "-B", str(ROOT / "docs/benchmarks/plot_playback.py"), "--check"],
                   check=True, cwd=ROOT)


if __name__ == "__main__":
    main()
