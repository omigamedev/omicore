"""Prints THIRD-PARTY-LICENSES.txt: the licence of the code compiled into the plugin's WebAssembly
component that is not the package's own. That is Rust's standard library (core, alloc and std),
which every component links, and every Rust crate the plugin links, from Cargo's own records.
Proc-macros and build scripts only run while compiling, so they and the crates only they use are
left out. The workspace's own crates (omicore and the plugins) are the package's own code, under
its LICENSE, so they are left out too; a path dependency outside the workspace is not.

A crate's licence is its SPDX expression: one of an OR's choices applies, and every part of an
AND (Cargo's old A/B is A OR B). A crate that offers MIT is used under it and its MIT text is
quoted. One that ships no MIT text but offers Apache-2.0 WITH LLVM-exception is used under that
licence, whose exception lets code compiled from it be shared without a notice, and is listed for
credit. A crate whose expression asks for any other licence fails the build instead of shipping an
incomplete list. The standard library is used under MIT, of its MIT OR Apache-2.0, with the
Unicode licence of core's Unicode tables: both texts come from the toolchain that compiles the
component (share/doc/rust/licenses/).

usage: third_party_licenses.py <plugin crate> <its plugin.json>"""
import json
import re
import subprocess
import sys
from pathlib import Path

TARGET = "wasm32-unknown-unknown"
ROOT = Path(__file__).resolve().parent.parent
LLVM = "Apache-2.0 WITH LLVM-exception"


def output(*args) -> str:
    """What a command prints, read as the UTF-8 Cargo and rustc print."""
    return subprocess.run(args, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout


def alternatives(expression: str) -> list:
    """The ways an SPDX licence expression can be met: tuples of licences (each with its exception,
    `X WITH Y`), all of which then apply. Raises ValueError for one it cannot read."""
    tokens = re.findall(r"\(|\)|/|[^\s()/]+", expression)
    tokens = [t.upper() if t.upper() in ("AND", "OR", "WITH") else t for t in tokens]
    at = 0

    def peek():
        return tokens[at] if at < len(tokens) else None

    def take():
        nonlocal at
        at += 1
        return tokens[at - 1]

    def licence():
        if peek() == "(":
            take()
            ways = either()
            if peek() != ")":
                raise ValueError(f"no ) in {expression!r}")
            take()
            return ways
        if peek() in (None, ")", "/", "AND", "OR", "WITH"):
            raise ValueError(f"a licence is missing in {expression!r}")
        name = take()
        if peek() == "WITH":
            take()
            if peek() in (None, "(", ")", "/", "AND", "OR", "WITH"):
                raise ValueError(f"an exception is missing in {expression!r}")
            name = f"{name} WITH {take()}"
        return [(name,)]

    def every():
        ways = licence()
        while peek() == "AND":
            take()
            more = licence()
            ways = [a + b for a in ways for b in more]
        return ways

    def either():
        ways = every()
        while peek() in ("OR", "/"):
            take()
            ways = ways + every()
        return ways

    ways = either()
    if at != len(tokens):
        raise ValueError(f"{expression!r} does not end where it should")
    return [tuple(dict.fromkeys(way)) for way in ways]


def honoured(licence: str, files: list, expression: str):
    """What the list says for a crate used under `licence`: its text, or for LLVM-exception a note;
    None when the crate gives the list nothing to quote. SPDX's identifiers ignore case."""
    if licence.upper() == "MIT":
        texts = [f for f in files if re.fullmatch(r"LICEN[CS]E[-_.]?MIT(\.md|\.txt)?", f.name, re.I)]
        if not texts and expression.strip().upper() == "MIT":
            # Its only licence is MIT: its licence file is that text.
            texts = [f for f in files if re.fullmatch(r"LICEN[CS]E(\.md|\.txt)?", f.name, re.I)]
        return texts[0].read_text(encoding="utf-8", errors="replace").strip() if texts else None
    if licence.upper() == LLVM.upper():
        return ("Used under Apache-2.0 WITH LLVM-exception, whose exception lets code compiled from it be "
                "shared without this notice; listed for credit. Licence text: "
                "https://spdx.org/licenses/LLVM-exception.html")
    return None


def standard_library() -> list:
    """The standard library's entry: the toolchain's MIT text, and the Unicode licence."""
    version = output("rustc", "--version").split(" (")[0]
    licences = Path(output("rustc", "--print", "sysroot").strip()) / "share" / "doc" / "rust" / "licenses"
    mit, unicode = licences / "MIT.txt", licences / "Unicode-3.0.txt"
    missing = [p.name for p in (mit, unicode) if not p.is_file()]
    if missing:
        sys.exit(f"third_party_licenses.py: {licences} has no {' or '.join(missing)}, which rustc ships: update the toolchain (rustup update)")
    text = mit.read_text(encoding="utf-8").strip().replace("Copyright (c) <year> <copyright holders>", "Copyright (c) The Rust Project Developers")
    return ["=" * 100, f"Rust's standard library (core, alloc and std), {version}: MIT (offered: MIT OR Apache-2.0)",
            "By The Rust Project Developers, https://github.com/rust-lang/rust. The crates it is built from are listed, with "
            "their authors and licences, in the toolchain's share/doc/rust/COPYRIGHT-library.html.",
            "-" * 100, text, "",
            "core's Unicode tables are derived from the Unicode Character Database, and used under Unicode-3.0:", "",
            unicode.read_text(encoding="utf-8").strip(), ""]


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__.rsplit("\n", 1)[-1])
    plugin, manifest_path = sys.argv[1], Path(sys.argv[2])
    meta = json.loads(output("cargo", "metadata", "--format-version", "1", "--filter-platform", TARGET))
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    members = set(meta["workspace_members"])
    root = next(pid for pid in members if packages[pid]["name"] == plugin)

    def proc_macro(pid: str) -> bool:
        return any("proc-macro" in t["kind"] for t in packages[pid]["targets"])

    # Normal dependencies reachable from the plugin without passing through a proc-macro.
    linked, stack = set(), [root]
    while stack:
        pid = stack.pop()
        if pid in linked:
            continue
        linked.add(pid)
        for dep in nodes[pid]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]) and not proc_macro(dep["pkg"]):
                stack.append(dep["pkg"])
    linked -= members

    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    out = [f"{manifest['name']} includes code from Rust's standard library and from these Rust crates, compiled into "
           f"{manifest['runtime']['module']}. Each is listed with the licence it is used under here.",
           ""]
    out += standard_library()
    missing = []
    for pid in sorted(linked, key=lambda i: (packages[i]["name"], packages[i]["version"])):
        pkg = packages[pid]
        folder = Path(pkg["manifest_path"]).parent
        expression = pkg.get("license") or ""
        files = sorted(folder.iterdir())
        try:
            ways = alternatives(expression) if expression.strip() else []
        except ValueError as e:
            missing.append(f"{pkg['name']} {pkg['version']} ({e})")
            continue
        # The ways the list can meet, with every licence's text: the fewest licences, MIT first.
        usable = []
        for way in ways:
            texts = [honoured(licence, files, expression) for licence in way]
            if all(texts):
                usable.append(((len(way), sum(licence.upper() != "MIT" for licence in way)), way, texts))
        if not usable:
            missing.append(f"{pkg['name']} {pkg['version']} ({expression or 'no licence given'})")
            continue
        _, way, texts = min(usable, key=lambda u: u[0])
        body = texts[0] if len(way) == 1 else "\n\n".join(f"{licence}:\n\n{text}" for licence, text in zip(way, texts))
        authors = ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in pkg.get("authors", [])) or "its authors"
        source = f", {pkg['repository']}" if pkg.get("repository") else ""
        out += ["=" * 100, f"{pkg['name']} {pkg['version']}: {' AND '.join(way)} (offered: {expression})",
                f"By {authors}{source}", "-" * 100, body, ""]
    if missing:
        sys.exit("third_party_licenses.py: no usable licence for " + "; ".join(missing))
    sys.stdout.buffer.write(("\n".join(out) + "\n").encode("utf-8"))


main()
