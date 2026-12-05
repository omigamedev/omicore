#!/usr/bin/env bash
# Builds and tests every Omi plugin on this machine, which has SolidCraft (there is no CI on
# GitHub: its runners have no SolidCraft). It runs the unit tests of omicore and every plugin
# (cargo test), then builds each plugin's package and runs its host tests in SolidCraft
# (./build.sh --plugin <id> --test), and prints one table of the results.
#
#   tools/test_all.sh [<id> ...]
#
# <id>: the plugins to build and host-test (default: every one under plugins/); the unit tests are
# always the whole workspace's. Needs what build.sh needs, and solidcraft-cli on the PATH or
# SOLIDCRAFT_CLI set to it (a nightly build's, to test against SolidCraft's main): without it the
# packages are built and the host tests skipped. The host tests install each package in a scratch
# plugins folder of their own, never SolidCraft's. Each step's output stays in
# target/omi/test-all/. Exits 1 when a unit test, a build or a host case failed.
# docs/plugin-guide.md (Tests) has how to run it every night.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

PLUGINS=()
for id in "$@"; do
    [ -d "plugins/$id" ] || { echo "plugins/$id does not exist; the plugins are: $(ls plugins | tr '\n' ' ')" >&2; exit 2; }
    PLUGINS+=("$id")
done
if [ ${#PLUGINS[@]} -eq 0 ]; then
    for dir in plugins/*/; do
        PLUGINS+=("$(basename "$dir")")
    done
fi

# A Python that runs: on Windows `python3` may be the Microsoft Store's placeholder.
PY=""
for candidate in python3 python py; do
    if command -v "$candidate" >/dev/null 2>&1 && "$candidate" -c "import sys; sys.exit(sys.version_info < (3, 8))" >/dev/null 2>&1; then
        PY="$candidate"
        break
    fi
done
[ -n "$PY" ] || { echo "test_all.sh needs Python 3.8 or later" >&2; exit 1; }

LOGS=target/omi/test-all
rm -rf "$LOGS"
mkdir -p "$LOGS"
CLI="${SOLIDCRAFT_CLI:-$(command -v solidcraft-cli || true)}"
HOST="no solidcraft-cli: host tests skipped"
if [ -n "$CLI" ]; then
    export SOLIDCRAFT_CLI="$CLI"
    HOST="$("$CLI" --version 2>/dev/null | head -n 1) ($CLI)"
fi
COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
git diff --quiet HEAD 2>/dev/null || COMMIT="$COMMIT with changes"
echo "omicore $COMMIT, $(date '+%Y-%m-%d %H:%M'); $HOST"

echo "unit tests: cargo test --workspace"
SECONDS=0
cargo test --workspace --no-fail-fast > "$LOGS/cargo-test.log" 2>&1
UNIT=$?
echo "  $([ $UNIT -eq 0 ] && echo ok || echo FAILED), $SECONDS s (log: $LOGS/cargo-test.log)"

RESULTS=()
for id in "${PLUGINS[@]}"; do
    echo "$id: ./build.sh --plugin $id --test"
    SECONDS=0
    ./build.sh --plugin "$id" --test > "$LOGS/$id.log" 2>&1
    status=$?
    RESULTS+=("$id:$status:$SECONDS")
    summary=$(grep -E "^$id [^ ]+: [0-9]+ passed, [0-9]+ failed, [0-9]+ skipped" "$LOGS/$id.log" | tail -n 1)
    echo "  $([ $status -eq 0 ] && echo ok || echo FAILED)${summary:+: $summary}, $SECONDS s (log: $LOGS/$id.log)"
done

"$PY" - "$LOGS" "$UNIT" "$HOST" "${RESULTS[@]}" <<'PY'
"""The table: each crate's unit tests from cargo test's log, each plugin's host cases from its
build's log (plugin test's last line: `<id> <version>: N passed, N failed, N skipped`)."""
import re
import sys
from pathlib import Path

sys.stdout.reconfigure(errors="replace")
logs, unit_status, host = Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
results = {name: (int(status), int(seconds)) for name, status, seconds in (r.rsplit(":", 2) for r in sys.argv[4:])}
crates = [p.parent.name for p in sorted(Path("crates").glob("*/Cargo.toml")) + sorted(Path("plugins").glob("*/Cargo.toml"))]
by_file = {c.replace("-", "_"): c for c in crates}  # cargo's binaries and doc-tests name a crate with underscores
owners = {t.stem: t.parent.parent.name for c in ("crates", "plugins") for t in Path(c).glob("*/tests/*.rs")}

units, crate, failed_tests = {}, None, []
for line in (logs / "cargo-test.log").read_text(encoding="utf-8", errors="replace").splitlines():
    running = re.match(r"\s*Running (?:unittests )?(\S+) \(.*?deps[\\/](\w+?)-[0-9a-f]+(?:\.exe)?\)", line)
    doc = re.match(r"\s*Doc-tests (\w+)", line)
    result = re.match(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", line)
    if running:
        source, binary = running.group(1).replace("\\", "/"), running.group(2)
        crate = owners.get(Path(source).stem) if source.startswith("tests/") else by_file.get(binary, binary)
    elif doc:
        crate = by_file.get(doc.group(1), doc.group(1))
    elif result and crate:
        counts = units.setdefault(crate, [0, 0, 0])
        for i in range(3):
            counts[i] += int(result.group(i + 1))
    elif re.match(r"test \S+ \.\.\. FAILED", line):
        failed_tests.append(f"{crate}: {line.split()[1]}")


def unit(name):
    if name not in units:
        return "did not build" if unit_status else "none"
    passed, failed, ignored = units[name]
    text = f"{failed} of {passed + failed} FAILED" if failed else f"{passed} passed"
    return text + (f", {ignored} ignored" if ignored else "")


rows, failed_cases, failed = [], [], unit_status != 0
for name in crates:
    if name not in results:  # omicore, or a plugin not asked for: its unit tests only
        rows.append((name, unit(name), "-", ""))
        continue
    status, seconds = results[name]
    log = (logs / f"{name}.log").read_text(encoding="utf-8", errors="replace")
    summary = re.findall(rf"^{re.escape(name)} \S+: (\d+) passed, (\d+) failed, (\d+) skipped\s*$", log, re.M)
    if summary:
        passed, failing, skipped = map(int, summary[-1])
        cases = f"{failing} of {passed + failing + skipped} FAILED" if failing else f"{passed} passed"
        cases += f", {skipped} skipped" if skipped else ""
    elif status == 0 and "solidcraft-cli not found" in log:
        cases = "skipped: no solidcraft-cli"
    elif status == 0:
        cases = "none"
    else:
        last = [l.strip() for l in log.splitlines() if l.strip()][-1:] or ["no output"]
        cases = "not run: " + ("the build failed" if not re.search(r"^built \S*\.zip", log, re.M) else last[0][:70])
    failed |= status != 0
    failed_cases += [f"{name}: {l.strip()[6:][:200]}" for l in log.splitlines() if l.startswith("FAIL  ")]
    minutes, secs = divmod(seconds, 60)
    rows.append((name, unit(name), cases, f"{minutes}:{secs:02d}"))

header = ("plugin", "unit tests", "host tests", "build and host")
widths = [max(len(r[i]) for r in [header, *rows]) for i in range(4)]
print(f"\nhost tests: {host}")
for r in [header, *rows]:
    print("  ".join(cell.ljust(width) for cell, width in zip(r, widths)).rstrip())
for title, lines in (("failed unit tests", failed_tests), ("failed host cases", failed_cases)):
    if lines:
        print(f"\n{title}:")
        print("\n".join(f"  {l}" for l in lines))
print(f"\nlogs: {logs.as_posix()}/")
sys.exit(1 if failed else 0)
PY
