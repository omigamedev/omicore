#!/usr/bin/env python3
"""OmiGears' support-free audit (omicore issue #5), repeatable: every OmiGears entry with its
defaults and with demanding inputs, each run in a headless SolidCraft, then OmiPrint's print check
on the bodies it made, each standing on its marked print face. It reports what would need support.

usage: python tools/print_audit.py [case ...] [--jobs N] [--json FILE] [--keep DIR]

  case     run only these cases (names as CASES gives them; a trailing * matches a prefix)
  --jobs   how many SolidCraft runs at once (default 4)
  --json   write every case's replies and findings to FILE
  --keep   keep the designs the cases made in DIR (default: a scratch folder, removed after)

Build both packages first (./build.sh --plugin omigears and ./build.sh --plugin omiprint): it
installs the zips they made (target/omi/<id>/<id>-<version>.zip, as tools/built.py finds them) into
a scratch plugins folder of its own (solidcraft-cli run --plugins-dir), never SolidCraft's.
SolidCraft's plugin test runs one plugin's entry a case, so this two-plugin check is a script, not
host cases.

For each body the print check stands on its print face: the reply's `up`. The script checks that
direction against the one OmiGears draws its parts in (each on its own XY plane, its print face on
the bottom; a printed worm's halves on their cut, +Y and -Y), turned by the body's placement. Should
the check not find the face SolidCraft marked (and stand the body as it lies, +Z up, as OmiPrint
did on bodies made of several features before it matched print faces by their geometry), the script
turns the body's placement so that direction is +Z, and checks it again as it lies.

Exit status 0 when no body has an error but those ACCEPTED lists, each with its reason (a real
limit, which OmiGears' reply warns of, or a part that is not printed; a false positive of the print
check, until OmiPrint fixes it); 1 otherwise, or when a case fails to run. Warnings are reported, not failed. docs/audits/omigears-support-free.md is what
this audit found.

Needs Python 3.8, and solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import argparse
import fnmatch
import json
import math
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import built  # noqa: E402
from plugin_tests import CLI, cmd  # noqa: E402

# (name, entry, inputs): each entry's defaults, then the inputs that strain its printing most:
# small and large modules, bores of every shape, hubs, mates, extreme angles and tooth counts.
CASES = [
    ("spur", "spur", {}),
    ("spur-m0.5", "spur", {"module": 0.5, "teeth": 30, "thickness": 4}),
    ("spur-64p", "spur", {"tooth_size": "64p", "teeth": 40, "thickness": 3}),
    ("spur-m5", "spur", {"module": 5, "teeth": 24, "thickness": 30}),
    ("spur-bore-hub", "spur", {"bore": 5, "hub": 6}),
    ("spur-hex-hub", "spur", {"bore": 8, "bore_shape": "hex", "hub": 8, "hub_diameter": 18}),
    ("spur-keyway-hub", "spur", {"bore": 8, "bore_shape": "keyway", "hub": 6, "teeth": 30}),
    ("spur-d", "spur", {"bore": 5, "bore_shape": "d", "teeth": 12, "module": 1}),
    ("spur-crowned", "spur", {"crowning": 0.2}),
    ("spur-pair-shift", "spur", {"teeth": 12, "mate_teeth": 40, "profile_shift": 0.4, "bore": 4, "mate_bore": 6}),
    ("spur-exact", "spur", {"fit": "exact", "teeth": 8, "module": 3}),
    ("helical", "helical", {}),
    ("helical-45", "helical", {"helix_angle": 45, "teeth": 20, "thickness": 12}),
    ("helical-m0.8", "helical", {"module": 0.8, "teeth": 40, "thickness": 6, "helix_angle": 30}),
    ("helical-pair-hub", "helical", {"mate_teeth": 30, "bore": 5, "hub": 6, "mate_bore": 5}),
    ("herringbone", "herringbone", {}),
    ("herringbone-45", "herringbone", {"helix_angle": 45, "teeth": 24}),
    ("herringbone-pair", "herringbone", {"mate_teeth": 32, "module": 1.5, "bore": 5, "hub": 5}),
    ("internal", "internal", {}),
    ("internal-pinion", "internal", {"pinion_teeth": 20, "bore": 5}),
    ("internal-64p", "internal", {"tooth_size": "64p", "teeth": 80, "pinion_teeth": 30}),
    ("rack", "rack", {}),
    ("rack-only-m1", "rack", {"module": 1, "teeth": 40, "pinion_teeth": 0, "thickness": 6}),
    ("rack-m4", "rack", {"module": 4, "teeth": 10, "pinion_teeth": 12, "bore": 8}),
    ("bevel", "bevel", {}),
    ("bevel-bore", "bevel", {"bore": 6, "mate_bore": 6}),
    ("bevel-30-15", "bevel", {"teeth": 30, "mate_teeth": 15, "module": 1.5, "bore": 5, "bore_shape": "d"}),
    ("bevel-12-40", "bevel", {"teeth": 12, "mate_teeth": 40, "module": 1.5, "bore": 4}),
    ("bevel-60-12", "bevel", {"teeth": 60, "mate_teeth": 12, "module": 1}),
    ("hypoid-gear", "hypoid", {}),
    ("hypoid-pinion", "hypoid", {"member": "pinion", "bore": 5}),
    ("hypoid-spiral-pinion", "hypoid", {"member": "pinion", "offset": 0, "pinion_teeth": 9, "gear_teeth": 30}),
    ("worm", "worm", {}),
    ("worm-wheel-mesh", "worm", {"wheel_teeth": 30, "bore": 5, "wheel_bore": 6}),
    ("worm-m1-2starts", "worm", {"module": 1, "starts": 2, "diameter_factor": 12}),
    ("worm-m0.5", "worm", {"module": 0.5}),
    ("worm-pa30", "worm", {"pressure_angle": 30}),
    ("worm-steep-lead", "worm", {"starts": 3, "diameter_factor": 5.2, "pressure_angle": 10}),
    ("worm-bore-hex", "worm", {"bore": 5, "bore_shape": "hex", "module": 2.5}),
    ("worm-bore-keyway", "worm", {"bore": 8, "bore_shape": "keyway", "module": 3}),
    ("worm-exact", "worm", {"fit": "exact"}),
    ("worm-wheel", "worm-wheel", {}),
    ("worm-wheel-hub", "worm-wheel", {"bore": 6, "hub": 6, "starts": 2}),
    ("worm-wheel-3starts", "worm-wheel", {"starts": 3, "diameter_factor": 6, "teeth": 36}),
    ("cycloidal", "cycloidal", {}),
    ("cycloidal-bores", "cycloidal", {"bore": 4, "mate_bore": 2, "module": 1.5}),
    ("planetary", "planetary", {}),
    ("planetary-bores", "planetary", {"sun_bore": 5, "sun_bore_shape": "d", "planet_bore": 3, "planets": 4, "sun_teeth": 16, "planet_teeth": 16}),
    ("planetary-gearbox", "planetary-gearbox", {}),
    ("planetary-gearbox-2", "planetary-gearbox", {"stages": 2, "output_shape": "hex", "bore": 5, "bore_shape": "d"}),
    ("planetary-gearbox-4", "planetary-gearbox", {"stages": 4, "module": 1, "planet_pin": 2, "output_shape": "d", "thickness": 6}),
    ("gear-train", "gear-train", {}),
    ("gear-train-4", "gear-train", {"stages": 4, "module": 1, "bore": 3, "output_bore": 6}),
    ("gear-train-1-noframe", "gear-train", {"stages": 1, "frame": False}),
    ("cycloidal-drive", "cycloidal-drive", {}),
    ("cycloidal-drive-holes", "cycloidal-drive", {"disc_bore": 22, "output_holes": 6, "pins": 20, "pin_circle_diameter": 80}),
    ("cycloidal-reducer", "cycloidal-reducer", {}),
    ("cycloidal-reducer-bore", "cycloidal-reducer", {"bore": 5, "output_shape": "d"}),
    ("cycloidal-reducer-hex", "cycloidal-reducer", {"output_shape": "hex", "pins": 16, "pin_circle_diameter": 70}),
    ("pulley", "pulley", {}),
    ("pulley-bottom-hub", "pulley", {"flanges": "bottom", "bore": 5, "hub": 6}),
    ("pulley-none", "pulley", {"flanges": "none", "teeth": 40}),
    ("pulley-gt2-3-hub", "pulley", {"belt": "gt2_3", "teeth": 24, "bore": 5, "hub": 5}),
    ("pulley-htd3", "pulley", {"belt": "htd_3m", "teeth": 20}),
    ("pulley-htd5", "pulley", {"belt": "htd_5m", "teeth": 30, "belt_width": 15, "bore": 8}),
    ("pulley-t2.5", "pulley", {"belt": "t2_5", "teeth": 30}),
    ("pulley-t5", "pulley", {"belt": "t5", "teeth": 24, "belt_width": 10}),
    ("pulley-xl", "pulley", {"belt": "xl", "teeth": 16}),
    ("pulley-mxl-small", "pulley", {"belt": "mxl", "teeth": 12, "belt_width": 3}),
    # Laid on another plane: each part's print face no longer faces -Z in the design.
    ("pulley-xz", "pulley", {"plane": "XZ", "bore": 5, "hub": 5}),
    ("geneva-yz", "geneva", {"plane": "YZ"}),
    ("worm-xz", "worm", {"plane": "XZ", "wheel_teeth": 20}),
    ("sprocket", "sprocket", {}),
    ("sprocket-bicycle-hub", "sprocket", {"chain": "bike_1_8", "teeth": 30, "bore": 10, "hub": 8}),
    ("sprocket-04b-9", "sprocket", {"chain": "04b", "teeth": 9}),
    ("sprocket-06b-6", "sprocket", {"chain": "06b", "teeth": 6}),
    ("ratchet", "ratchet", {}),
    ("ratchet-cw-hub", "ratchet", {"direction": "cw", "bore": 6, "hub": 5, "teeth": 30, "diameter": 80}),
    ("ratchet-28", "ratchet", {"teeth": 28}),
    ("ratchet-35", "ratchet", {"teeth": 35}),
    ("geneva", "geneva", {}),
    ("geneva-3", "geneva", {"slots": 3}),
    ("geneva-12", "geneva", {"slots": 12, "centre_distance": 60, "bore": 4}),
    ("geneva-4-bores", "geneva", {"slots": 4, "bore": 5, "driver_bore": 4, "centre_distance": 50}),
]

# Errors the print check finds that are not support problems OmiGears can fix: (cases, bodies,
# kind) as fnmatch patterns, and why. docs/audits/omigears-support-free.md says more of each.
ACCEPTED = [
    ("pulley*", "Pulley GT2 2 mm *", "wall",
     "real, and the belt's: a GT2 2 mm pulley's lands are 0.4-0.6 mm wide once the grooves take the printing room, under one or two printed lines; the reply warns"),
    ("pulley*", "Pulley MXL *", "wall", "real, and the belt's: an MXL pulley's lands are about 0.3 mm wide; the reply warns"),
    ("*64p", "* 64P", "wall",
     "real: 64P teeth are about 0.6 mm thick at the pitch circle and 0.2 mm at the tips, under one printed line towards the tips; the spur's reply warns, the internal gear's of its pinion does not yet"),
    ("worm-exact", "Worm m2 x1 RH", "overhang", "machined (Made by: Machining): one piece standing on an end, not printed; a printed worm is two halves"),
    ("ratchet-35", "Pawl *", "wall",
     "real: 35 teeth round 50 mm leave the pawl's tip a finger thinner than a printed line at its heel; the reply warns, and fewer or higher teeth make it thicker"),
]

# The direction each body prints upwards, in its own frame: OmiGears draws every part on its own
# XY plane, its print face on the bottom; a printed worm's halves lie on their cut along X.
OWN_UP = [("* half 1", [0.0, 1.0, 0.0]), ("* half 2", [0.0, -1.0, 0.0])]


def own_up(body):
    return next((up for pattern, up in OWN_UP if fnmatch.fnmatchcase(body, pattern)), [0.0, 0.0, 1.0])


class Audit:
    """Both plugins installed in a scratch plugins folder of their own, and the designs the cases
    make, in `keep` or a scratch folder."""

    def __init__(self, keep=None):
        self.work = Path(tempfile.mkdtemp(prefix="omigears-audit-"))
        self.plugins = self.work / "plugins"
        self.plugins.mkdir()
        self.designs = Path(keep) if keep else self.work / "designs"
        self.designs.mkdir(parents=True, exist_ok=True)
        self.approval = {pid: self.run("install", [cmd("plugin.install", path=str(built.package(pid)))])[0]["approval"] for pid in ("omigears", "omiprint")}

    def close(self):
        shutil.rmtree(self.work, ignore_errors=True)

    def run(self, tag, steps, design_in=None, save=None):
        """Runs `steps` headless (in `design_in`, or a new design) and returns their results. Raises
        RuntimeError with SolidCraft's message when a step fails."""
        script, results = self.work / f"{tag}.json", self.work / f"{tag}-results.json"
        script.write_text(json.dumps(steps), encoding="utf-8")
        results.unlink(missing_ok=True)
        args = [CLI, "run", str(script), "--results", "--json-out", str(results), "--quiet", "--plugins-dir", str(self.plugins)]
        if design_in:
            args += ["--in", str(design_in)]
        if save:
            args += ["--save", str(save)]
        done = subprocess.run(args, capture_output=True, text=True)
        if done.returncode:
            raise RuntimeError((done.stderr or "").strip()[:1500])
        data = json.loads(results.read_text(encoding="utf-8"))
        return data["results"] if isinstance(data, dict) else data

    def entry(self, plugin, name, params):
        return cmd("plugin.run", path=str(self.plugins / plugin), approval=self.approval[plugin], entry=name, params=params)

    def check(self, tag, design, bodies, up):
        """OmiPrint's print check of `bodies` in `design`, standing `up` (marked or z)."""
        ran = self.run(tag, [self.entry("omiprint", "print-check", {"up": up, "bodies": [{"body": b} for b in bodies]})], design_in=design)
        return ran[0].get("result", ran[0])

    def case(self, case):
        """Runs one case: the entry, then the check of every body it made. Returns what it found."""
        name, entry, params = case
        found = {"case": name, "entry": entry, "params": params, "bodies": []}
        design = self.designs / f"{name}.sc"
        try:
            made = self.run(name, [self.entry("omigears", entry, params)], save=design)[0]
            reply = made.get("result", made)
            found["reply"] = reply
            bodies = reply.get("bodies") or [reply.get("body")]
            unmarked = [b for b in bodies if b not in (reply.get("print_faces") or [])]
            if unmarked:
                found["error"] = f"no print face marked on {unmarked}; warnings: {reply.get('warnings')}"
                return found
            # Where each body's component is placed, to tell its print direction in the design.
            comps = self.run(f"{name}-places", [cmd("component.list", compact=True, bodies=True)], design_in=design)[0]
            check = self.check(f"{name}-check", design, bodies, "marked")
            for b in check.get("bodies", []):
                placed, transform = placement(comps, b["body"])
                expected = turned(transform, own_up(b["body"])) if transform else own_up(b["body"])
                stood = b["up"]
                result = {"body": b["body"], "standing": b["standing"], "up": stood, "status": b["status"], "problems": b["problems"]}
                if not near(stood, expected):
                    # The check stood it otherwise than its print face: lay it so, and check it again.
                    if "no print face" not in b["standing"]:
                        result["error"] = f"stood {stood}, but its print face faces {expected}"
                    else:
                        result = self.relaid(name, design, b["body"], placed, transform, expected) or result
                        result["note"] = f"the check found no print face ({b['standing']})"
                found["bodies"].append(result)
        except RuntimeError as e:
            found["error"] = str(e)
        return found

    def relaid(self, name, design, body, occurrence, transform, up):
        """The check of `body` as it lies once its placement is turned so that `up` is +Z. The
        design's joints go first: they would hold the part where it was."""
        if occurrence is None:
            return None
        relaid = self.work / f"{name}-{abs(hash(body))}.sc"
        r = align(up)
        rows = [rotate(r, transform[i][:3]) for i in range(3)] + [rotate(r, transform[3][:3])]
        matrix = [v for i in range(3) for v in (rows[0][i], rows[1][i], rows[2][i], rows[3][i])]
        joints = self.run(f"{name}-joints", [cmd("joint.list")], design_in=design)[0].get("joints", [])
        unjoined = [cmd("joint.delete", joint=j["id"]) for j in joints]
        self.run(f"{name}-lay", unjoined + [cmd("occurrence.move", occurrence=occurrence, to_matrix=matrix)], design_in=design, save=relaid)
        check = self.check(f"{name}-recheck", relaid, [body], "z")
        b = check["bodies"][0]
        return {"body": body, "standing": f"its print face, {up} up, laid so by the audit", "up": up, "status": b["status"], "problems": b["problems"]}


IDENTITY = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]


def placement(comps, body):
    """The first occurrence of the component holding `body` and its transform (rows: the images of
    X, Y, Z and the origin), as component.list gives them; (None, None) for a body of the design."""
    for c in comps.get("components", []):
        if body in (c.get("bodies") or []):
            occ = (c.get("occurrences") or [{}])[0]
            return occ.get("id"), occ.get("transform") or IDENTITY
    return None, None


def turned(transform, d):
    return [sum(d[k] * transform[k][i] for k in range(3)) for i in range(3)]


def near(a, b):
    return all(abs(x - y) < 1e-3 for x, y in zip(a, b))


def align(u):
    """The rotation (rows) that turns the unit vector `u` to +Z."""
    n = math.sqrt(sum(x * x for x in u))
    u = [x / n for x in u]
    if u[2] < -0.999999:
        return [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]
    # Rodrigues: about u x z by the angle between them.
    k = [u[1], -u[0], 0.0]
    c = u[2]
    f = 1.0 / (1.0 + c)
    kx, ky, kz = k
    return [[c + kx * kx * f, kx * ky * f - kz, kx * kz * f + ky], [ky * kx * f + kz, c + ky * ky * f, ky * kz * f - kx], [kz * kx * f - ky, kz * ky * f + kx, c + kz * kz * f]]


def rotate(r, v):
    return [sum(r[i][j] * v[j] for j in range(3)) for i in range(3)]


def accepted(case, body, problem):
    """Why ACCEPTED lets this error of `body` in `case` pass, or None."""
    for cases, bodies, kind, why in ACCEPTED:
        if fnmatch.fnmatchcase(case, cases) and fnmatch.fnmatchcase(body, bodies) and problem["kind"] == kind:
            return why
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("cases", nargs="*")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--json")
    ap.add_argument("--keep")
    a = ap.parse_args()
    cases = [c for c in CASES if not a.cases or any(fnmatch.fnmatchcase(c[0], w) for w in a.cases)]
    if not cases:
        sys.exit(f"no case matches {a.cases}; the cases are {', '.join(c[0] for c in CASES)}")
    audit = Audit(a.keep)
    failed = 0
    results = []
    try:
        with ThreadPoolExecutor(max_workers=max(1, a.jobs)) as pool:
            for found in pool.map(audit.case, cases):
                results.append(found)
                head = f"{found['case']} ({found['entry']} {json.dumps(found['params'])})"
                if "error" in found:
                    failed += 1
                    print(f"FAIL {head}: {found['error']}", flush=True)
                    continue
                bad = []
                lines = []
                for b in found["bodies"]:
                    errors = [p for p in b["problems"] if p["severity"] == "error"]
                    known = [(p, accepted(found["case"], b["body"], p)) for p in errors]
                    unexplained = [p for p, why in known if why is None]
                    if "error" in b or unexplained:
                        bad.append(b["body"])
                    lines.append(f"  {b['body']}: {b['status']}, standing on {b['standing']}" + (f" [{b['note']}]" if "note" in b else "") + (f" ERROR {b['error']}" if "error" in b else ""))
                    for p in b["problems"]:
                        why = accepted(found["case"], b["body"], p) if p["severity"] == "error" else None
                        lines.append(f"    {p['severity']} {p['kind']}: {p['what']} at {p['at']}" + (f" (accepted: {why})" if why else ""))
                failed += bool(bad)
                print(("FAIL " if bad else "ok   ") + head, flush=True)
                print("\n".join(lines), flush=True)
    finally:
        audit.close()
    if a.json:
        Path(a.json).write_text(json.dumps(results, indent=1), encoding="utf-8")
    print(f"{len(cases) - failed} of {len(cases)} cases print without support" + ("" if not failed else f"; {failed} do not"))
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
