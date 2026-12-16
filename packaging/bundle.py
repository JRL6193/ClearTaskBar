"""Package the x64 controller alongside an unmodified upstream portable release."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
TAG = "2026.4"
COMMIT = "05bbdf57c8a185bfbb44e5f11457e45365994e82"
DIGEST = "7c0007cc1a1a1f6a3124fee3551fc3653a301d3162aeba78ed9ecf4cdd16aea3"


def bundle(exe, portable, source, output):
    if hashlib.sha256(portable.read_bytes()).hexdigest() != DIGEST:
        raise ValueError("Expected the official portable x64 release 2026.4")

    def git(*args):
        return subprocess.check_output(["git", "-C", source, *args])

    if git("rev-parse", TAG + "^{commit}").decode().strip() != COMMIT:
        raise ValueError("Unexpected source revision")
    settings = ROOT / "packaging/settings.json"
    config = json.loads(settings.read_bytes())
    desktop = config["desktop_appearance"]
    if (desktop["accent"], desktop["color"], desktop["show_line"]) != ("clear", "#00000000", False):
        raise ValueError("Clear needs an invisible fill and border")
    schema = json.loads(git("show", COMMIT + ":settings.schema.json"))
    for key in schema["properties"]:
        if key.endswith("_appearance") and key != "desktop_appearance":
            if config[key]["enabled"] is not False:
                raise ValueError(f"Unexpected override for {key}")

    folder = f"TranslucentTB-{TAG}/"
    with ZipFile(portable) as upstream, ZipFile(output, "w", ZIP_DEFLATED) as out:
        for item in upstream.namelist():
            out.writestr(folder + item.replace(chr(92), "/"), upstream.read(item))
        out.write(settings, folder + "settings.json")
        out.writestr(folder + "LICENSE.md", git("show", COMMIT + ":LICENSE.md"))
        out.writestr("TranslucentTB-source.zip", git("archive", "--format=zip", COMMIT))
        out.write(exe, "cleartaskbar.exe")
        for name in ("README.md", "LICENSE"):
            out.write(ROOT / name, name)


if __name__ == "__main__":
    bundle(*map(Path, sys.argv[1:]))
