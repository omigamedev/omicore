"""Host tests for any Omi plugin: the cases `solidcraft-cli plugin test` runs (a plugin's
plugin-tests/*.json), written from what the built plugin makes in a headless SolidCraft.

A plugin's tools/make_plugin_tests.py lists its cases, and the designs some of them start from, and
hands them to PluginTests.write:

    sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))
    from plugin_tests import PluginTests, cmd

    tests = PluginTests("omiprint")  # the package ./build.sh --plugin omiprint made, installed
    designs = {"two-parts.sc": [tests.entry("split", {}), cmd("occurrence.move", ...)]}
    cases = [
        ("printer", "printer", "Defaults: a P2S with a 0.4 mm nozzle", {}),
        ("split-twice", "split", "A split part split again", {"parts": 2}, "two-parts.sc", None, None, True),
    ]
    tests.write(designs, cases, only=sys.argv[1:])

A case (see Case) runs its entry once, in a new design or the one it names, and what the entry made
is measured as plugin test measures it: the number of bodies, their total volume, and each body's
name, volume and bounding box (unless the case leaves the bodies out). That becomes what plugin
test expects, to 0.1 % (TOLERANCE) or the case's own tolerance: a feature smaller than that of the
body it is on (a counterbore's layer in a plate) needs a smaller one, or a value of the reply. Two
cases of one entry whose expectations each hold for what the other makes are noted as the cases are
written: a change that made one build the other's part would pass both.

A case that expects an error runs too, and must fail: a refusal of the input (invalid_input)
expects the plugin's reason as well, the text after its name in SolidCraft's message. The field the
plugin names cannot be expected: SolidCraft leaves it out of the message, and a case can check
only the error's kind and its message.

Nothing is written until every case has run. A case that cannot be written (its entry or one of
its features fails, its reply lacks a value it expects, an error case's entry succeeds) is
reported, and when any is, the tests folder is left as it was and the script exits non-zero; so
does a case named on the command line that the list does not have. Then each case's file is
replaced in one step, and, when every case is written, the files of cases no longer listed go last.

`make_plugin_tests.py --into <folder> [case ...]` writes into that folder instead of the plugin's
plugin-tests/, making there the designs the cases need: to see what would change (diff -r) and
leave the cases as they are.

write's `faces`, a function from a case's reply to the bodies it should have laid on a print face
(OmiWheels: its `bodies`), makes every case expect its reply's `print_faces` too (a run that prints
nothing, only bought parts shown, names none): a case where SolidCraft laid any other cannot be
written, and from then on a face SolidCraft refuses (the part keeps none and the reply warns) fails
the case.

Every run is a headless `solidcraft-cli run` with a scratch plugins folder (--plugins-dir) made for
these tests and removed after them: the plugins the user installed are never used or changed. The
plugin installed there is the package ./build.sh made last (tools/built.py), of the version its
crate has: a package an older build left is refused.

Needs Python 3.8, and solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import atexit
import collections
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import built

ROOT = Path(__file__).resolve().parent.parent  # the workspace
CLI = os.environ.get("SOLIDCRAFT_CLI") or shutil.which("solidcraft-cli") or r"C:\Program Files\SolidCraft\solidcraft-cli.exe"

# How far a number a case expects may be off, unless the case gives its own: relative, or absolute
# below 1, as plugin test reads it.
TOLERANCE = 0.001

# A case: its file name (without .json), the entry, what it shows, the entry's inputs, the design it
# starts from (a file in the tests folder; none: a new design), values the reply holds (checked
# here, and expected by plugin test), the kind of error it expects instead (run here too, it must
# fail), whether each body's name, volume and bounding box are expected (False: only how many bodies
# there are and their total volume), and its tolerance (None: TOLERANCE).
Case = collections.namedtuple("Case", "name entry description params design reply error boxes tolerance", defaults=(None, None, None, True, None))


class Failed(Exception):
    """A script SolidCraft stopped, one of its steps failing (`error`: {step, command, error} as
    SolidCraft gives it, when it does), or a case that cannot be written: what its entry made is
    not what the case says."""

    def __init__(self, message, error=None):
        super().__init__(message)
        self.error = error or {}


def replace(path, text=None, source=None):
    """Writes `text` (or copies the file `source`) to `path` in one step: a run stopped halfway
    leaves the file as it was, never cut short."""
    part = path.with_name(path.name + ".part")
    if source is not None:
        shutil.copyfile(source, part)
    else:
        part.write_text(text, encoding="utf-8")
    os.replace(part, path)


def cmd(command_id, params_=None, /, **params):
    """A step of a script: the command and its parameters, given as a dict or as keywords."""
    return {"command": command_id, "params": params_ if params_ is not None else params}


def sig7(x):
    """A volume as the cases give it: to 7 significant digits."""
    return float(f"{x:.7g}") + 0.0  # 0, not -0


def box(b):
    """A bounding box as the cases give it: {min, max}, to 0.1 µm."""
    return {k: [round(v, 4) + 0.0 for v in b[k]] for k in ("min", "max")}


def body(b):
    """A body as inspect.measure gives it, as the cases give it: its name, volume and box (only the
    name when it could not be measured)."""
    out = {"name": b["name"]}
    if "volume_mm3" in b:
        out["volume_mm3"] = sig7(b["volume_mm3"])
    if "bbox" in b:
        out["bbox"] = box(b["bbox"])
    return out


def options(args):
    """The case names a make_plugin_tests.py command line gives, and its --into folder (or None)."""
    names, into, args = [], None, list(args)
    while args:
        arg = args.pop(0)
        if arg == "--into":
            if not args:
                sys.exit("plugin_tests.py: --into needs a folder")
            into = Path(args.pop(0)).resolve()
        elif arg.startswith("-"):
            sys.exit(f"plugin_tests.py: no option {arg}; make_plugin_tests.py takes [--into <folder>] [case ...]")
        else:
            names.append(arg)
    return names, into


def design_text(path):
    """A design as `solidcraft-cli textconv` prints it for git diff: without the caches a save
    writes afresh, and here without the version of the file format, so the same design reads the
    same when it is saved again, or by a later SolidCraft that saves it no differently. A design
    takes its name from its file's: compare designs saved under the same file name. None: it cannot
    be read."""
    done = subprocess.run([CLI, "textconv", str(path)], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if done.returncode:
        return None
    return re.sub(r'"format": ?"solidcraft(-container)?/\d+"', '"format": ""', done.stdout)


def contains(actual, expected, tolerance=TOLERANCE):
    """Whether `actual` holds `expected`, as plugin test reads a case's expectations: every key of
    an expected object, with a value it holds; an array of the same length, item by item; a number
    within `tolerance` (relative, or absolute below 1); anything else equal."""
    number = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)  # noqa: E731
    if isinstance(expected, dict):
        return isinstance(actual, dict) and all(k in actual and contains(actual[k], v, tolerance) for k, v in expected.items())
    if isinstance(expected, list):
        return isinstance(actual, list) and len(actual) == len(expected) and all(contains(a, e, tolerance) for a, e in zip(actual, expected))
    if number(expected) and number(actual):
        return abs(actual - expected) <= tolerance * max(abs(expected), 1.0)
    return actual == expected


def model(measured, boxes=True):
    """What a case expects of the design its entry made, in the shape inspect.measure gives it: the
    number of bodies and their total volume, and with `boxes` each body's name, volume and box."""
    expect = {"body_count": measured["body_count"], "total": {"volume_mm3": measured["volume_mm3"]}}
    if boxes:
        expect["bodies"] = measured["bodies"]
    return expect


def alike(written):
    """The cases of one entry, among `written` ({name: (case, measured)}), whose expectations hold
    for what another of them made: (name, other, how far apart their total volumes are)."""
    found = []
    for (a, (case, _)), (b, (other, made)) in itertools.permutations(written.items(), 2):
        expect = case["expect"]
        if other["entry"] != case["entry"] or "model" not in expect or made is None:
            continue
        tolerance = expect.get("tolerance", TOLERANCE)
        reply = {"result": made["reply"]}
        shape = {"body_count": made["body_count"], "total": {"volume_mm3": made["volume_mm3"]}, "bodies": made["bodies"]}
        if contains(reply, expect.get("reply", {}), tolerance) and contains(shape, expect["model"], tolerance):
            volume = expect["model"]["total"]["volume_mm3"]
            found.append((a, b, abs(volume - made["volume_mm3"]) / max(abs(volume), 1.0)))
    return found


class PluginTests:
    """A built plugin, installed in a scratch plugins folder of its own (the package ./build.sh
    made last, unless `zip_path` names another), and the folder its cases are written to (default:
    plugins/<id>/plugin-tests). close() removes the scratch folder; write() closes when it is done,
    and so does the end of the script. Exits, saying what to build, when the plugin's crate has a
    version that no package built yet has."""

    def __init__(self, plugin_id, zip_path=None, tests=None):
        # What it prints (SolidCraft's reasons, the replies) is UTF-8, piped too: Windows' code
        # page has no − or ≤, and printing one would stop the run.
        sys.stdout.reconfigure(encoding="utf-8", errors="replace", line_buffering=True)
        self.id = plugin_id
        self.tests = Path(tests) if tests else ROOT / "plugins" / plugin_id / "plugin-tests"
        if zip_path is None:
            try:
                zip_path = built.package(plugin_id)
            except built.NotBuilt as e:
                sys.exit(f"plugin_tests.py: {e}")
        self.work = Path(tempfile.mkdtemp(prefix=f"{plugin_id}-tests-"))
        self.plugins = self.work / "plugins"
        self.plugins.mkdir()
        atexit.register(self.close)
        self.approval = self.install(zip_path)

    def close(self):
        """Removes the scratch folder: the plugin installed there, and the designs saved there."""
        shutil.rmtree(self.work, ignore_errors=True)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def run(self, steps, design_in=None, save=None):
        """Runs a list of commands in a new headless design (or `design_in`) and returns their
        results; `save` keeps the design they leave. Raises Failed when SolidCraft stops."""
        script, results = self.work / "steps.json", self.work / "results.json"
        script.write_text(json.dumps(steps), encoding="utf-8")
        results.unlink(missing_ok=True)
        args = [CLI, "run", str(script), "--results", "--json-out", str(results), "--quiet", "--plugins-dir", str(self.plugins)]
        if design_in:
            args += ["--in", str(design_in)]
        if save:
            args += ["--save", str(save)]
        done = subprocess.run(args, capture_output=True, text=True, encoding="utf-8", errors="replace")
        data = json.loads(results.read_text(encoding="utf-8")) if results.exists() else None
        if done.returncode:
            error = data.get("error") if isinstance(data, dict) else None
            if error:
                raise Failed(f"step {error.get('step')} ({error.get('command')}): {error.get('error')}", error)
            raise Failed((done.stderr or done.stdout or "").strip()[-800:])
        return data["results"] if isinstance(data, dict) else data

    def install(self, zip_path):
        """Installs a plugin's zip into the scratch plugins folder, as Install does: the approval
        plugin.run asks for. Keeps the plugin's name, which SolidCraft's messages start with."""
        installed = self.run([cmd("plugin.install", path=str(zip_path))])[0]
        self.name = installed["name"]
        return installed["approval"]

    def entry(self, name, params):
        """The step that runs the plugin's entry `name` with `params`."""
        return cmd("plugin.run", path=str(self.plugins / self.id), approval=self.approval, entry=name, params=params)

    def measure(self, entry, params, design=None):
        """Runs `entry` with `params` in a new design (or the design file `design`) and measures
        what it made as plugin test does (inspect.measure): {reply, body_count, volume_mm3, bodies,
        bbox, failing}. The total volume is to 7 significant digits, each body is as body() gives
        it, and `bbox` holds all of them (none: there is no body); `failing` names the features of
        the design that fail. Raises Failed when SolidCraft stops."""
        steps = [self.entry(entry, params), cmd("inspect.measure"), cmd("document.inspect", measure=False, timeline="summary", bodies=False)]
        ran, measured, inspected = self.run(steps, design_in=design)
        bodies = [body(b) for b in measured.get("bodies", [])]
        boxes = [b["bbox"] for b in bodies if "bbox" in b]
        whole = None
        if boxes:
            whole = {"min": [min(b["min"][i] for b in boxes) for i in range(3)], "max": [max(b["max"][i] for b in boxes) for i in range(3)]}
        return {
            "reply": ran.get("result", ran),
            "body_count": measured["body_count"],
            "volume_mm3": sig7(measured["total"]["volume_mm3"]),
            "bodies": bodies,
            "bbox": whole,
            "failing": [f["name"] for f in inspected["timeline"] if f.get("error")],
        }

    def write_case(self, name, case):
        """Writes a case into the tests folder as <name>.json, in one step."""
        replace(self.tests / f"{name}.json", json.dumps(case, indent=2, ensure_ascii=False) + "\n")

    def make_design(self, name, steps):
        """Runs `steps` in a new design and saves it in the scratch folder, for cases to start from:
        (where it is, whether it differs from the tests folder's `name`). It is not saved in the
        tests folder itself, so SolidCraft leaves no <name>.bak there, and whether it differs is
        read from the designs (design_text): each save writes new bytes, even of the same design."""
        saved, kept = self.work / "designs" / name, self.tests / name
        saved.parent.mkdir(exist_ok=True)
        self.run(steps, save=saved)
        now = design_text(saved)
        return saved, not (now is not None and kept.exists() and design_text(kept) == now)

    def save_design(self, name, steps):
        """Runs `steps` in a new design and keeps it in the tests folder as `name`, in one step,
        when it differs from the design there: whether it did. For a script that writes its own
        cases (OmiLaser Export's); write() keeps the designs it makes only once every case ran."""
        saved, changed = self.make_design(name, steps)
        if changed:
            self.tests.mkdir(parents=True, exist_ok=True)
            replace(self.tests / name, source=saved)
        return changed

    def refusal(self, c, design):
        """What error case `c` expects, from running its entry in `design` (None: a new design):
        its kind, and for a refusal of the input (invalid_input) the reason the plugin gives, which
        SolidCraft's message holds after the plugin's name. The kind itself plugin test checks.
        Raises Failed when the entry succeeds, or SolidCraft stops before it runs."""
        try:
            self.run([self.entry(c.entry, c.params)], design_in=design)
        except Failed as e:
            if e.error.get("command") != "plugin.run":
                raise Failed(f"it expects the error {c.error}, and SolidCraft stopped before its entry ran: {e}") from None
            expect = {"error": c.error}
            text, prefix = e.error.get("error") or "", f"{self.name}: "
            if c.error == "invalid_input" and text.startswith(prefix) and text[len(prefix):].strip():
                expect["message"] = text[len(prefix):]
            return expect
        raise Failed(f"its entry succeeded, and the case expects the error {c.error}")

    def case(self, c, made, faces=None):
        """Case `c` as plugin test reads it, from what its entry makes now, in the design `made`
        holds for it ({file: (path, changed)}) or else the tests folder's, and what the entry made
        as measure() gives it (None for an error case). Raises Failed when it cannot be written."""
        case = {"entry": c.entry, "description": c.description, "params": c.params}
        design = None
        if c.design:
            case["design"] = c.design
            design = made[c.design][0] if c.design in made else self.tests / c.design
            if not design.is_file():
                raise Failed(f"it starts from {c.design}, which neither the designs given nor {self.tests} hold")
        if c.error:
            case["expect"] = self.refusal(c, design)
            print(c.name, case["expect"])
            return case, None
        measured = self.measure(c.entry, c.params, design)
        if measured["failing"]:
            raise Failed(f"features fail: {measured['failing']}")
        expect = {}
        reply = dict(c.reply or {})
        if faces:
            wanted, laid = faces(measured["reply"]), measured["reply"].get("print_faces", [])
            if sorted(laid) != sorted(wanted):
                raise Failed(f"SolidCraft laid {laid} on print faces, not {wanted}; warnings: {measured['reply'].get('warnings')}")
            # A run that prints nothing (only bought parts, shown) names no faces.
            if "print_faces" in measured["reply"]:
                reply.setdefault("print_faces", laid)
        tolerance = TOLERANCE if c.tolerance is None else c.tolerance
        # As plugin test will read them: an object it names may hold more.
        for key, value in reply.items():
            if not contains(measured["reply"].get(key), value, tolerance):
                raise Failed(f"the reply's {key} is {measured['reply'].get(key)!r}, which does not hold {value!r}")
        if reply:
            expect["reply"] = {"result": reply}
        expect["model"] = model(measured, c.boxes)
        expect["tolerance"] = tolerance
        case["expect"] = expect
        count = measured["body_count"]
        print(c.name, f"{count} bod{'y' if count == 1 else 'ies'}, {measured['volume_mm3']} mm3{', each body' if c.boxes else ''},"
              f" to {expect['tolerance']:g}")
        return case, measured

    def write(self, designs, cases, only=(), faces=None):
        """Writes the designs ({file: steps}) and the cases (Case, or tuples in its order) into the
        tests folder, or only the cases named in `only` and the designs they start from that are
        not there yet. Every case runs first, against the designs made for this run, and nothing
        is written unless all of them can be: otherwise the cases that cannot are reported, the
        folder is left as it was, and the script exits non-zero, as it does at once for a name in
        `only` that no case has. Each design that changed and each case is then replaced in one
        step; writing them all, the case files no longer listed are removed last. With `faces` (a
        function from a reply to the bodies it should have laid on a print face), every case run
        expects its reply's `print_faces` as well, and one whose reply lays others is not written.
        `only` may give `--into <folder>`: the folder written instead of the tests folder. Closes
        when done."""
        try:
            only, into = options(only)
            if into:
                self.tests = into
            cases = [Case(*fields) for fields in cases]
            names = [c.name for c in cases]
            twice = sorted({n for n in names if names.count(n) > 1})
            if twice:
                sys.exit(f"plugin_tests.py: cases listed twice: {', '.join(twice)}")
            unknown = [n for n in only if n not in names]
            if unknown:
                sys.exit(f"plugin_tests.py: no case is named {', '.join(unknown)}; the cases are {', '.join(names)}")
            chosen = [c for c in cases if not only or c.name in only]
            # Every design, or those the chosen cases start from that the folder does not hold yet.
            needed = {c.design for c in chosen if c.design}
            made = {}
            for name, steps in designs.items():
                if only and (name not in needed or (self.tests / name).exists()):
                    continue
                try:
                    made[name] = self.make_design(name, steps)
                except Failed as e:
                    sys.exit(f"plugin_tests.py: design {name} could not be made, so nothing was written: {e}")
            written, failed = {}, []
            for c in chosen:
                try:
                    written[c.name] = self.case(c, made, faces)
                except Failed as e:
                    failed.append(c.name)
                    print(f"{c.name}: FAILED: {e}")
            if failed:
                sys.exit(f"plugin_tests.py: {len(failed)} of {len(chosen)} cases cannot be written, so {self.tests} is as it was: "
                         f"{', '.join(failed)}")
            for a, b, apart in alike(written):
                print(f"note: what {b} makes passes {a} too ({apart:.4%} apart in volume): give {a} a value of the reply, "
                      f"or a tolerance under that, unless they are meant to make the same")
            self.tests.mkdir(parents=True, exist_ok=True)
            for name, (saved, changed) in made.items():
                if changed:
                    replace(self.tests / name, source=saved)
                print("design", name, *([] if changed else ["(unchanged)"]))
            for name, (case, _) in written.items():
                self.write_case(name, case)
            if not only:
                listed = {f"{n}.json" for n in names} | set(designs)
                for stale in sorted(self.tests.glob("*.json")):
                    if stale.name not in listed:
                        stale.unlink()
                        print("removed", stale.name)
            print(f"wrote {len(written)} cases into {self.tests}")
        finally:
            self.close()
