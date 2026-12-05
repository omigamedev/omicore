"""Edit part's host cases, which make_plugin_tests.py writes with OmiLaser's other cases, and the
designs they start from: a part of each kind made by OmiLaser and saved, the user having moved it
(each placement a quarter turn about Z and 100 mm up) or turned it on its joint (a gear's stack 30
degrees), and an edit of it that gives `op`, the record's key, and the inputs it changes.

Before a case is written, what the edit makes is checked against a new run of the edited inputs,
moved or turned the same way: every body's name, volume and box, and the names OmiLaser Export
finds the parts by, every sketch's and every component's. With OmiLaser Export's package built
(./build.sh --plugin omilaser-export), both designs are exported to LightBurn too, and the two
files must be the same but for the design's name. Each case then expects the reply's `edited`, its record, and the print
faces and joints the new run names; `edit-part` expects interactive_required (headless SolidCraft
opens no form)."""
import re
import sys

import built
from plugin_tests import TOLERANCE, Failed, body, cmd, contains

# A quarter turn about Z, then 100 up, as a placement's row-major 3 x 4 matrix.
T = [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 100]

TAG = [{"type": "body", "name": "Tag"}]
SHELL = [{"type": "body", "name": "Shell"}]

# case: (entry, the run recorded, the design it is made in, the edit's inputs, what the user did
# to it: "moved" (every placement by T), or (the joint driven, degrees, its name after the edit))
EDITS = {
    "plate-edit-moved": ("plate", {"columns": 4, "rows": 3}, None, {"columns": 6}, "moved"),
    "plate-template-edit-moved": ("plate", {"kind": "template", "source": SHELL, "sheet": 1}, "shell.sc", {"kind": "template", "trace": "window", "margin": 10}, "moved"),
    "box-edit-moved": ("box", {"lid": "hinge", "length": 50, "width": 40, "height": 25, "grid": "none"}, None, {"height": 30}, "moved"),
    "gear-plate-edit-turned": ("gear-plate", {"teeth": 12, "layers": 2}, None, {"teeth": 14}, ("Gear z12 m2 layer 1 axis", 30, "Gear z14 m2 layer 1 axis")),
    "engrave-jig-edit-moved": ("engrave-jig", {"part": TAG, "rows": 1, "columns": 2}, "jig-parts.sc", {"columns": 3}, "moved"),
    "laser-pieces-edit-moved": ("laser", {"mode": "pieces", "piece": "joint"}, None, {"mode": "pieces", "play": 0.1}, "moved"),
}

WHAT = {
    "plate-edit-moved": "The recorded grid plate 4 x 3, which the user turned a quarter and lifted 100 mm, made 6 pitches long: changed in place where the user put it, its sheet metal with it, named as a new run names it",
    "plate-template-edit-moved": "The recorded trim template of the shell, turned a quarter and lifted 100 mm, made a window 10 mm round it: its silhouette read again, and the template made again in its component where the user put it",
    "box-edit-moved": "The recorded living-hinge box, its panels laid flat and assembled, every placement turned a quarter and lifted 100 mm, made 30 high: changed in place where the user put each panel",
    "gear-plate-edit-turned": "The recorded two-layer gear, turned 30 degrees on its joint, given 14 teeth: changed in place, its joints made again in one call and turned as far, every layer named as a new run names it",
    "engrave-jig-edit-moved": "The recorded jig of two pockets round the tag and its artwork, turned a quarter and lifted 100 mm, given a third pocket: changed in place where the user put them",
    "laser-pieces-edit-moved": "The recorded finger-joint pair, turned a quarter and lifted 100 mm, cut with 0.1 mm of play: changed in place where the user put it",
}


def matrix(transform):
    """A placement as component.list gives it (rows: the images of X, Y and Z, then the origin's;
    none: where it was made) as a row-major 3 x 4 matrix."""
    if not transform:
        return [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]
    return [transform[r][i] for i in range(3) for r in range(4)]


def unnamed(project):
    """A LightBurn project OmiLaser Export wrote, without the design's name its notes start with:
    a recorded design and a new one are named otherwise."""
    return re.sub(r"(OmiLaser Export [^:&]*: )[^&]*&#10;", r"\1&#10;", project, count=1)


def then_t(m):
    """The row-major 3 x 4 placement `m`, then T."""
    a = [T[0:4], T[4:8], T[8:12], [0, 0, 0, 1]]
    b = [m[0:4], m[4:8], m[8:12], [0, 0, 0, 1]]
    out = [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(3)]
    return [round(v, 9) + 0.0 for row in out for v in row]


class Edits:
    """The edit cases of OmiLaser's PluginTests `laser`; `designs` holds the steps of the designs
    the cases start from, which the recorded designs are added to."""

    def __init__(self, laser, designs):
        self.laser, self.designs = laser, designs
        self.exporter = False
        try:
            zip_path = built.package("omilaser-export")
        except built.NotBuilt as e:
            print(f"edit cases: OmiLaser Export is not built, so the edits' exports are not compared ({e})")
        else:
            laser.run([cmd("plugin.install", path=str(zip_path))])
            self.exporter = True

    def user(self, steps, how):
        """The steps that do to what `steps` make, in a new design, what the user did: each
        placement the run made moved by T, learnt from a run of them, or the joint driven."""
        if how != "moved":
            joint, value, _ = how
            return [cmd("joint.drive", joint=joint, value=value)]
        listed = self.laser.run(steps + [cmd("component.list", compact=True)])[-1]
        moves = []
        for c in listed["components"]:
            for o in c.get("occurrences", []) if c["id"] != 0 else []:
                if o.get("parent") == 0:
                    moves.append(cmd("occurrence.move", occurrence=o["id"], to_matrix=then_t(matrix(o.get("transform")))))
        return moves

    def base(self, design):
        """The steps of the design a case's run is made in (none: a new one)."""
        return list(self.designs[design]) if design else []

    def recorded(self, name):
        """The steps that make the design case `name` edits: its design, the run, and then what the
        user did."""
        entry, made, design, _, how = EDITS[name]
        steps = self.base(design) + [self.laser.entry(entry, made)]
        return steps + self.user(steps, how)

    def made(self, steps, at, design, export):
        """What `steps` leave in `design` (none: a new one): step `at`'s reply, every body as a case
        gives it, every sketch's name and every component's, sorted, the features that fail, and
        the LightBurn project OmiLaser Export writes of it (none without the exporter)."""
        out = self.laser.work / export
        tail = [cmd("inspect.measure"), cmd("document.inspect", measure=False, timeline="summary", bodies=False), cmd("component.list", compact=True)]
        if self.exporter:
            tail.append(cmd("file.export", path=str(out), format="omilaser-export.lbrn2", options={}))
        ran = self.laser.run(steps + tail, design_in=design)
        measured, inspected, listed = ran[len(steps)], ran[len(steps) + 1], ran[len(steps) + 2]
        return {
            "reply": ran[at].get("result", ran[at]),
            "bodies": [body(b) for b in measured.get("bodies", [])],
            "sketches": sorted(s["name"] for s in inspected.get("sketches", [])),
            "components": sorted(c["name"] for c in listed["components"] if c["id"] != 0),
            "failing": [f["name"] for f in inspected["timeline"] if f.get("error")],
            "export": unnamed(out.read_text(encoding="utf-8")) if self.exporter else None,
        }

    def check(self, name):
        """What the reply of case `name`'s edit holds, once what it makes is checked against a new
        run of its edited inputs moved or turned the same way. Raises Failed when they differ."""
        entry, made, design, change, how = EDITS[name]
        saved, _ = self.laser.make_design(f"recorded-{name}.sc", self.designs[f"recorded-{name}.sc"])
        edited = self.made([self.laser.entry(entry, {**change, "op": "1"})], 0, saved, f"{name}-edited.lbrn2")
        run = self.base(design) + [self.laser.entry(entry, {**made, **change})]
        again = how if how == "moved" else (how[2], how[1], how[2])
        fresh = self.made(run + self.user(run, again), len(run) - 1, None, f"{name}-new.lbrn2")
        if edited["failing"]:
            raise Failed(f"the edit leaves features failing: {edited['failing']}")
        if edited["reply"].get("edited") not in ("in place", "rebuilt"):
            raise Failed(f"the edit's reply says no edit: {edited['reply']}")
        by_name = lambda bodies: {b["name"]: b for b in bodies}  # noqa: E731
        now, new = by_name(edited["bodies"]), by_name(fresh["bodies"])
        if sorted(now) != sorted(new):
            raise Failed(f"the edit made {sorted(now)}, a new run {sorted(new)}")
        differ = [n for n in new if not contains(now[n], new[n], TOLERANCE)]
        if differ:
            raise Failed(f"the edit's {', '.join(differ)} differ from a new run's: {[now[n] for n in differ]} against {[new[n] for n in differ]}")
        for key in ("sketches", "components"):
            if edited[key] != fresh[key]:
                raise Failed(f"the edit's {key} are {edited[key]}, a new run's {fresh[key]}")
        if self.exporter and edited["export"] != fresh["export"]:
            raise Failed(f"OmiLaser Export writes the edited design otherwise than a new run's: see {self.laser.work}")
        exported = ", exported the same" if self.exporter else ""
        print(name, f"{edited['reply']['edited']}: {len(now)} bodies, {len(edited['sketches'])} sketches and {len(edited['components'])} components as a new run makes them{exported}")
        expect = {"edited": edited["reply"]["edited"], "record": "1"}
        for key in ("joints", "print_faces"):
            if fresh["reply"].get(key):
                expect[key] = fresh["reply"][key]
        return expect

    def add(self, cases, only):
        """Adds the recorded designs to the designs, and the cases to `cases`: every edit checked
        against a new run first, or those `only` names."""
        wanted = [n for n in EDITS if not only or n in only]
        for name in wanted:
            self.designs[f"recorded-{name}.sc"] = self.recorded(name)
        failed = []
        for name in wanted:
            entry, _, _, change, _ = EDITS[name]
            try:
                expect = self.check(name)
            except Failed as e:
                print(f"{name}: FAILED: {e}")
                failed.append(name)
                continue
            cases.append((name, entry, WHAT[name], {**change, "op": "1"}, f"recorded-{name}.sc", expect, None, True))
        if failed:
            sys.exit(f"edit cases: {len(failed)} edits differ from a new run's, so nothing was written: {', '.join(failed)}")
        if not only or "edit-part" in only:
            if "recorded-box-edit-moved.sc" not in self.designs:
                self.designs["recorded-box-edit-moved.sc"] = self.recorded("box-edit-moved")
            cases.append(("edit-part", "edit", "Edit part finds the record of a panel the box made, placed again in the assembled box, and asks for the box's form; outside the app SolidCraft answers that the form needs it",
                          {"part": [{"type": "body", "name": "Box 50 x 40 x 25 back"}]}, "recorded-box-edit-moved.sc", None, "interactive_required"))
