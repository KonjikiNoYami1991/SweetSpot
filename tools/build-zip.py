#!/usr/bin/env python3
"""Rebuilds the locales and packs dist/sweet-spot-<version>-chrome.zip and -firefox.xpi.

manifest.json is the Chrome one, so the folder loads as is. The Firefox manifest is derived here.
"""
import json, pathlib, subprocess, sys, zipfile
root = pathlib.Path(__file__).resolve().parent.parent
subprocess.run([sys.executable, root / "tools" / "build-locales.py"], check=True)
chrome = json.loads((root / "manifest.json").read_text(encoding="utf-8"))
version = chrome["version"]

firefox = {k: v for k, v in chrome.items() if k != "minimum_chrome_version"}
firefox["permissions"] = [p for p in chrome["permissions"] if p not in ("tabCapture", "offscreen")] + ["sessions"]  # sessions: a lock that stays with its tab
firefox["background"] = {"scripts": ["lib/defaults.js", "lib/rules.js", "lib/sound.js", "background.js"]}
firefox["browser_specific_settings"] = {"gecko": {
    "id": "{6d1f4c0e-2b7a-4c55-9a3e-51f0c7a8e2d4}",  # keep: updates and saved settings depend on it
    "strict_min_version": "140.0",
    "data_collection_permissions": {"required": ["none"]},
}}

CODE = ["background.js", "auto.js", "content.js", "lib", "ui", "icons", "_locales", "LICENSE"]

def pack(name, manifest, items, prefix):
    out = root / "dist" / name
    out.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr(prefix + "manifest.json", json.dumps(manifest, indent=2) + "\n")
        for item in items:
            p = root / item
            for f in sorted(p.rglob("*")) if p.is_dir() else [p]:
                if f.is_file(): z.write(f, prefix + f.relative_to(root).as_posix())
    print(out.relative_to(root), len(zipfile.ZipFile(out).namelist()), "files")

pack(f"sweet-spot-{version}-chrome.zip", chrome, CODE + ["offscreen.html", "offscreen.js"], "sweet-spot/")
pack(f"sweet-spot-{version}-firefox.xpi", firefox, CODE, "")
