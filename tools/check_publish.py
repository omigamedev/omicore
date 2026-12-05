#!/usr/bin/env python3
"""Checks the plugins' publishing drafts, plugins/<id>/publish/, against the crates they are for
and against what the Workshop and GitHub take, so that a release finds nothing left to fix. Run it
before merging into main.

usage: python tools/check_publish.py [<id> ...] [--listing DIR]

<id>: the plugins to check (default: every plugin under plugins/ that has a publish/ folder).
--listing DIR checks a plugin repository's own listing instead, the same files at its root and its
images/, against the crate of its id in the omicore this script is in: the plugin repositories'
release.sh runs `core/tools/check_publish.py --listing .`.

For each plugin it reads the crate's version (cargo metadata) and the manifest the crate writes
(`cargo run -p <id> --example <id>-manifest`, as build.sh does), and checks:

- Workshop limits: a summary of at most 160 characters, a description of at most 200, at most 10
  tags and at most 20 images, each a PNG, JPEG or WebP under images/; and the cover first: the
  first image is the first still of the plugin's shots.json, the cover tools/shots.py draws, 4:3.
- Pictures: each image the listing names is a still of shots.json, so tools/shots.py makes it;
  each picture workshop-description.md shows is one of the listing's (the Workshop finds them by
  file name among the listing's pictures); each one README.md shows is a shot's (an animation's
  .gif too). With --listing, the files themselves: each one there, at most 10 MiB, of its type.
  A plugin whose entries shots.py can't run (an exporter) has no shots.json: its own tools draw
  its pictures into its drafts' images/, which are checked as files, the cover 4:3.
- Help links: every "More about this field" link (x-solidcraft-help) in the manifest is
  https://github.com/omigamedev/<id>#<anchor>, and that README has a section with the anchor, as
  GitHub makes them: the heading's text in lower case, without punctuation, spaces as dashes.
- Release notes: release-notes/<version>.md, for the crate's version.
- Consistency: the listing's id, name, version and min_app_version are the crate's manifest's,
  and its package is <id>-<version>.zip.

It prints what it found, plugin by plugin, and exits 1 when anything is wrong. Needs Python 3.8
and cargo."""
import argparse
import json
import re
import subprocess
import sys
import unicodedata
from pathlib import Path
from urllib.parse import unquote

sys.path.insert(0, str(Path(__file__).resolve().parent))
from shots import DEFAULTS, IMAGE_BYTES, LISTING_IMAGES  # noqa: E402  (shots.json's defaults, the Workshop's limits)

ROOT = Path(__file__).resolve().parent.parent
LISTING, DESCRIPTION, README = "solidcraft-workshop.json", "workshop-description.md", "README.md"
# What the Workshop refuses in solidcraft-workshop.json.
SUMMARY_CHARS, DESCRIPTION_CHARS, TAGS = 160, 200, 10
IMAGE_TYPES = {".png": b"\x89PNG\r\n\x1a\n", ".jpg": b"\xff\xd8\xff", ".jpeg": b"\xff\xd8\xff", ".webp": b"RIFF"}
HELP = re.compile(r"https://github\.com/omigamedev/([A-Za-z0-9_.-]+)#(.+)")
# A picture in Markdown, or in HTML: its path.
PICTURE = re.compile(r"!\[[^\]]*\]\(\s*<?([^)\s>]+)|<img\b[^>]*?\bsrc\s*=\s*[\"']([^\"']+)", re.I)


def slug(text):
    """GitHub's anchor for a heading's text (github-slugger): lower case, without punctuation or
    symbols, each space a dash."""
    return "".join(c for c in text.lower() if c in " -_" or unicodedata.category(c)[0] in "LNM").replace(" ", "-")


def heading_text(raw):
    """A heading's text as GitHub shows it: code spans as they are, links as their text, without
    the closing hashes, HTML tags, escapes and the underscores of emphasis (slug() drops the
    other marks)."""
    text = re.sub(r"(^|[ \t])#+[ \t]*$", "", raw.strip()).strip()
    kept = []  # code spans and escaped marks: the text they show, set aside from the markup

    def keep(shown):
        kept.append(shown)
        return f"\0{len(kept) - 1}\0"

    text = re.sub(r"(`+)(.+?)\1", lambda m: keep(m.group(2).strip()), text)
    text = re.sub(r"\\([!-/:-@\[-`{-~])", lambda m: keep(m.group(1)), text)
    text = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)|\[([^\]]*)\]\[[^\]]*\]", lambda m: m.group(1) or m.group(2) or "", text)
    text = re.sub(r"<[^>]+>", "", text)
    text = re.sub(r"(?<![A-Za-z0-9_])(__|_)(?=\S)(.+?)(?<=\S)\1(?![A-Za-z0-9_])", r"\2", text)
    return re.sub(r"\0(\d+)\0", lambda m: kept[int(m.group(1))], text)


def anchors(markdown):
    """Every anchor a Markdown file has on GitHub: one for each heading (a repeated one with -1,
    -2, ... after it), and the names and ids of its HTML anchors."""
    found, seen, fence = set(), {}, None
    for line in markdown.splitlines():
        opened = re.match(r" {0,3}(`{3,}|~{3,})", line)
        if fence:
            if opened and opened.group(1)[0] == fence[0] and len(opened.group(1)) >= len(fence) and not line.strip(" `~"):
                fence = None
            continue
        if opened:
            fence = opened.group(1)
            continue
        heading = re.match(r" {0,3}#{1,6}(?:[ \t]+(.*))?$", line)
        if heading:
            base = slug(heading_text(heading.group(1) or ""))
            name = base
            while name in seen:
                seen[base] += 1
                name = f"{base}-{seen[base]}"
            seen[name] = 0
            found.add(name)
        found.update(re.findall(r"<a\b[^>]*?\b(?:name|id)\s*=\s*[\"']([^\"']+)[\"']", line, re.I))
    return found


def pictures(markdown):
    """The local pictures a Markdown file shows: their paths, as written."""
    paths = [a or b for a, b in PICTURE.findall(markdown)]
    return [p for p in paths if not re.match(r"[a-z][a-z0-9+.-]*:|/|#", p, re.I)]


def help_links(manifest):
    """(where, url) for each x-solidcraft-help in the manifest; where names the entry and the
    field, or the shared field under $defs."""
    found = []

    def walk(value, where):
        if isinstance(value, dict):
            for key, x in value.items():
                if key == "x-solidcraft-help" and isinstance(x, str):
                    found.append((" > ".join(where) or "the manifest", x))
                elif key in ("properties", "$defs") and isinstance(x, dict):
                    for name, field in x.items():
                        walk(field, where + [name if key == "properties" else f"$defs/{name}"])
                else:
                    walk(x, where)
        elif isinstance(value, list):
            for x in value:
                walk(x, where + ([x["name"]] if isinstance(x, dict) and "input_schema" in x and "name" in x else []))

    walk(manifest, [])
    return found


def read_json(path):
    """A JSON file, or why it can't be read."""
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except FileNotFoundError:
        return None, f"{path.name} is missing"
    except (OSError, ValueError) as e:
        return None, f"{path.name} can't be read: {e}"


def crates():
    """The plugin crates of the workspace, by folder under plugins/: cargo's record of each."""
    done = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(f"check_publish: cargo metadata failed: {done.stderr.strip()[-800:]}")
    plugins = (ROOT / "plugins").resolve()
    return {Path(p["manifest_path"]).resolve().parent.name: p for p in json.loads(done.stdout)["packages"]
            if Path(p["manifest_path"]).resolve().parent.parent == plugins}


def built_manifest(plugin):
    """The plugin's plugin.json, as build.sh writes it, or why it can't be written."""
    done = subprocess.run(["cargo", "run", "--quiet", "-p", plugin, "--example", f"{plugin}-manifest"], cwd=ROOT, capture_output=True)
    if done.returncode:
        return None, f"cargo run -p {plugin} --example {plugin}-manifest failed: {done.stderr.decode('utf-8', 'replace').strip()[-800:]}"
    try:
        return json.loads(done.stdout.decode("utf-8")), None
    except ValueError as e:
        return None, f"{plugin}-manifest printed no JSON: {e}"


def manifest_commands(manifest):
    """Every host command the manifest's entries list (`"commands": [...]`), wherever they are."""
    found = set()

    def walk(value):
        if isinstance(value, dict):
            for key, inner in value.items():
                if key == "commands" and isinstance(inner, list) and all(isinstance(x, str) for x in inner):
                    found.update(inner)
                else:
                    walk(inner)
        elif isinstance(value, list):
            for inner in value:
                walk(inner)

    walk(manifest)
    return found


def shot_list(plugin):
    """shots.json's shots as tools/shots.py makes them: (name, kind, width, height), or why not."""
    spec, why = read_json(ROOT / "plugins" / plugin / "shots.json")
    if spec is None:
        return None, why
    given = {**DEFAULTS, **spec.get("defaults", {})}
    return [(s.get("name"), s.get("kind", given["kind"]), s.get("width", given["width"]), s.get("height", given["height"]))
            for s in spec.get("shots", [])], None


def owner(name):
    """omigears' or omiprint's."""
    return f"{name}'" if name.endswith("s") else f"{name}'s"


def png_size(path):
    """A PNG's width and height, from its header."""
    with open(path, "rb") as f:
        head = f.read(24)
    return int.from_bytes(head[16:20], "big"), int.from_bytes(head[20:24], "big")


class Plugin:
    """One plugin's drafts: where they are, the crate and its manifest, and what is wrong."""

    def __init__(self, plugin, folder, crate, repo):
        self.id, self.folder, self.crate, self.repo = plugin, folder, crate, repo  # repo: a plugin repository's listing
        self.version = crate["version"]
        self.listing, self.listing_problem = read_json(folder / LISTING)
        if self.listing is not None and not isinstance(self.listing, dict):
            self.listing, self.listing_problem = None, f"{LISTING} is not a JSON object"
        self.manifest, self.manifest_problem = built_manifest(plugin)
        self.shots, self.shots_problem = shot_list(plugin)
        # A plugin whose entries tools/shots.py can't run (an exporter: shots.py runs commands)
        # draws its pictures with tools of its own into its drafts' images/, and has no shots.json:
        # its pictures are checked as files, as a plugin repository's are. In the plugin's
        # repository too: its drafts' images/ in core/ tell it draws its own.
        self.drawn = self.shots is None and (ROOT / "plugins" / plugin / "publish" / "images").is_dir()
        self.problems = 0

    def report(self, check, problems, done):
        """Prints a check: ok with what it found, or FAIL with each problem."""
        if problems:
            self.problems += len(problems)
            print(f"  FAIL  {check}")
            for p in problems:
                print(f"          {p}")
        else:
            print(f"  ok    {check}: {done}")

    def images(self):
        return [f.get("path") for f in self.listing.get("files", []) if isinstance(f, dict) and f.get("role") == "image"]

    def check(self, readmes):
        try:
            where = self.folder.resolve().relative_to(Path.cwd().resolve()).as_posix() or "."
        except ValueError:
            where = self.folder.resolve().as_posix()
        print(f"{self.id} {self.version}  ({where})")
        missing = [why for why in (self.listing_problem,) if why]
        missing += [f"{name} is missing" for name in (DESCRIPTION, README) if not (self.folder / name).is_file()]
        self.report("drafts", missing, f"{LISTING}, {DESCRIPTION} and {README}")
        if self.manifest_problem:
            self.report("manifest", [self.manifest_problem], "")
        if self.listing is not None:
            self.report("Workshop limits", *self.limits())
            self.report("pictures", *self.pictures())
        if self.manifest is not None:
            self.report("help links", *self.links(readmes))
        notes = self.folder / "release-notes" / f"{self.version}.md"
        self.report("release notes", [] if notes.is_file() and notes.stat().st_size else [f"release-notes/{self.version}.md is missing, for the crate's version"],
                    f"release-notes/{self.version}.md")
        if self.listing is not None and self.manifest is not None:
            self.report("consistency", *self.consistency())
        return self.problems

    def limits(self):
        listing, problems, chars = self.listing, [], {}
        for key, limit in (("summary", SUMMARY_CHARS), ("description", DESCRIPTION_CHARS)):
            text = listing.get(key)
            chars[key] = len(text) if isinstance(text, str) else 0
            if not isinstance(text, str) or not text.strip():
                problems.append(f"no {key}")
            elif len(text) > limit:
                problems.append(f"the {key} is {len(text)} characters: the Workshop takes {limit} at most")
        tags = listing.get("tags")
        if not isinstance(tags, list) or not all(isinstance(t, str) and t for t in tags):
            problems.append("tags is not a list of names")
            tags = []
        elif len(tags) > TAGS:
            problems.append(f"{len(tags)} tags: the Workshop takes {TAGS} at most")
        images = self.images()
        if len(images) > LISTING_IMAGES:
            problems.append(f"{len(images)} images: the Workshop takes {LISTING_IMAGES} a version at most")
        for path in images:
            if not isinstance(path, str) or not path.startswith("images/") or Path(path).suffix.lower() not in IMAGE_TYPES:
                problems.append(f"image {path!r}: the Workshop takes PNG, JPEG or WebP, here under images/")
        cover = "none"
        if not images:
            problems.append("no images: the first is the listing's cover")
        elif self.shots is not None:
            stills = [s for s in self.shots if s[1] != "animation"]
            if not stills:
                problems.append("shots.json has no stills, so no cover")
            else:
                name, _, width, height = stills[0]
                cover = f"{name}.png, {width} x {height}"
                if images[0] != f"images/{name}.png":
                    problems.append(f"the first image is {images[0]}, not the cover: images/{name}.png, the first still of shots.json")
                if width * 3 != height * 4:
                    problems.append(f"the cover, {name}, is {width} x {height}: the Workshop shows it 4:3")
        if (self.repo or self.drawn) and images and isinstance(images[0], str) and images[0].lower().endswith(".png") and (self.folder / images[0]).is_file():
            width, height = png_size(self.folder / images[0])
            if width * 3 != height * 4:
                problems.append(f"{images[0]} is {width} x {height}: the Workshop shows the cover 4:3")
        return problems, (f"summary {chars['summary']} of {SUMMARY_CHARS} characters, description {chars['description']} "
                          f"of {DESCRIPTION_CHARS}, {len(tags)} of {TAGS} tags, {len(images)} of {LISTING_IMAGES} images, "
                          f"the cover first ({cover})")

    def pictures(self):
        problems, images = [], [p for p in self.images() if isinstance(p, str)]
        if self.drawn:
            stills = animations = set()
        elif self.shots is None:
            problems.append(f"{self.shots_problem}: the pictures can't be traced to the shots that make them")
            stills = animations = set()
        else:
            stills = {s[0] for s in self.shots if s[1] != "animation"}
            animations = {s[0] for s in self.shots if s[1] == "animation"}
            for path in images:
                name = path[len("images/"):-len(".png")] if path.startswith("images/") and path.endswith(".png") else None
                if name not in stills:
                    problems.append(f"the listing names {path}, which is no still of shots.json: tools/shots.py does not make it")
        if self.repo or self.drawn:
            problems += [f"{path} {why}" for path in images for why in self.file_problems(path)]
        names = {Path(p).name for p in images}
        description = self.folder / DESCRIPTION
        shown = pictures(description.read_text(encoding="utf-8")) if description.is_file() else []
        for path in shown:
            if Path(path).name not in names:
                problems.append(f"{DESCRIPTION} shows {path}, which the listing does not name: the Workshop finds its pictures among the listing's")
        readme = self.folder / README
        readme_shows = pictures(readme.read_text(encoding="utf-8")) if readme.is_file() else []
        for path in readme_shows:
            if self.repo or self.drawn:
                if not (self.folder / path).is_file():
                    problems.append(f"{README} shows {path}, which is not in the {'repository' if self.repo else 'drafts'}")
            elif self.shots is not None:
                stem, suffix = Path(path).stem, Path(path).suffix.lower()
                if not path.startswith("images/") or stem not in (animations if suffix == ".gif" else stills if suffix == ".png" else ()):
                    problems.append(f"{README} shows {path}, which no shot of shots.json makes")
        each = "there" if self.repo or self.drawn else "a shot's"
        made = "drawn by the plugin's own tools, each there" if self.drawn else f"stills of shots.json{', each there' if self.repo else ''}"
        return problems, (f"the listing's {len(images)} are {made}; "
                          f"{DESCRIPTION} shows {len(shown)} of them; {README} shows {len(readme_shows)}, each {each}")

    def file_problems(self, path):
        """What is wrong with a listed picture in a plugin repository: missing, too large, or not
        of its type."""
        file = self.folder / path
        if not file.is_file():
            return ["is not in the repository"]
        problems = []
        if file.stat().st_size > IMAGE_BYTES:
            problems.append(f"is {file.stat().st_size / 2**20:.1f} MiB, over the {IMAGE_BYTES // 2**20} MiB the Workshop takes")
        magic = IMAGE_TYPES.get(file.suffix.lower())
        if magic:
            with open(file, "rb") as f:
                head = f.read(12)
            if not head.startswith(magic) or (file.suffix.lower() == ".webp" and head[8:12] != b"WEBP"):
                problems.append(f"is not a {file.suffix.lower()[1:].upper()} file")
        return problems

    def links(self, readmes):
        problems, links, sections, unread = [], help_links(self.manifest), set(), {}
        for where, url in links:
            match = HELP.fullmatch(url)
            if not match:
                problems.append(f"{where}: {url} is not a section of a plugin's README (https://github.com/omigamedev/<id>#<anchor>)")
                continue
            repo, anchor = match.group(1), unquote(match.group(2))
            readme = readmes(repo)
            if readme is None:
                unread[repo] = unread.get(repo, 0) + 1  # one problem for them all, below
            elif anchor not in readme[1]:
                problems.append(f"{where}: {url}: {readme[0]} has no section #{anchor}")
            else:
                sections.add((repo, anchor))
        for repo, count in sorted(unread.items()):
            problems.append(f"{count} link{'s' if count != 1 else ''} into {owner(repo)} README not checked: there is no README.md draft of {repo}")
        if not links:
            return problems, "the forms link nowhere"
        return problems, f"{len(links)} links to {len(sections)} sections of {README}, each there"

    def consistency(self):
        listing, manifest, problems = self.listing, self.manifest, []
        if self.crate["name"] != self.id:
            problems.append(f"plugins/{self.id} is the crate {self.crate['name']}: build.sh builds plugins/<id> as the crate <id>")
        for what, have, want in (("id", listing.get("id"), self.id), ("version", listing.get("version"), self.version),
                                 ("name", listing.get("name"), manifest.get("name")),
                                 ("min_app_version", listing.get("min_app_version"), manifest.get("min_host_version"))):
            if have != want:
                problems.append(f"the listing's {what} is {have!r}, the crate's {want!r}")
        if (manifest.get("id"), manifest.get("version")) != (self.id, self.version):
            problems.append(f"the manifest is {manifest.get('id')} {manifest.get('version')}, the crate {self.id} {self.version}")
        zip_name = f"{self.id}-{self.version}.zip"
        packages = [f.get("asset") for f in listing.get("files", []) if isinstance(f, dict) and f.get("role") == "package"]
        if packages != [zip_name]:
            problems.append(f"the listing's package is {', '.join(map(str, packages)) or 'missing'}, not {zip_name}, the zip build.sh makes")
        # The listing's permissions say which command groups the plugin runs: those of every
        # command its entries list in the manifest, no more and no fewer.
        groups = {name.split(".", 1)[0] for name in manifest_commands(manifest)}
        listed = {p.split(":", 1)[1] for p in listing.get("permissions", []) if isinstance(p, str) and p.startswith("commands:")}
        if groups - listed:
            problems.append(f"the listing's permissions leave out the command groups {', '.join(sorted(groups - listed))}, which the manifest's entries run")
        if listed - groups:
            problems.append(f"the listing's permissions name the command groups {', '.join(sorted(listed - groups))}, which no entry of the manifest runs")
        return problems, f"id, name, version, min_app_version, the package, {zip_name}, and the {len(groups)} command groups are the crate's"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("plugins", nargs="*", help="the plugins to check (default: every one with a publish/ folder)")
    parser.add_argument("--listing", type=Path, help="a plugin repository's folder, whose listing to check instead")
    args = parser.parse_args()
    sys.stdout.reconfigure(errors="replace", line_buffering=True)
    found = crates()
    if args.listing:
        listing, why = read_json(args.listing / LISTING)
        if not isinstance(listing, dict):
            sys.exit(f"check_publish: {why or LISTING + ' is not a JSON object'} in {args.listing}")
        plugin = listing.get("id")
        if plugin not in found:
            sys.exit(f"check_publish: the listing is for {plugin!r}, and this omicore has no plugins/{plugin}: move core/ on")
        drafts = [(plugin, args.listing)]
    else:
        unknown = sorted(set(args.plugins) - set(found))
        if unknown:
            sys.exit(f"check_publish: no such plugin: {', '.join(unknown)}; the plugins are {', '.join(sorted(found))}")
        drafts = []
        for plugin in sorted(args.plugins or found):
            folder = ROOT / "plugins" / plugin / "publish"
            if folder.is_dir():
                drafts.append((plugin, folder))
            else:
                print(f"{plugin}: no publish/ drafts yet, not checked")

    cache = {}

    def readmes(repo):
        """(the path to show, its anchors) of a plugin's README: the listing's own, or a draft."""
        if repo not in cache:
            own = next((folder for plugin, folder in drafts if plugin == repo), None)
            path = (own if own is not None else ROOT / "plugins" / repo / "publish") / README
            cache[repo] = (f"{owner(repo)} {README}" if own is None else README, anchors(path.read_text(encoding="utf-8"))) if path.is_file() else None
        return cache[repo]

    failed, problems = [], 0
    for plugin, folder in drafts:
        found_here = Plugin(plugin, folder, found[plugin], bool(args.listing)).check(readmes)
        if found_here:
            failed.append(plugin)
            problems += found_here
    if failed:
        sys.exit(f"check_publish: {problems} problem{'s' if problems != 1 else ''}, in {', '.join(failed)}")
    print(f"check_publish: {len(drafts)} plugin{'s' if len(drafts) != 1 else ''} ready to publish")


if __name__ == "__main__":
    main()
