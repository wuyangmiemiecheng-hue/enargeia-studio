"""Collect lockfile and package notices. Audit the Git source set and optional ZIP.
Uses Python 3.11+. No installs, network access or execution of third-party scripts.
"""
import argparse
from collections import defaultdict
from hashlib import sha1, sha256
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import subprocess
import sys
import tomllib
import zipfile

ROOT=Path(__file__).resolve().parent.parent
# Historical checkouts include two additional npm projects. A retained tree
# must still supply its lockfile even if its dependencies are not installed.
NPM={"package-lock.json":"desktop"}
for _project,_scope in (("prototypes/v0.2","prototype"),("tests/desktop","e2e")):
    if (ROOT/_project).exists():
        NPM[_project+"/package-lock.json"]=_scope
CARGO=["apps/desktop/src-tauri/Cargo.lock","packages/agents/Cargo.lock","packages/updater/Cargo.lock"]
NOTICE="THIRD-PARTY-NOTICES.txt"
INDEX="THIRD-PARTY-INVENTORY.json"
LICENSE=re.compile(r"^(?:licen[cs]e|licen[cs]ing|notice|copying|copyright|unlicense)(?:[._-].*)?$",re.I)
MODELS={
    "examples/kitchen/Kitchen-A.blend":"393456f31dfd6ece6ee7a829c2c24032c9eb776e1d47f7b154fa19c51a386c48",
    "examples/kitchen/Kitchen-B.blend":"c17089a8055368a203380a217a549004afbfee27f0d1766c43575823ec461c46",
}

def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))

def digest(data):
    return sha256(data).hexdigest()

def notices(path,extra=None):
    files=list(path.iterdir())
    for folder in ("licenses","license","LICENSES"):
        if (path/folder).is_dir():
            files.extend((path/folder).glob("*"))
    if extra and (path/extra).resolve().is_relative_to(path.resolve()):
        files.append(path/extra)
    for f in sorted(set(files)):
        if f.parent==path and not LICENSE.fullmatch(f.name) and f.name!=extra:
            continue
        if f.suffix.lower() in {".js",".ts",".rs",".map",".json"}:
            continue
        if f.is_file() and not f.is_symlink() and f.resolve().is_relative_to(path.resolve()):
            text=f.read_text(encoding="utf-8-sig").strip()
            if text:
                yield f.relative_to(path).as_posix(),text


SUPPLEMENTS = ROOT / "LICENSES" / "third-party" / "manifest.json"


def supplemental_notices(records, texts, groups):
    """Attach reviewed texts to exact lock versions without fetching at build time."""
    by_package = {
        f"{system}:{name} v{version}": row
        for (system, name, version), row in records.items()
    }
    supplements = read(SUPPLEMENTS)
    seen = set()
    for item in supplements:
        name = item["file"]
        path = ROOT / name
        if (path.parent != SUPPLEMENTS.parent or path.suffix != ".txt"
                or path.is_symlink() or path.resolve().parent != SUPPLEMENTS.parent
                or name in seen or not item["packages"] or not item["sources"]):
            raise ValueError("Invalid supplemental notice: " + name)
        seen.add(name)
        raw = path.read_bytes().replace(b"\r\n", b"\n")
        if digest(raw) != item["sha256"]:
            raise ValueError("Supplemental notice changed: " + name)
        text = raw.decode("utf-8").strip()
        code = digest(text.encode())
        texts[code] = text
        item["notice"] = code
        for package in item["packages"]:
            if not package.startswith("packaging:"):
                if package not in by_package:
                    raise ValueError("Review supplemental notice for changed dependency: " + package)
                by_package[package]["notices"][name] = code
            groups[code].append(f"{package} / {name}")
    return supplements


def mpl_sources(rows):
    """Identify the unmodified MPL sources, including transitively used crates."""
    return [
        f"https://static.crates.io/crates/{p['name']}/{p['name']}-{p['version']}.crate"
        for p in rows if p["system"] == "cargo" and "MPL-2.0" in p["licenses"]
    ]


def distribution_notes(rows):
    return [
        "Windows x64 distribution notes",
        "",
        "Source for the unmodified MPL-2.0 crates is available at the links below.",
        "The Cargo lockfiles give the SHA-256 checksum of each source archive.",
        *mpl_sources(rows),
        "",
        "fxhash 0.2.1, mac 0.1.1 siphasher 0.3.11/1.0.2, zune-core 0.4.12 and zune-jpeg 0.4.21 use Apache-2.0.",
        "mac is by Jonathan Reem. brotli-decompressor 5.0.0 uses BSD-3-Clause.",
        "dunce 1.0.5 uses CC0-1.0. moxcms and pxfm use BSD-3-Clause.",
        "convert_case 0.4.0 credits David Purdum. Its package declares MIT and omits a",
        "standalone license file. Its upstream MIT notice is supplied as a supplement.",
        "The dev-only stackback 0.0.2 package by Roman Shtylman declares MIT. Its",
        "formatstack.js contains a separate V8 notice, reproduced below.",
        "The bundled SQLite source in libsqlite3-sys is in the public domain.",
        "See https://www.sqlite.org/copyright.html for the dedication.",
        "NSIS source and compressor terms: https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/",
        "Microsoft.Web.WebView2 SDK 1.0.3650.58 loader notices are distinct from",
        "the separately installed Microsoft Edge WebView2 Runtime.",
    ]


def inventory():
    records={}
    texts={}
    def add(system,name,version,scope,license_id,local,checksum=None,extra=None):
        row=records.setdefault((system,name,version),dict(system=system,name=name,version=version,
            scopes=[],licenses=[],installed=False,notices={},checksums=[]))
        for col,val in (("scopes",scope),("licenses",license_id),("checksums",checksum)):
            if val and val not in row[col]:
                row[col].append(val)
        if local and not row["installed"]:
            row["installed"]=True
            for filename,text in notices(local,extra):
                code=digest(text.encode())
                texts[code]=text
                row["notices"][filename]=code

    for filename,prefix in NPM.items():
        lock=ROOT/filename
        for path,v in read(lock)["packages"].items():
            if "node_modules/" not in path or v.get("link"):
                continue
            if not path.startswith("node_modules/") or ".." in PurePosixPath(path).parts or "\\" in path:
                raise ValueError("Unexpected npm lockfile path")
            name=v.get("name",path.rsplit("node_modules/",1)[-1])
            scope=prefix+(":dev" if v.get("dev") else ":devOptional" if v.get("devOptional") else ":dependency")+(":optional" if v.get("optional") else "")
            paths=[lock.parent/path]
            if prefix=="prototype":
                paths.append(ROOT/"tmp/proto"/path)
            local=None
            for p in paths:
                if (p/"package.json").is_file() and p.resolve().is_relative_to(ROOT):
                    installed=read(p/"package.json")
                    if installed["name"]==name and installed["version"]==v["version"]:
                        local=p
                        break
            add("npm",name,v["version"],scope,v.get("license"),local,v.get("integrity"))

    registry=Path(os.getenv("CARGO_HOME",Path.home()/".cargo"))/"registry"
    sources=sorted((registry/"src").glob("index.crates.io-*"))
    for lock in CARGO:
        for v in tomllib.loads((ROOT/lock).read_text(encoding="utf8"))["package"]:
            if "source" not in v:
                continue
            ident=f'{v["name"]}-{v["version"]}'
            if v["source"]!="registry+https://github.com/rust-lang/crates.io-index" or not re.fullmatch(r"[\w.+-]+",ident):
                raise ValueError("Review non-default Cargo package")
            local=None
            meta={}
            for source in sources:
                path=source/ident
                if not (path/"Cargo.toml").is_file():
                    continue
                archive=registry/"cache"/source.name/(ident+".crate")
                if archive.is_file() and digest(archive.read_bytes())!=v["checksum"]:
                    raise ValueError("Cached crate digest mismatch: "+ident)
                meta=tomllib.loads((path/"Cargo.toml").read_text(encoding="utf8"))["package"]
                if meta["name"]!=v["name"] or meta["version"]!=v["version"]:
                    raise ValueError("Cargo metadata mismatch: "+ident)
                local=path
                break
            add("cargo",v["name"],v["version"],lock,meta.get("license"),local,"sha256:"+v["checksum"],meta.get("license-file"))

    for directory in ("apps/desktop","prototypes/v0.2"):
        if directory=="prototypes/v0.2" and "prototype" not in NPM.values():
            continue
        files=read(ROOT/directory/"upstream-hashes.json")
        for file,expected in files.items():
            body=(ROOT/directory/file).read_bytes()
            if sha1(b"blob "+str(len(body)).encode()+b"\0"+body).hexdigest()!=expected:
                raise ValueError("Liquid Glass upstream hash mismatch: "+file)
        add("vendored","liquid-glass","ce60ac1563d41a28db965233eeb793e6608b7774",
            directory,"MIT",ROOT/directory/"src/components/liquid-glass")

    rows=[records[key] for key in sorted(records)]
    groups=defaultdict(list)
    for row in rows:
        for filename,code in row["notices"].items():
            groups[code].append(f'{row["system"]} {row["name"]} {row["version"]} / {filename}')
    supplements = supplemental_notices(records, texts, groups)
    lines=["Enargeia | Third-party notices",
           "Collected from locally installed and vendored packages. Includes build and test dependencies.",
           "The adjacent inventory records versions, lockfile scopes and missing license texts.",
           "Identical texts are reproduced once. Supplemental files are relative to the source root."]
    lines.extend(["", *distribution_notes(rows)])
    for code in sorted(groups,key=lambda k:groups[k][0]):
        lines.extend(["","="*78,"SHA256 "+code,*groups[code],"",texts[code]])
    result={"lockfiles":{x:digest((ROOT/x).read_bytes().replace(b"\r\n",b"\n")) for x in (*NPM,*CARGO)},
            "packages":rows,"supplements":supplements}
    return {INDEX:json.dumps(result,ensure_ascii=False,indent=2)+"\n",
            NOTICE:"\n".join(lines)+"\n","THIRD-PARTY.md":summary(rows,len(texts))}

def summary(rows,count):
    out=["# Enargeia third-party components and notices","",
        "The original standalone desktop code uses the MIT license. The Blender Python API integration uses GPL-3.0-or-later. Third-party terms remain in force. See [licensing and credits](licensing.md).","",
        f"- [Inventory]({INDEX}) covers {len(rows)} distinct package records, including development, test, build and optional dependencies.",
        f"- [Notices]({NOTICE}) contains {count} distinct texts. Text hashes use UTF-8, LF line endings and trimmed outer whitespace.",
        "- A version match indicates a locally available package. Its presence in this report does not establish that it ships in the installer.",
        "- Cargo license metadata comes from locally available matching crates. Missing metadata and multi-license choices require review.","",
        "| Source | Locked or bundled | Matched locally | With notices | Unavailable locally |",
        "| --- | ---: | ---: | ---: | ---: |"]
    for key in ["npm","cargo","vendored"]:
        subset=[r for r in rows if r["system"]==key]
        n=sum(r["installed"] for r in subset)
        out.append(f'| {key} | {len(subset)} | {n} | {sum(bool(r["notices"]) for r in subset)} | {len(subset)-n} |')
    out.extend(["","## Interface components","",
        "Liquid Glass by Bilal Abdullah Gürşen uses the [upstream MIT license](../apps/desktop/src/components/liquid-glass/LICENSE). The source files listed in each included upstream manifest are checked against Git blob hashes for commit `ce60ac1563d41a28db965233eeb793e6608b7774`."])
    if "prototype" in NPM.values() and (ROOT/"prototypes/v0.2/dist/NOTICE.txt").is_file():
        out.append("See also the [prototype notices](../prototypes/v0.2/dist/NOTICE.txt).")
    out.extend(["","## Desktop npm dependencies","", "| Package | Version | Declared terms |","| --- | --- | --- |"])
    out.extend(f'| {r["name"]} | {r["version"]} | {", ".join(r["licenses"]) or "Undeclared"} |' for r in rows if "desktop:dependency" in r["scopes"])

    out.extend(["", "## Windows x64 distribution", "",
        "The [supplement manifest](../LICENSES/third-party/manifest.json) maps reviewed upstream notices to exact package versions and packaging tools. File hashes use LF line endings. The combined notices accompany the installer, including the NSIS, loader and plug-in terms.",
        "",
        "- For alternatives, use the MIT option where offered, except where a separate Apache-2.0 selection is identified. Preserve all terms joined by AND, including the Unicode data terms in unicode-ident, both licenses in dpi, and both BSD and MIT in brotli.",
        "- The generated notice text identifies the Apache-2.0 selections, bundled SQLite and independently acquired license texts. The convert_case package declares MIT in its metadata. Its upstream notice comes from a later commit because that crate predates a standalone license file.",
        "- The x64 WebView2 loader in webview2-com-sys 0.38.2 matches [Microsoft.Web.WebView2 1.0.3650.58](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3650.58). The Rust wrapper and the loader carry separate notices.",
        "- The [NSIS 3.13 distribution and source](https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/) and [Tauri NSIS utilities 0.6.1](https://github.com/tauri-apps/nsis-tauri-utils/releases/tag/nsis_tauri_utils-v0.6.1) supply installer components.",
        "", "### MPL-2.0 source archives", "",
        "Obtain the unmodified Rust sources directly below. Verify their SHA-256 hashes using the corresponding Cargo lockfile. The npm Lightning CSS packages listed in the inventory are build dependencies.", ""])
    out.extend(f"- [{url.split('/')[-1]}]({url})" for url in mpl_sources(rows))
    out.extend(["","## Local matches without separate notice files","",
        "These records are part of the cross-platform locks. The list excludes matches with reviewed supplements. Check the target dependency tree and review these packages again before shipping another platform.","",
        "| Source | Package | Version | Declared terms |","| --- | --- | --- | --- |"])
    out.extend(f'| {r["system"]} | {r["name"]} | {r["version"]} | {", ".join(r["licenses"]) or "Undeclared"} |' for r in rows if r["installed"] and not r["notices"])
    out.extend(["","## Scope and verification","",
        "Run `python tools/notices.py --check-windows` after the locked fetch to verify the Windows x64 normal and build dependency closure. The check uses offline Cargo metadata and requires the release inventory. It verifies notice coverage. The legal status of individual files requires separate review.","",
        "External tools such as Blender, Codex, MCP for Blender, FFmpeg, ffprobe and WebView2 retain their own terms. Review external tools, Python packages, system components and installer prerequisites separately.","",
        "Use `python tools/notices.py --write` in a clean checkout with matching packages to regenerate these reports. Run `python tools/notices.py` to scan the source tree or `python tools/notices.py --archive source.zip` to compare an archive to the current tree.","",
        "Check artwork, scene files, compressed content, build outputs and redistribution rights manually. Keep private projects, evidence and credentials outside public source archives.",""])
    return "\n".join(out)

SECRET_RULES={
    "private-key":rb"-----BEGIN (?:RSA |EC |OPENSSH |DSA |ENCRYPTED )?PRIVATE KEY-----",
    "provider-token":rb"\b(?:sk-[\w-]{30,}|gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[\w]{30,}|AIza[\w-]{35}|AKIA[A-Z0-9]{16})\b",
    "authorization":rb"\bbearer\s+[a-z0-9_./+-]{24,}",
    "assignment":rb"""(?:password|credential|secret|api[_-]?key|access[_-]?token|refresh[_-]?token|signing_private_key)["']?\s*[=:]\s*["'][^"'\s]{16,}""",
    "private-path":rb"(?:[a-z]:[\\/]+Users[\\/]+|/(?:home|Users)/[^/]+/|[a-z]:[\\/]+(?:Blender Workbench|Enargeia)|[a-z]:[\\/]+Codex[\\/]+20\d\d)",
    "url-credentials":rb"https?://[^/\s:@]{2,}:[^/\s@]{5,}@",
}
RULES={k:re.compile(v,re.I) for k,v in SECRET_RULES.items()}
EXCLUDED={".git",".codex",".env","node_modules","tmp","target","outputs","credentials","private",
          "recovery","autosave","sessions","__pycache__","renders",".venv","venv","auth.json"}
BAD_EXT={".key",".pem",".pfx",".p12",".crt",".log",".zip",".exe",".dll",".pyc",".db",".sqlite",".sqlite3",".mov",".mp4",".wav",".blend1",".blend2",".rgba"}

def candidates():
    lines=subprocess.check_output(["git","ls-files","--cached","--others","--exclude-standard","-z"],cwd=ROOT)
    return sorted(set(p.decode("utf8") for p in lines.split(b"\0") if p))

def audit(archive):
    errors=[]
    paths=candidates()
    actual={}
    def scan(name,body):
        p=PurePosixPath(name)
        parts={f.lower() for f in p.parts}
        bad=(p.is_absolute() or "\\" in name or ":" in name or ".." in p.parts or
             parts.intersection(EXCLUDED) or any(f.startswith(".env.") and f!=".env.example" for f in parts)
             or p.suffix.lower() in BAD_EXT or name.casefold().startswith((
                 "apps/desktop/dist/","apps/desktop/src-tauri/gen/","docs/dev/","evidence/","release-assets/")))
        if bad:
            errors.append((name,"excluded-file"))
        if p.suffix.lower()==".blend" and MODELS.get(name)!=digest(body):
            errors.append((name,"unexpected-blend"))
        for label,rule in RULES.items():
            if rule.search(body):
                errors.append((name,label))
        actual[name]=body
    for name in paths:
        file=ROOT/name
        if file.is_symlink() or not file.is_file() or not file.resolve().is_relative_to(ROOT):
            errors.append((name,"not-regular-file"))
        else:
            scan(name,file.read_bytes())
    if archive:
        with zipfile.ZipFile(archive) as z:
            members=[m for m in z.infolist() if not m.is_dir()]
            names=[m.filename for m in members]
            roots={n.split("/")[0] for n in names}
            prefix=next(iter(roots))+"/" if len(roots)==1 and all("/" in n for n in names) else ""
            seen=set()
            for member in members:
                name=member.filename.removeprefix(prefix)
                if (not name or name.casefold() in seen or stat.S_ISLNK(member.external_attr>>16)
                        or name not in actual or prefix.startswith(("/",".","\\")) or ":" in prefix):
                    errors.append((name,"unexpected-archive-entry"))
                    continue
                seen.add(name.casefold())
                original=actual[name]
                if member.file_size>len(original)*2+32:
                    errors.append((name,"archive-size"))
                    continue
                body=z.read(member)
                if original != body and (b"\0" in body or original.replace(b"\r\n",b"\n")!=body.replace(b"\r\n",b"\n")):
                    errors.append((name,"archive-content-differs"))
            for name in actual:
                if name.casefold() not in seen:
                    errors.append((name,"missing-in-archive"))
    if SUPPLEMENTS.is_file():
        stored = read(ROOT / "docs" / INDEX)
        combined = (ROOT / "docs" / NOTICE).read_text(encoding="utf8")
        for item in read(SUPPLEMENTS):
            name = item["file"]
            payload = actual.get(name, b"").replace(b"\r\n", b"\n")
            text = payload.decode("utf8").strip()
            if (digest(payload) != item["sha256"] or not text or text not in combined
                    or dict(item, notice=digest(text.encode())) not in stored.get("supplements", [])):
                errors.append((name, "stale-supplemental-notice"))
    for name,label in errors:
        print(f"{label}: {name}")
    print(f"Audited {len(paths)} source paths, {len(errors)} findings"+(" including archive comparison" if archive else ""))
    return not errors


def check_windows_notices():
    """Check the release dependency closure using only the local lock and caches."""
    inventory_doc = read(ROOT / "docs" / INDEX)
    rows = inventory_doc["packages"]
    for name, expected in inventory_doc["lockfiles"].items():
        if digest((ROOT / name).read_bytes().replace(b"\r\n", b"\n")) != expected:
            raise ValueError("Stale package inventory for " + name)
    out = subprocess.check_output([
        "cargo", "tree", "--manifest-path", "apps/desktop/src-tauri/Cargo.toml",
        "--target", "x86_64-pc-windows-msvc", "--features", "custom-protocol",
        "--edges", "normal,build", "--prefix", "none", "--format", "{p}",
        "--offline", "--locked"
    ], cwd=ROOT, encoding="utf8")
    local = set()
    for manifest in ("apps/desktop/src-tauri", "packages/agents", "packages/updater"):
        pkg = tomllib.loads((ROOT / manifest / "Cargo.toml").read_text(encoding="utf8"))["package"]
        local.add((pkg["name"], pkg["version"]))
    target = set()
    for line in out.splitlines():
        parts = line.split()
        if len(parts) < 2 or not parts[1].startswith("v"):
            raise ValueError("Unexpected cargo tree output")
        target.add((parts[0], parts[1][1:]))
    if not local.issubset(target):
        raise ValueError("Unexpected workspace members in Windows dependency tree")
    needed = {("cargo", n, v) for n, v in target - local}
    needed.update((r["system"], r["name"], r["version"]) for r in rows
                  if "desktop:dependency" in r["scopes"] or r["system"] == "vendored")
    covered = {(r["system"], r["name"], r["version"]) for r in rows
               if r["licenses"] and r["installed"] and r["notices"]}
    if needed - covered:
        raise ValueError("Missing installed notices for " + str(sorted(needed - covered)))
    print(f"Windows MSVC x64: {len(target - local)} external Rust packages, "
          f"{len(needed) - len(target - local)} UI packages with notices (including vendored).")

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write",action="store_true")
    parser.add_argument("--archive",type=Path)
    parser.add_argument("--check-windows", action="store_true",
                        help="Check Windows x64 target notices with offline Cargo metadata.")
    args=parser.parse_args()
    if args.write:
        for name,text in inventory().items():
            (ROOT/"docs"/name).write_text(text,encoding="utf8",newline="\n")
            print(f"{name}: {len(text.encode())} bytes")
    if args.check_windows:
        check_windows_notices()
    sys.exit(0 if audit(args.archive) else 1)
