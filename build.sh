#!/usr/bin/env bash
# Builds an Omi plugin's zip, <id>-<version>.zip, ready for SolidCraft's Preferences > Plugins >
# Install plugin…
#
#   ./build.sh [--plugin <id>] [--out <dir>] [--test]
#
# <id> is a crate under plugins/ (default: omigears); the zip goes to <dir> (default: this folder),
# which, given relative, is taken from the folder build.sh is run in. The plugin repositories call
# it as `core/build.sh --plugin <id> --out .`, which writes their zip into their own folder.
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-tools; Python 3.
# With solidcraft-cli on the PATH (or SOLIDCRAFT_CLI set to it, or in C:\Program Files\SolidCraft),
# it also checks the package as Install does; --test then runs the plugin's plugin-tests/ through
# the real host too, and fails without it.
# Everything else it writes goes under target/omi/<id>/, so the repository stays as it was: the
# package and a copy of the zip, the one tools/plugin_tests.py and tools/shots.py install.
set -euo pipefail
CALLER="$PWD"
cd "$(dirname "$0")"
ROOT="$PWD"

PLUGIN=omigears
OUT="$ROOT"
MODE=""
while [ $# -gt 0 ]; do
    case "$1" in
        --plugin) PLUGIN="${2:?--plugin needs an id}"; shift 2 ;;
        --out) OUT="${2:?--out needs a folder}"; shift 2 ;;
        --test) MODE=--test; shift ;;
        *) echo "usage: ./build.sh [--plugin <id>] [--out <dir>] [--test]" >&2; exit 2 ;;
    esac
done
[ -d "plugins/$PLUGIN" ] || { echo "plugins/$PLUGIN does not exist; the plugins are: $(ls plugins | tr '\n' ' ')" >&2; exit 2; }
# From the caller's folder: a relative --out is the caller's, not this one's.
OUT="$(cd "$CALLER" && mkdir -p "$OUT" && cd "$OUT" && pwd)"

# A Python that runs: on Windows `python3` may be the Microsoft Store's placeholder.
PY=""
for candidate in python3 python py; do
    if command -v "$candidate" >/dev/null 2>&1 && "$candidate" -c "import sys; sys.exit(sys.version_info < (3, 8))" >/dev/null 2>&1; then
        PY="$candidate"
        break
    fi
done
[ -n "$PY" ] || { echo "build.sh needs Python 3.8 or later" >&2; exit 1; }

# SolidCraft's command line, which checks the package as Install does: SOLIDCRAFT_CLI, the PATH's,
# or where SolidCraft's Windows installer puts it, as tools/plugin_tests.py and tools/shots.py
# find it. --test runs the host tests with it, so it fails here, before building, without it.
CLI="${SOLIDCRAFT_CLI:-$(command -v solidcraft-cli || true)}"
if [ -z "$CLI" ] && [ -x "C:/Program Files/SolidCraft/solidcraft-cli.exe" ]; then
    CLI="C:/Program Files/SolidCraft/solidcraft-cli.exe"
fi
if [ -z "$CLI" ] && [ "$MODE" = --test ]; then
    echo "build.sh --test runs the host tests in SolidCraft: put solidcraft-cli on the PATH or name it in SOLIDCRAFT_CLI" >&2
    exit 1
fi

# The package as Install unpacks it: the manifest, the component, the licences, the icons and the
# pictures.
STAGE="target/omi/$PLUGIN/package"
# Only the package, and the copy of its zip kept beside it, which tools/plugin_tests.py and
# tools/shots.py install whatever --out is: gone first, so a build that fails leaves them nothing
# old to use. tools/shots.py keeps its designs and images in target/omi/<id>/ too, and a build
# during a render must not pull them away.
rm -rf "$STAGE"
rm -f "target/omi/$PLUGIN"/*.zip
mkdir -p "$STAGE/icons"

# The manifest is written from the entries' declarations (omicore's schema, the plugin's entries).
# Each plugin names its example after itself: examples of one name in two crates of the workspace
# would overwrite each other in target/debug/examples/.
cargo run --quiet -p "$PLUGIN" --example "$PLUGIN-manifest" > "$STAGE/plugin.json"
meta() { "$PY" -c "import json, sys; print(json.load(open(sys.argv[1], encoding='utf-8'))[sys.argv[2]])" "$STAGE/plugin.json" "$1"; }
ID=$(meta id)
VERSION=$(meta version)
[ "$ID" = "$PLUGIN" ] || { echo "plugins/$PLUGIN makes a plugin with id $ID" >&2; exit 1; }
ZIP="$ID-$VERSION.zip"

cargo test --quiet -p omicore -p "$PLUGIN"
cargo build --release --target wasm32-unknown-unknown -p "$PLUGIN"
# Cargo names the library after the crate, with underscores for dashes.
wasm-tools component new "target/wasm32-unknown-unknown/release/${PLUGIN//-/_}.wasm" -o "$STAGE/$ID.wasm"
wasm-tools validate "$STAGE/$ID.wasm"

cp LICENSE "$STAGE/"
"$PY" tools/third_party_licenses.py "$PLUGIN" "$STAGE/plugin.json" > "$STAGE/THIRD-PARTY-LICENSES.txt"
cp "plugins/$PLUGIN"/icons/*.svg "$STAGE/icons/"
# The pictures the forms show beside a choice's options (x-solidcraft-image), exactly those the
# manifest names: the plugin's own, or those of omicore's shared fields.
"$PY" - "$STAGE" "plugins/$PLUGIN" crates/omicore <<'PY'
import json, shutil, sys
from pathlib import Path
stage, plugin, core = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
named = set()
def walk(v):
    if isinstance(v, dict):
        for k, x in v.items():
            if k in ("x-solidcraft-image", "x-solidcraft-swatch") and isinstance(x, str):
                named.add(x)
            walk(x)
    elif isinstance(v, list):
        for x in v:
            walk(x)
walk(json.loads((stage / "plugin.json").read_text(encoding="utf-8")))
for path in sorted(named):
    source = next((root / path for root in (plugin, core) if (root / path).is_file()), None)
    if source is None:
        sys.exit(f"{path} is named by the forms but is in neither {plugin} nor {core}")
    (stage / path).parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, stage / path)
PY

BUILT="target/omi/$PLUGIN/$ZIP"
"$PY" - "$STAGE" "$BUILT" "$ID-$VERSION" <<'PY'
import sys, zipfile
from pathlib import Path
stage, zip_path, top = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
    for f in sorted(p for p in stage.rglob("*") if p.is_file()):
        z.write(f, f"{top}/{f.relative_to(stage).as_posix()}")
PY
if [ ! "$OUT/$ZIP" -ef "$BUILT" ]; then
    rm -f "$OUT/$ID"-*.zip
    cp "$BUILT" "$OUT/$ZIP"
fi
echo "built $OUT/$ZIP"

if [ -n "$CLI" ]; then
    "$CLI" plugin check "$OUT/$ZIP"
    if [ "$MODE" = --test ]; then
        cp -r "plugins/$PLUGIN/plugin-tests" "$STAGE/tests"
        "$CLI" plugin test "$STAGE" --require-cases
    fi
else
    echo "solidcraft-cli not found: skipped checking the package in SolidCraft"
fi
