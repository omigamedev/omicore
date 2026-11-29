"""Host tests for any Omi plugin: the cases `solidcraft-cli plugin test` runs (a plugin's
plugin-tests/*.json), written from what the built plugin makes in a headless SolidCraft.

A plugin's tools/make_plugin_tests.py lists its cases, and the designs some of them start from, and
hands them to PluginTests.write:

    sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools"))
    from plugin_tests import PluginTests, cmd

    tests = PluginTests("omiprint")  # the zip ./build.sh --plugin omiprint made, installed
    designs = {"two-parts.sc": [tests.entry("split", {}), cmd("occurrence.move", ...)]}
    cases = [
        ("printer", "printer", "Defaults: a P2S with a 0.4 mm nozzle", {}),
        ("split-twice", "split", "A split part split again", {"parts": 2}, "two-parts.sc", None, None, True),
    ]
    tests.write(designs, cases, only=sys.argv[1:])

A case (see Case) runs its entry once, in a new design or the one it names, and what the entry made
is measured as plugin test measures it: the number of bodies and their total volume, and for a case
that asks, each body's name, volume and bounding box. That becomes what plugin test expects, to
0.1 %. A case that expects an error is written as it is, without running.

write's `faces`, a function from a case's reply to the bodies it should have laid on a print face
(OmiWheels: its `bodies`), makes every case expect its reply's `print_faces` too: the run stops
when SolidCraft laid any other, and from then on a face SolidCraft refuses (the part keeps none and
the reply warns) fails the case.

Every run is a headless `solidcraft-cli run` with a scratch plugins folder (--plugins-dir) made for
these tests and removed after them: the plugins the user installed are never used or changed.

Needs Python 3.8, and solidcraft-cli on the PATH or named by SOLIDCRAFT_CLI."""
import atexit
import collections
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # the workspace, where ./build.sh writes the zips
CLI = os.environ.get("SOLIDCRAFT_CLI") or shutil.which("solidcraft-cli") or r"C:\Program Files\SolidCraft\solidcraft-cli.exe"

# A case: its file name (without .json), the entry, what it shows, the entry's inputs, the design it
# starts from (a file in the tests folder; none: a new design), values the reply holds (checked
# here, and expected by plugin test), the kind of error it expects instead (it is then not run
# here), and whether each body's name, volume and bounding box are expected, not only how many
# bodies there are and their total volume.
Case = collections.namedtuple("Case", "name entry description params design reply error boxes", defaults=(None, None, None, False))


class Failed(Exception):
    """SolidCraft stopped a script: one of its steps failed."""


def cmd(command_id, params_=None, /, **params):
    """A step of a script: the command and its parameters, given as a dict or as keywords."""
    return {"command": command_id, "params": params_ if params_ is not None else params}


def built_zip(plugin_id):
    """The zip `./build.sh --plugin <plugin_id>` made: <id>-<version>.zip in the workspace, its
    version read from the package the build staged."""
    staged = ROOT / "target" / "omi" / plugin_id / "package" / "plugin.json"
    version = json.loads(staged.read_text(encoding="utf-8"))["version"]
    return ROOT / f"{plugin_id}-{version}.zip"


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


def contains(actual, expected, tolerance=0.001):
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


def model(measured, boxes=False):
    """What a case expects of the design its entry made, in the shape inspect.measure gives it: the
    number of bodies and their total volume, and with `boxes` each body's name, volume and box."""
    expect = {"body_count": measured["body_count"], "total": {"volume_mm3": measured["volume_mm3"]}}
    if boxes:
        expect["bodies"] = measured["bodies"]
    return expect


class PluginTests:
    """A built plugin, installed in a scratch plugins folder of its own (the zip ./build.sh made,
    unless `zip_path` names another), and the folder its cases are written to (default:
    plugins/<id>/plugin-tests). close() removes the scratch folder; write() closes when it is done,
    and so does the end of the script."""

    def __init__(self, plugin_id, zip_path=None, tests=None):
        self.id = plugin_id
        self.tests = Path(tests) if tests else ROOT / "plugins" / plugin_id / "plugin-tests"
        self.work = Path(tempfile.mkdtemp(prefix=f"{plugin_id}-tests-"))
        self.plugins = self.work / "plugins"
        self.plugins.mkdir()
        atexit.register(self.close)
        self.approval = self.install(zip_path or built_zip(plugin_id))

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
        done = subprocess.run(args, capture_output=True, text=True)
        if done.returncode:
            raise Failed((done.stderr or "").strip()[:800])
        data = json.loads(results.read_text(encoding="utf-8"))
        return data["results"] if isinstance(data, dict) else data

    def install(self, zip_path):
        """Installs a plugin's zip into the scratch plugins folder, as Install does: the approval
        plugin.run asks for."""
        return self.run([cmd("plugin.install", path=str(zip_path))])[0]["approval"]

    def entry(self, name, params):
        """The step that runs the plugin's entry `name` with `params`."""
        return cmd("plugin.run", path=str(self.plugins / self.id), approval=self.approval, entry=name, params=params)

    def measure(self, entry, params, design=None):
        """Runs `entry` with `params` in a new design (or the tests folder's `design`) and measures
        what it made as plugin test does (inspect.measure): {reply, body_count, volume_mm3, bodies,
        bbox, failing}. The total volume is to 7 significant digits, each body is as body() gives
        it, and `bbox` holds all of them (none: there is no body); `failing` names the features of
        the design that fail. Raises Failed when SolidCraft stops."""
        steps = [self.entry(entry, params), cmd("inspect.measure"), cmd("document.inspect", measure=False, timeline="summary", bodies=False)]
        ran, measured, inspected = self.run(steps, design_in=(self.tests / design) if design else None)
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
        """Writes a case into the tests folder as <name>.json."""
        (self.tests / f"{name}.json").write_text(json.dumps(case, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    def save_design(self, name, steps):
        """Runs `steps` in a new design and keeps it in the tests folder as `name`, for cases to
        start from: whether it changed. It is saved in the scratch folder first, so SolidCraft
        leaves no <name>.bak beside it, and copied over only when it differs from the design there
        (design_text): each save writes new bytes, even of the same design."""
        saved, kept = self.work / name, self.tests / name
        self.run(steps, save=saved)
        now = design_text(saved)
        if now is not None and kept.exists() and design_text(kept) == now:
            return False
        shutil.copyfile(saved, kept)
        return True

    def write(self, designs, cases, only=(), faces=None):
        """Writes the designs ({file: steps}) and the cases (Case, or tuples in its order) into the
        tests folder, or only the cases named in `only`, and the designs they start from that are
        not there yet. Writing them all first removes every case file, so a case left out of the
        list goes too. A case whose entry fails is reported and not written; one that leaves a
        feature failing, or a reply without the values it expects, stops the run. With `faces` (a
        function from a reply to the bodies it should have laid on a print face), every case run
        expects its reply's `print_faces` as well, and one whose reply lays others stops the run.
        Closes when done."""
        try:
            self.tests.mkdir(parents=True, exist_ok=True)
            if not only:
                for stale in self.tests.glob("*.json"):
                    stale.unlink()
                for name, steps in designs.items():
                    changed = self.save_design(name, steps)
                    print("design", name, *([] if changed else ["(unchanged)"]))
            else:
                wanted = {Case(*fields).design for fields in cases if Case(*fields).name in only}
                for name, steps in designs.items():
                    if name in wanted and not (self.tests / name).exists():
                        self.save_design(name, steps)
                        print("design", name)
            for c in (Case(*fields) for fields in cases):
                if only and c.name not in only:
                    continue
                case = {"entry": c.entry, "description": c.description, "params": c.params}
                if c.design:
                    case["design"] = c.design
                if c.error:
                    case["expect"] = {"error": c.error}
                else:
                    try:
                        measured = self.measure(c.entry, c.params, c.design)
                    except Failed as e:
                        print(c.name, "FAILED", e)
                        continue
                    if measured["failing"]:
                        raise AssertionError(f"{c.name}: features fail: {measured['failing']}")
                    expect = {}
                    reply = dict(c.reply or {})
                    if faces:
                        wanted, laid = faces(measured["reply"]), measured["reply"].get("print_faces", [])
                        if sorted(laid) != sorted(wanted):
                            raise AssertionError(f"{c.name}: SolidCraft laid {laid} on print faces, not {wanted}; warnings: {measured['reply'].get('warnings')}")
                        # A run that prints nothing (only bought parts, shown) names no faces.
                        if "print_faces" in measured["reply"]:
                            reply.setdefault("print_faces", laid)
                    if reply:
                        # As plugin test will read them: an object it names may hold more.
                        for key, value in reply.items():
                            if not contains(measured["reply"].get(key), value):
                                raise AssertionError(f"{c.name}: the reply's {key} is {measured['reply'].get(key)!r}, which does not hold {value!r}")
                        expect["reply"] = {"result": reply}
                    expect["model"] = model(measured, c.boxes)
                    expect["tolerance"] = 0.001
                    case["expect"] = expect
                    print(c.name, expect["model"])
                self.write_case(c.name, case)
        finally:
            self.close()
