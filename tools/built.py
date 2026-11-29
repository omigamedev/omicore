"""The package ./build.sh built for a plugin, as tools/plugin_tests.py and tools/shots.py install it:
target/omi/<id>/<id>-<version>.zip, the copy of the zip that build.sh keeps beside the package it
staged, wherever --out sent the zip itself. Its version must be the plugin crate's: a package that
an older build left behind is refused, never used."""
import json
import re
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # the workspace


class NotBuilt(Exception):
    """The plugin has no package of its crate's version: what to run says the message."""


def crate_version(plugin_id):
    """The version in plugins/<id>/Cargo.toml, the one build.sh writes into the manifest."""
    toml = ROOT / "plugins" / plugin_id / "Cargo.toml"
    if not toml.is_file():
        raise NotBuilt(f"{toml} does not exist: {plugin_id} is no plugin of this workspace")
    found = re.search(r'^version\s*=\s*"([^"]+)"', toml.read_text(encoding="utf-8"), re.M)
    if not found:
        raise NotBuilt(f"{toml} gives no version")
    return found.group(1)


def package(plugin_id):
    """The zip ./build.sh --plugin <plugin_id> made last. Raises NotBuilt unless it is there and
    the manifest it holds, and the package staged beside it, are the plugin's at its crate's
    version."""
    version = crate_version(plugin_id)
    folder = ROOT / "target" / "omi" / plugin_id
    rebuild = f"run ./build.sh --plugin {plugin_id}"

    def mismatch(where, manifest):
        return NotBuilt(f"{where} is {manifest.get('id')} {manifest.get('version')}, and plugins/{plugin_id}/Cargo.toml is "
                        f"{plugin_id} {version}: an older build's, not used; {rebuild}")

    staged = folder / "package" / "plugin.json"
    if staged.is_file():
        manifest = json.loads(staged.read_text(encoding="utf-8"))
        if (manifest.get("id"), manifest.get("version")) != (plugin_id, version):
            raise mismatch(staged.relative_to(ROOT).as_posix(), manifest)
    zip_path = folder / f"{plugin_id}-{version}.zip"
    if not zip_path.is_file():
        others = sorted(p.name for p in folder.glob("*.zip"))
        found = f" (it holds {', '.join(others)})" if others else ""
        raise NotBuilt(f"{plugin_id} {version} is not built: target/omi/{plugin_id}/ has no {zip_path.name}{found}; {rebuild}")
    inside = f"{plugin_id}-{version}/plugin.json"
    with zipfile.ZipFile(zip_path) as z:
        try:
            manifest = json.loads(z.read(inside).decode("utf-8"))
        except KeyError:
            raise NotBuilt(f"{zip_path.relative_to(ROOT).as_posix()} holds no {inside}; {rebuild}") from None
    if (manifest.get("id"), manifest.get("version")) != (plugin_id, version):
        raise mismatch(f"the manifest in {zip_path.relative_to(ROOT).as_posix()}", manifest)
    return zip_path
