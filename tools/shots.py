#!/usr/bin/env python3
"""Makes a plugin's pictures with SolidCraft itself, from plugins/<id>/shots.json: the images of its
Workshop listing and the animations of its README. Every picture shows what the built plugin makes.

usage: python tools/shots.py <plugin id> [shot ...] [--kind snapshot|render] [--samples N]

It installs the package ./build.sh --plugin <id> made last (target/omi/<id>/<id>-<version>.zip, of
the version in plugins/<id>/Cargo.toml: an older build's is refused) into a scratch plugins folder,
never SolidCraft's own, and for each shot:
runs the plugin's entries in a headless design (`solidcraft-cli run --plugins-dir`), colours the
parts, frames them and saves the design; then pictures the saved design with `solidcraft-cli
snapshot` or `render`, or turns a joint with `motion.export_animation`. It writes
target/omi/<id>/images/<name>.png (.gif for an animation) and target/omi/<id>/contact-sheet.png
with every image at once. A run works in a scratch folder of its own (its plugins folder, its
scripts, designs and pictures), so two runs at once, of one plugin too, never meet: each shot's
picture is then put into images/ whole, and the designs and the scripts that made them are copied
into target/omi/<id>/shots/ (open a design in SolidCraft to look for a better camera). Name shots
to remake only those; the contact sheet still shows every shot's image there is. A shot's old
image is deleted before it is made, so one that fails leaves none, and a shot whose design has a
failing feature fails; an image in images/ that no shot names is reported. --kind snapshot draws
every shot quickly as a snapshot, for drafts; --samples sets the path tracer's samples per pixel
of every render.

shots.json:

  {"defaults": {...any shot field...},
   "shots": [{
     "name": "planetary",                  the file name
     "parts": [                            one or more of the plugin's entries, run in order
       {"entry": "planetary", "params": {"sun_teeth": 12},
        "move": {"translate": [120, 0, 0], "axis": [0, 0, 1], "angle": "30 deg"}},
       {"command": "solid.box", "params": {...}}],   a SolidCraft command, run as it is: the
                                           body an entry that works on picked faces cuts, or
                                           a solid.move that turns it over to show its far side
     "colours": {"Sun *": "orange"},       component name pattern (fnmatch) -> a PALETTE colour:
                                           blue, orange, silver, graphite, steel, teal, red, yellow
     "body_colours": {"Pin *": "steel"},   the same for bodies; later patterns win
     "camera": {"yaw": -30, "pitch": 35, "fov": 25, "fill": 0.9},
     "kind": "render",                     render (path traced), snapshot (edges) or animation
     "width": 1600, "height": 1200,
     "transparent": false,                 no background, and no ground for shadows
     "section": "y=0.01,flip",             snapshots only: cut open as `solidcraft-cli snapshot
                                           --section` cuts, so the inside shows
     "exposure": 0, "samples": 256,        EV and samples per pixel, renders only
     "drive": {"joint": "Spur gear z20*", "from": 0, "to": 360},   animations: a joint name pattern
     "drives": [{"joint": "Pinion*", "from": 0, "to": 720}, {...}], or several joints at once, each
                                           turned evenly over the frames (a motion study's keys)
     "frames": 72, "fps": 24}]}

camera, kind, width, height, transparent, exposure, samples, frames and fps show their defaults;
"defaults" changes them for the whole file, and a shot's camera changes only the fields it gives.

A part with "move", an entry or a command, is built inside a component of its own, which is then
moved as occurrence.move moves it (world axes; a list of moves applies in order): its parts don't
get the joints the plugin makes for parts placed in the design itself. An entry that builds its
parts in the design itself (omicore's Run::start_in_design, for parts that pick their own faces)
leaves that component empty: each component its reply names is then moved instead, every
placement of it the same way, which puts them where the component would have. Those parts keep
their joints, which would hold them where they were made: give such an entry "joints": false (a
move a joint undoes fails the shot). Leave the part that an animation turns unmoved.

The camera turns about the parts: yaw is the heading in degrees (0 looks from the front, -Y, along
+Y; -45 from front right), pitch the elevation and fov the vertical field of view (0:
orthographic). It is framed so that the parts' outline fills `fill` of the picture's height or
width, whichever is tighter, and centred: SolidCraft measures the outline (inspect.silhouette).
"target" ([x, y, z] mm) and "distance" (mm) given together skip the framing.

A render is path traced on the GPU (gpu_path, ACES tone map, denoised) in a studio that turns with
the camera: a soft key light above left of it, a fill from the right, a rim light from behind and a
pale ground below the parts. The ground ends ten times the parts' size away: from a low camera a
narrower fov keeps its edge out of the picture. An animation is drawn as snapshots are; it runs
`frames` frames from `from` up to, not including, `to` (degrees or mm), so a drive through a whole
period loops without a repeated frame.
"""
import argparse
import atexit
import fnmatch
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import built

ROOT = Path(__file__).resolve().parent.parent
CLI = os.environ.get("SOLIDCRAFT_CLI") or shutil.which("solidcraft-cli") or r"C:\Program Files\SolidCraft\solidcraft-cli.exe"

# The colours every plugin's pictures share: (sRGB, metallic, roughness). Printed plastic, but steel.
PALETTE = {
    "blue": ("#3b82d6", 0.0, 0.45),
    "orange": ("#f08a3c", 0.0, 0.45),
    "silver": ("#b6bec9", 0.0, 0.35),
    "graphite": ("#4a5059", 0.0, 0.5),
    "steel": ("#a3adb8", 0.8, 0.3),
    "teal": ("#2a9d8f", 0.0, 0.45),
    "red": ("#d1495b", 0.0, 0.45),
    "yellow": ("#f2c14e", 0.0, 0.45),
}
KINDS = ("render", "snapshot", "animation")
DEFAULTS = {"kind": "render", "width": 1600, "height": 1200, "transparent": False, "exposure": 0.0,
            "camera": {"yaw": -30, "pitch": 35, "fov": 25, "fill": 0.9}, "samples": 256, "frames": 72, "fps": 24}
# What the Workshop takes (PNG, JPEG or WebP: the first is the cover), and a README animation.
IMAGE_BYTES, LISTING_IMAGES, ANIMATION_BYTES = 10 * 2**20, 20, 5 * 2**20
SETUP = "Shot"  # the render setup each design saves
BACKGROUND = [236, 239, 243]  # sRGB, where the ground ends
GROUND = 0.72  # the ground's linear reflectance
# The studio, from the camera: (heading from the camera's, counterclockwise from above, so a
# negative one is on its left; elevation; distance, width and height × the parts' size; radiance).
LIGHTS = [(-50, 45, 2.2, 1.0, 0.8, 8.0), (65, 20, 2.2, 1.0, 0.6, 2.5), (-150, 35, 2.2, 0.6, 0.4, 5.0)]
AMBIENT = 0.3


class Failed(Exception):
    pass


class Session:
    """A run's scratch folder, `work`, made for it alone: a plugins folder with the plugin installed,
    and the scripts, designs and pictures the run makes there. `written` lists the scripts, their
    results and the designs saved since keep() last copied them out."""

    def __init__(self, plugin: str, work: Path):
        try:
            package = built.package(plugin)
        except built.NotBuilt as e:
            raise Failed(str(e)) from None
        self.work, self.written = work, []
        self.plugins = work / "plugins"
        self.plugins.mkdir(parents=True)
        reply = self.run("install", [{"command": "plugin.install", "params": {"path": str(package)}}])[0]
        self.approval = reply["approval"]
        self.path = str(self.plugins / plugin)
        print(f"installed {package.name} in {self.plugins}")

    def run(self, name: str, steps: list, design: Path = None, save: Path = None) -> list:
        """Runs `steps` in a new headless design (or `design`) and returns their results."""
        script, results = self.work / f"{name}.json", self.work / f"{name}.results.json"
        self.written += [script, results, *([save] if save else [])]
        script.write_text(json.dumps(steps, indent=1), encoding="utf-8")
        results.unlink(missing_ok=True)
        args = [CLI, "run", str(script), "--results", "--json-out", str(results), "--quiet", "--plugins-dir", str(self.plugins)]
        if design:
            args += ["--in", str(design)]
        if save:
            args += ["--save", str(save)]
        done = subprocess.run(args, capture_output=True, text=True, encoding="utf-8", errors="replace")
        data = json.loads(results.read_text(encoding="utf-8")) if results.exists() else None
        if done.returncode:
            error = data.get("error") if isinstance(data, dict) else None
            if error:
                raise Failed(f"step {error['step']} ({error['command']}): {error['error']}")
            raise Failed((done.stderr or done.stdout).strip()[-1500:])
        return data["results"] if isinstance(data, dict) else data

    def picture(self, *args) -> None:
        done = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, encoding="utf-8", errors="replace")
        if done.returncode:
            raise Failed((done.stderr or done.stdout).strip()[-1500:])

    def keep(self, folder: Path) -> None:
        """Copies the scripts, results and designs written since it last did into `folder`
        (target/omi/<id>/shots/), for a look in SolidCraft."""
        for path in dict.fromkeys(self.written):
            if path.is_file():
                put(path, folder / path.name)
        self.written = []


def put(source: Path, target: Path) -> Path:
    """Copies `source` to `target` in one step, so that nothing reads half of it: another run, or
    the contact sheet. Across drives too: the scratch folder is the system's."""
    part = target.with_name(f".{target.name}.part")
    shutil.copyfile(source, part)
    os.replace(part, target)
    return target


def moved_occurrences(holder: str, reply, listing: dict) -> list:
    """What a part's move moves: its holder, which the entry built its parts in; or, when the entry
    built them in the design itself (omicore's Run::start_in_design does, for parts that pick their
    own faces), every placement of each component its reply names, which the same move in world
    axes takes where the holder would have."""
    components = {c["name"]: c for c in listing["components"]}
    made = (reply.get("result", reply) if isinstance(reply, dict) else {}).get("components") or []
    held = components.get(holder, {}).get("id")
    if not made or any(components.get(name, {}).get("parent") == held for name in made):
        return [f"{holder}:1"]
    return [o["name"] for name in made for o in components.get(name, {}).get("occurrences", [])]


def run_moves(session: Session, name: str, steps: list, design: Path, save: Path) -> list:
    """Runs `steps` on `design` (None: a new one) and saves the result; fails when a move did nothing
    because a joint held the part to the design and put it back."""
    results = session.run(name, steps, design=design, save=save)
    stuck = [r.get("occurrence") for s, r in zip(steps, results) if s["command"] == "occurrence.move" and isinstance(r, dict) and r.get("reverted")]
    if stuck:
        raise Failed(f"joints held {len(stuck)} placement(s) where they were made: give the moved entries joints: false")
    return results


def warn(shot: dict, steps: list, results: list) -> None:
    """Prints the warnings the replies of the entries among `steps` give (a print face refused)."""
    for step, result in zip(steps, results):
        reply = result.get("result") if step["command"] == "plugin.run" and isinstance(result, dict) else None
        for warning in reply.get("warnings", []) if isinstance(reply, dict) else []:
            print(f"{shot['name']}: {step['params']['entry']} warns: {warning}")


def build(session: Session, shot: dict, design: Path) -> dict:
    """Runs the shot's parts and saves the design. Returns its components, bodies, bounds and joints.
    A part that moves is run on its own, so that its reply says which components it made. Raises
    Failed when a feature of the design fails, so a broken scene is never pictured; prints the
    warnings the entries' replies give."""
    steps, current = [], None
    for i, part in enumerate(shot["parts"], 1):
        if "command" in part:
            step = {"command": part["command"], "params": part.get("params", {})}
        else:
            step = {"command": "plugin.run", "params": {"path": session.path, "approval": session.approval,
                                                        "entry": part["entry"], "params": part.get("params", {})}}
        moves = part.get("move")
        if not moves:
            steps.append(step)
            continue
        holder = f"Shot part {i}"
        steps += [{"command": "component.create", "params": {"name": holder, "activate": True, "grounded": False}}, step,
                  {"command": "component.activate", "params": {"component": "root"}},
                  {"command": "component.list", "params": {"compact": True}}]
        # Each part's design is a file of its own: a run never saves over the design it opened.
        saved = design.with_name(f"{design.stem}-part{i}.sc")
        results = run_moves(session, f"{shot['name']}-build-part{i}", steps, current, saved)
        warn(shot, steps, results)
        *_, reply, _, listing = results
        current, steps = saved, []
        # A command builds in its holder; an entry may have built in the design itself.
        for occurrence in moved_occurrences(holder, reply if "entry" in part else None, listing):
            for move in moves if isinstance(moves, list) else [moves]:
                steps.append({"command": "occurrence.move", "params": {"occurrence": occurrence, "space": "world", **move}})
    steps += [{"command": "document.inspect", "params": {"measure": False, "timeline": "summary", "bodies": False}},
              {"command": "component.list", "params": {"compact": True, "bodies": True}},
              {"command": "render.scene", "params": {}},
              {"command": "joint.list", "params": {}}]
    results = run_moves(session, f"{shot['name']}-build", steps, current, design)
    warn(shot, steps, results)
    *_, inspected, listing, scene, joints = results
    failing = [f["name"] for f in inspected["timeline"] if f.get("error")]
    if failing:
        raise Failed(f"features fail, so it is not pictured: {', '.join(failing)}")
    made = [c for c in listing["components"] if c["bodies"]]
    return {"components": [c["name"] for c in made],
            "bodies": [b for c in made for b in c["bodies"]],
            "bounds": (scene["bounds"]["min"], scene["bounds"]["max"]),
            "joints": [j["name"] for j in joints["joints"]]}


def colours(shot: dict, built: dict) -> list:
    """appearance.assign steps for the shot's colours."""
    steps = []
    for key, kind in (("colours", "components"), ("body_colours", "bodies")):
        for pattern, colour in shot.get(key, {}).items():
            if colour not in PALETTE:
                raise Failed(f"{colour!r} is not in the palette: {', '.join(PALETTE)}")
            names = [n for n in built[kind] if fnmatch.fnmatchcase(n, pattern)]
            if not names:
                raise Failed(f"{pattern!r} matches none of the {kind}: {', '.join(built[kind])}")
            rgb, metallic, roughness = PALETTE[colour]
            steps.append({"command": "appearance.assign", "params": {
                kind: names, "color": rgb, "pbr": {"metallic": metallic, "roughness": roughness, "dielectric_ior": 1.5}}})
    return steps


def axes(yaw: float, pitch: float):
    """The camera's right, up and forward vectors, as SolidCraft's orbit camera has them."""
    forward = (math.sin(yaw) * math.cos(pitch), math.cos(yaw) * math.cos(pitch), -math.sin(pitch))
    right = (math.cos(yaw), -math.sin(yaw), 0.0)
    up = cross(right, forward)
    return right, up, forward


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def frame(session: Session, shot: dict, design: Path, bounds, aspect: float) -> dict:
    """The shot's camera, framed on the outline SolidCraft measures from it."""
    spec = shot["camera"]
    yaw, pitch, fov = (math.radians(spec.get(k, 0.0)) for k in ("yaw", "pitch", "fov"))
    if "target" in spec and "distance" in spec:
        return {"target": spec["target"], "yaw": yaw, "pitch": pitch, "distance": spec["distance"], "fov": fov}
    fill = spec.get("fill", 0.9)
    right, up, _ = axes(yaw, pitch)
    low, high = bounds
    target = [(a + b) / 2 for a, b in zip(low, high)]
    size = math.dist(low, high)
    distance = 2 * size
    for i in range(1 if fov == 0 else 5):
        camera = {"target": target, "yaw": yaw, "pitch": pitch, "distance": distance, "fov": fov}
        reply = session.run(f"{shot['name']}-frame", [{"command": "inspect.silhouette", "params": {"camera": camera, "rows": 512}}], design=design)[0]
        # The outline's box, in the camera's right and up from the world's origin; with
        # perspective, as it lies in the plane through the target.
        (x0, y0), (x1, y1) = reply["box_mm"]
        dx, dy = (x0 + x1) / 2 - dot(target, right), (y0 + y1) / 2 - dot(target, up)
        target = [t + dx * r + dy * u for t, r, u in zip(target, right, up)]
        half = max((y1 - y0) / 2, (x1 - x0) / 2 / aspect) / fill
        new = half / 0.4 if fov == 0 else half / math.tan(fov / 2)
        if i and abs(new - distance) < 0.002 * distance and math.hypot(dx, dy) < 0.002 * half:
            break
        distance = new
    return {"target": [round(t, 3) for t in target], "yaw": yaw, "pitch": pitch, "distance": round(distance, 3), "fov": fov}


def studio(camera: dict, bounds) -> dict:
    """gpu_path lighting: the studio, turned to face the camera and sized to the parts."""
    low, high = bounds
    centre = [(a + b) / 2 for a, b in zip(low, high)]
    size = math.dist(low, high)
    heading = math.atan2(-math.cos(camera["yaw"]), -math.sin(camera["yaw"]))  # of the eye, from the target
    lights = []
    for turn, elevation, distance, width, height, radiance in LIGHTS:
        a, e = heading + math.radians(turn), math.radians(elevation)
        toward = (math.cos(e) * math.cos(a), math.cos(e) * math.sin(a), math.sin(e))
        u = (-math.sin(a), math.cos(a), 0.0)
        v = cross(u, toward)  # so that u × v, the side that shines, faces the parts
        lights.append({"center": [c + distance * size * t for c, t in zip(centre, toward)],
                       "u": [x * width * size / 2 for x in u], "v": [x * height * size / 2 for x in v],
                       "radiance": [radiance] * 3})
    return {"environment": [AMBIENT] * 3, "area_lights": lights}


def make(session: Session, shot: dict, images: Path) -> Path:
    name, kind = shot["name"], shot["kind"]
    # The shot's old image goes first: one that fails leaves none, not the last run's in its place.
    for old in (images / f"{name}.png", images / f"{name}.gif"):
        old.unlink(missing_ok=True)
    built_design, design = session.work / f"{name}-build.sc", session.work / f"{name}.sc"
    built = build(session, shot, built_design)
    width, height = shot["width"], shot["height"]
    camera = frame(session, shot, built_design, built["bounds"], width / height)
    # Only the parts: sketches (some entries leave theirs on show) and joint glyphs are hidden.
    steps = [{"command": "browser.visibility", "params": {"visible": False, "folder": folder}} for folder in ("sketches", "joints")]
    steps += colours(shot, built)
    if kind == "render":
        job = {"method": "gpu_path", "transparent_background": shot["transparent"],
               "options": {"samples": shot["samples"], "max_depth": 8, "tone_map": "aces_fitted", "denoise": True,
                           "lighting": studio(camera, built["bounds"])}}
        steps.append({"command": "render.settings.set", "params": {"name": SETUP, "set": {
            "width": width, "height": height, "camera": camera, "background": BACKGROUND,
            "exposure_ev": shot["exposure"], "job": job}}})
        if not shot["transparent"]:
            # As far as it goes: from a pitch of 20° or more its far edge stays out of the picture.
            steps.append({"command": "render.stage.ground", "params": {"name": SETUP, "reflectance_linear": [GROUND] * 3, "margin_fraction": 10}})
    steps.append({"command": "view.save", "params": {"name": SETUP, "camera": camera}})
    session.run(f"{name}-dress", steps, design=built_design, save=design)

    # Drawn in the run's own folder, then put among the images whole.
    if kind == "animation":
        drawn = session.work / f"{name}.gif"
        frames = shot["frames"]
        drives = shot.get("drives") or [shot["drive"]]
        named = []
        for drive in drives:
            joints = [j for j in built["joints"] if fnmatch.fnmatchcase(j, drive["joint"])]
            if len(joints) != 1:
                raise Failed(f"drive {drive['joint']!r} matches {len(joints)} of the joints: {', '.join(built['joints'])}")
            # From `from` up to, not including, `to`: a whole period loops without a repeated frame.
            named.append((joints[0], drive["from"], drive["from"] + (drive["to"] - drive["from"]) * (frames - 1) / frames))
        view = {"width": width, "height": height, "camera": camera, "fps": shot["fps"], "grid": False, "axes": False}
        if len(named) == 1:
            joint, start, end = named[0]
            steps = [{"command": "motion.export_animation", "params": {"joint": joint, "from": start, "to": end, "samples": frames, "path": str(drawn), **view}}]
        else:
            # Several joints at once: a motion study keyed at its first and last frames.
            keys = [{"joint": joint, "points": [[0, start], [frames - 1, end]]} for joint, start, end in named]
            steps = [{"command": "motion.study", "params": {"name": name, "steps": frames - 1, "keys": keys}},
                     {"command": "motion.export_animation", "params": {"study": name, "samples": frames, "path": str(drawn), **view}}]
        session.run(f"{name}-animate", steps, design=design)
        return put(drawn, images / drawn.name)
    drawn = session.work / f"{name}.png"
    if kind == "render":
        session.picture("render", design, "--setup", SETUP, "--out", drawn, "--overwrite", "--timeout", 3600)
    else:
        session.picture("snapshot", design, "--view", SETUP, "--out", drawn, "--width", width, "--height", height,
                        "--no-grid", "--no-axes", "--quality", "fine", *(["--transparent"] if shot["transparent"] else []),
                        *(["--section", shot["section"]] if shot.get("section") else []))
    return put(drawn, images / drawn.name)


def contact_sheet(shots: list, images: Path, out: Path) -> None:
    """Every image of the shots, in shots.json's order, at a glance."""
    try:
        from PIL import Image, ImageDraw, ImageFont
    except ImportError:
        print("no contact sheet: it needs Pillow (pip install pillow)")
        return
    files = [p for s in shots for p in (images / f"{s['name']}.png", images / f"{s['name']}.gif") if p.exists()]
    if not files:
        return
    cell_w, cell_h, label, pad, columns = 480, 360, 28, 12, 4
    rows = math.ceil(len(files) / columns)
    sheet = Image.new("RGB", (columns * (cell_w + pad) + pad, rows * (cell_h + label + pad) + pad), (250, 251, 252))
    draw = ImageDraw.Draw(sheet)
    try:
        font = ImageFont.load_default(size=16)
    except TypeError:  # Pillow before 10.1
        font = ImageFont.load_default()
    for i, path in enumerate(files):
        with Image.open(path) as image:
            image.seek(0)
            picture = image.convert("RGBA")
        backed = Image.new("RGBA", picture.size, (255, 255, 255, 255))
        backed.alpha_composite(picture)
        backed.thumbnail((cell_w, cell_h))
        x, y = pad + (i % columns) * (cell_w + pad), pad + (i // columns) * (cell_h + label + pad)
        sheet.paste(backed.convert("RGB"), (x + (cell_w - backed.width) // 2, y + (cell_h - backed.height) // 2))
        size = f"{picture.width} x {picture.height}, {path.stat().st_size / 2**20:.1f} MiB"
        draw.text((x, y + cell_h + 6), f"{path.name}  ({size})", fill=(40, 48, 60), font=font)
    part = out.with_name(f".{out.name}.part")
    sheet.save(part, format="PNG")
    os.replace(part, out)
    print(f"contact sheet: {out}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("plugin")
    parser.add_argument("shots", nargs="*", help="the shots to make (default: all)")
    parser.add_argument("--kind", choices=["snapshot", "render"], help="every still shot of this kind, for drafts")
    parser.add_argument("--samples", type=int, help="samples per pixel of every render")
    args = parser.parse_args()
    sys.stdout.reconfigure(line_buffering=True)  # progress shows as it goes, piped too
    spec_path = ROOT / "plugins" / args.plugin / "shots.json"
    if not spec_path.exists():
        sys.exit(f"{spec_path} does not exist")
    spec = json.loads(spec_path.read_text(encoding="utf-8"))
    given = spec.get("defaults", {})
    defaults = {**DEFAULTS, **given, "camera": {**DEFAULTS["camera"], **given.get("camera", {})}}
    shots = [{**defaults, **shot, "camera": {**defaults["camera"], **shot.get("camera", {})}} for shot in spec["shots"]]
    for shot in shots:
        if not shot.get("name") or not shot.get("parts"):
            sys.exit(f"a shot needs a name and parts: {json.dumps(shot)[:200]}")
        if shot["kind"] not in KINDS:
            sys.exit(f"{shot['name']}: kind {shot['kind']!r} is none of {', '.join(KINDS)}")
        if shot["kind"] == "animation" and "drive" not in shot and not shot.get("drives"):
            sys.exit(f"{shot['name']}: an animation needs a drive or drives")
    unknown = set(args.shots) - {s["name"] for s in shots}
    if unknown:
        sys.exit(f"no such shot: {', '.join(sorted(unknown))}")
    stills = [s for s in shots if s["kind"] != "animation"]
    if len(stills) > LISTING_IMAGES:
        sys.exit(f"{len(stills)} images: the Workshop takes {LISTING_IMAGES} at most")
    if stills and stills[0]["width"] * 3 != stills[0]["height"] * 4:
        print(f"note: {stills[0]['name']}, the cover, is not 4:3; the Workshop shows it cropped to 4:3")

    out = ROOT / "target" / "omi" / args.plugin
    images, kept = out / "images", out / "shots"
    images.mkdir(parents=True, exist_ok=True)
    kept.mkdir(parents=True, exist_ok=True)
    # This run's own scratch folder: another run of the same plugin at the same time has its own,
    # and neither empties the other's plugins folder or writes over its scripts and designs.
    work = Path(tempfile.mkdtemp(prefix=f"{args.plugin}-shots-"))
    atexit.register(shutil.rmtree, work, ignore_errors=True)
    try:
        session = Session(args.plugin, work)
    except Failed as e:
        sys.exit(str(e))
    failed = []
    for shot in shots:
        if args.shots and shot["name"] not in args.shots:
            continue
        if args.kind and shot["kind"] != "animation":
            shot["kind"] = args.kind
        if args.samples:
            shot["samples"] = args.samples
        started = time.time()
        try:
            path = make(session, shot, images)
            size = path.stat().st_size
            print(f"{path.relative_to(ROOT)}  ({shot['kind']}, {time.time() - started:.0f} s, {size / 2**20:.1f} MiB)")
            limit = ANIMATION_BYTES if path.suffix == ".gif" else IMAGE_BYTES
            if size > limit:
                raise Failed(f"{path.name} is {size / 2**20:.1f} MiB, over the {limit / 2**20:.0f} MiB it may be")
        except Failed as e:
            failed.append(shot["name"])
            print(f"{shot['name']}: {e}", file=sys.stderr)
        finally:
            session.keep(kept)
    contact_sheet(shots, images, out / "contact-sheet.png")
    named = {s["name"] for s in shots}
    # Not the part of an image another run is still putting there.
    for stray in sorted(p for p in images.iterdir() if p.is_file() and p.stem not in named and not p.name.startswith(".")):
        print(f"note: {stray.relative_to(ROOT).as_posix()} is no shot's (one renamed or removed?): delete it before it is published",
              file=sys.stderr)
    if failed:
        sys.exit(f"failed: {', '.join(failed)}")


if __name__ == "__main__":
    main()
