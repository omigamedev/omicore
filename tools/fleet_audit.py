#!/usr/bin/env python3
"""The support-free audit of tools/print_audit.py, for every Omi plugin that makes printed parts:
each plugin's host cases (plugins/<id>/plugin-tests/*.json, those that build a part) run headless,
then OmiPrint's print check on every body, standing on its marked print face.

usage: py -3.11 tools/fleet_audit.py <plugin> [<plugin> ...] [--jobs N] [--json FILE] [--only GLOB]
       py -3.11 tools/fleet_audit.py --summary FILE

  plugin     the plugin ids to audit; build them and omiprint first (./build.sh --plugin <id>)
  --jobs     how many SolidCraft runs at once (default 4)
  --json     write every case's findings to FILE, and print the summary of it after the run
  --only     run only the cases whose file name matches GLOB
  --summary  summarise the FILE an earlier run wrote, and run nothing: per plugin the cases clean,
             with errors and failed to run; each distinct error with its worst value; each `neck`
             warning (the layer-line neck check) per body kind; the heaviest printed bodies

Cases that start from a design (plugin-tests/<design>.sc) run in a copy of it. Exit status 1 when a
case fails to run or a body is not checked (also: a printed body missing from the design); 0
otherwise, whatever the print check found, as findings need an accepted list before they can fail.

Needs Python 3.8, and solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import argparse, collections, fnmatch, json, re, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # the workspace this script is in
sys.path.insert(0, str(ROOT / "tools"))
import built  # noqa: E402
import print_audit as pa  # noqa: E402
from plugin_tests import cmd  # noqa: E402

MOST = 24


class Fleet(pa.Audit):
    def __init__(self, plugins):
        import tempfile
        self.work = Path(tempfile.mkdtemp(prefix="omi-fleet-audit-"))
        try:
            self.plugins = self.work / "plugins"
            self.plugins.mkdir()
            self.designs = self.work / "designs"
            self.designs.mkdir()
            ids = sorted(set(plugins) | {"omiprint"})
            self.approval = {p: self.run(f"install-{p}", [cmd("plugin.install", path=str(built.package(p)))])[0]["approval"] for p in ids}
        except BaseException:
            self.close()  # an unbuilt package must not leave the scratch folder behind
            raise

    def fleet_case(self, c):
        plugin, name, entry, params, start = c
        tag = f"{plugin}-{name}"
        design = self.designs / f"{tag}.sc"
        out = {"plugin": plugin, "case": name, "entry": entry, "params": params}
        try:
            ran = self.run(tag, [self.entry(plugin, entry, params), cmd("inspect.measure", names_only=True)], design_in=start, save=design)
            names = ran[1].get("bodies") or ran[1].get("names") or []
            names = [n if isinstance(n, str) else n.get("name") for n in names]
            reply = ran[0].get("result", ran[0]) if isinstance(ran[0], dict) else {}
            printed = reply.get("print_faces") if isinstance(reply, dict) else None
            if isinstance(printed, list) and printed:
                printed = [p if isinstance(p, str) else (p.get("body") or p.get("name")) for p in printed]
                lost = [p for p in printed if p not in names]
                if lost:
                    raise RuntimeError(f"printed bodies not among the design's: {lost}")
                out["skipped"] = [n for n in names if n not in printed]
                names = [n for n in names if n in printed]
            else:
                out["skipped"] = [n for n in names if "(reference)" in n]
                names = [n for n in names if "(reference)" not in n]
                out["no_print_faces"] = True
            bodies, vol = [], {}
            for i in range(0, max(len(names), 1), MOST):
                chunk = names[i:i + MOST]
                got = self.check(f"{tag}-check{i}", design, chunk, "marked") if chunk else {"bodies": []}
                bodies += got.get("bodies", [])
            out["unchecked"] = [{"body": b.get("body"), "why": b.get("why")} for b in bodies if b.get("status") == "not checked"]
            out["unchecked"] += [{"body": n, "why": "the print check did not return it"} for n in names if n not in {b.get("body") for b in bodies}]
            meas = self.run(f"{tag}-measure", [cmd("inspect.measure", bodies=names)], design_in=design)[0] if names else {}
            for b in meas.get("bodies", []):
                vol[b.get("name")] = b.get("volume_mm3")
            for b in bodies:
                b["volume_mm3"] = vol.get(b.get("body"))
            out["bodies"] = bodies
        except Exception as e:  # noqa
            out["error"] = str(e)[:800]
        return out


def cases(plugin, only):
    """Each host case of the plugin that builds a part: (plugin, case, entry, params, the design it
    starts from, or None). Cases that expect an error, and entries that only edit or check, are
    left out."""
    folder = ROOT / "plugins" / plugin / "plugin-tests"
    for f in sorted(folder.glob("*.json")):
        d = json.loads(f.read_text(encoding="utf-8"))
        if d.get("entry") in ("edit", "print-check", "mold-check", "printer") or (d.get("expect") or {}).get("error"):
            continue
        if only and not fnmatch.fnmatchcase(f.stem, only):
            continue
        yield (plugin, f.stem, d["entry"], d.get("params", {}), folder / d["design"] if d.get("design") else None)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("plugins", nargs="*")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--json")
    ap.add_argument("--only")
    ap.add_argument("--summary")
    a = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")  # the findings name mm² and ×
    if a.summary:
        return 1 if summarise(json.loads(Path(a.summary).read_text(encoding="utf-8"))) else 0
    if not a.plugins:
        ap.error("name the plugins to audit, or --summary FILE")
    todo = [c for p in a.plugins for c in cases(p, a.only)]
    print(f"{len(todo)} cases", flush=True)
    fleet = Fleet(a.plugins)
    results = []
    try:
        with ThreadPoolExecutor(max_workers=a.jobs) as pool:
            for r in pool.map(fleet.fleet_case, todo):
                results.append(r)
                head = f"{r['plugin']}/{r['case']}"
                if "error" in r:
                    print(f"FAIL {head}: {r['error'][:300]}", flush=True)
                    continue
                for u in r["unchecked"]:
                    print(f"    NOT CHECKED {u['body']}: {u['why']}", flush=True)
                errs = [(b["body"], p) for b in r["bodies"] for p in b.get("problems", []) if p["severity"] == "error"]
                warns = [(b["body"], p) for b in r["bodies"] for p in b.get("problems", []) if p["severity"] != "error"]
                print(("ERR  " if errs else "NOCHK" if r["unchecked"] else "ok   ") + f"{head}: {len(r['bodies'])} bodies, {len(errs)} errors, {len(warns)} warnings", flush=True)
                for body, p in errs:
                    print(f"    error {p['kind']}: {body}: {p['what']}", flush=True)
                if a.json:
                    Path(a.json).write_text(json.dumps(results, indent=1), encoding="utf-8")
    finally:
        fleet.close()
    if a.json:
        Path(a.json).write_text(json.dumps(results, indent=1), encoding="utf-8")
    return 1 if summarise(results) else 0


def kind_of(body):
    """A body's name without its numbers: the kind the summary groups by."""
    return re.sub(r"[\d.]+( x [\d.]+)?", "#", body).strip()


def summarise(data):
    """Prints the summary of the cases in `data`; True when a case failed to run or a body was not
    checked (print-check errors do not count: they need an accepted list first)."""
    per = collections.defaultdict(lambda: [0, 0, 0, 0])
    unchecked, loose = [], []
    distinct = collections.defaultdict(lambda: {"cases": set(), "worst": None, "what": ""})
    necks = collections.defaultdict(lambda: {"cases": set(), "count": 0, "what": ""})
    failed, bulk = [], []
    for r in data:
        p = r["plugin"]
        if "error" in r:
            per[p][2] += 1
            failed.append(f"  {p}/{r['case']}: {r['error'][:200]}")
            continue
        errs = 0
        for u in r.get("unchecked", []):
            unchecked.append(f"  {p}/{r['case']}: {u['body']}: {u['why']}")
        if r.get("no_print_faces"):
            loose.append(f"  {p}/{r['case']}")
        for b in r["bodies"]:
            kind = kind_of(b["body"])
            for q in b.get("problems", []):
                if q["kind"] == "neck":
                    n = necks[(p, r["entry"], kind)]
                    n["cases"].add(r["case"])
                    n["count"] += 1
                    n["what"] = q["what"][:110]
                if q["severity"] != "error":
                    continue
                errs += 1
                d = distinct[(p, r["entry"], kind, q["kind"])]
                d["cases"].add(r["case"])
                v = q.get("value")
                if v is not None and (d["worst"] is None or (v < d["worst"] if q["kind"] == "wall" else v > d["worst"])):
                    d["worst"] = v
                d["what"] = q["what"][:110]
            fp, h, vol = b.get("footprint_mm"), b.get("height_mm"), b.get("volume_mm3")
            if fp and h and vol:
                box = fp[0] * fp[1] * h
                bulk.append((vol / box if box else 0, vol, p, r["case"], b["body"]))
        per[p][1 if errs else 3 if r.get("unchecked") else 0] += 1

    print()
    print("plugin: clean / with errors / failed to run / with bodies not checked")
    for p, (ok, bad, nofit, nochk) in sorted(per.items()):
        print(f"  {p}: {ok} / {bad} / {nofit} / {nochk}")
    if failed:
        print()
        print("cases that failed to run:")
        print(*failed, sep="\n")
    if unchecked:
        print()
        print("bodies the print check did not check:")
        print(*unchecked, sep="\n")
    if loose:
        print()
        print("cases whose reply marked no print faces (every body was checked as it lies):")
        print(*loose, sep="\n")
    print()
    print("distinct errors:")
    for (p, e, kind, k), d in sorted(distinct.items()):
        print(f"  {p} {e}: {kind} [{k}] in {len(d['cases'])} cases, worst {d['worst']}: {d['what']}")
    print()
    print("neck warnings (layer-line necks) per body kind:")
    for (p, e, kind), n in sorted(necks.items()):
        print(f"  {p} {e}: {kind} in {len(n['cases'])} cases, {n['count']} warnings: {n['what']}")
    print()
    print("heaviest printed bodies (cm3, fill of their box):")
    seen = set()
    for fill, vol, p, case, body in sorted(bulk, key=lambda x: -x[1]):
        key = (p, re.sub(r"[\d.]+", "#", body))
        if key in seen:
            continue
        seen.add(key)
        print(f"  {vol / 1000:7.1f} cm3  fill {fill:4.0%}  {p}/{case}: {body}")
        if len(seen) >= 25:
            break
    return bool(failed or unchecked)


if __name__ == "__main__":
    sys.exit(main())
