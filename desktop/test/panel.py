#!/usr/bin/env python3
"""Moves a control in the real window and checks that the engine is told. Linux, needs Xvfb, xdotool, dbus.
Usage: test/panel.py [path of the app]"""
import json, os, pathlib, subprocess, sys, tempfile, time

here = pathlib.Path(__file__).resolve().parent.parent
exe = sys.argv[1] if len(sys.argv) > 1 else str(here / "target/release/sweet-spot")
tmp = pathlib.Path(tempfile.mkdtemp(prefix="sweet-spot-panel-"))
env = {**os.environ, "DISPLAY": ":97", "HOME": str(tmp), "XDG_CONFIG_HOME": str(tmp / "config"), "XDG_DATA_HOME": str(tmp / "data"), "XDG_CACHE_HOME": str(tmp / "cache"), "XDG_RUNTIME_DIR": str(tmp), "LANG": "C.UTF-8", "WEBKIT_DISABLE_COMPOSITING_MODE": "1"}
file = tmp / "config/io.github.konjikinoyami1991.sweetspot/settings.json"
saved = lambda: json.loads(file.read_text()) if file.exists() else {}
x = lambda *a: subprocess.run(["xdotool", *a], env=env, capture_output=True, text=True).stdout.split()
screen = subprocess.Popen(["Xvfb", ":97", "-screen", "0", "1000x900x24"], stderr=subprocess.DEVNULL)
time.sleep(1)
app = subprocess.Popen(["dbus-run-session", "--", exe], env=env, stderr=subprocess.DEVNULL)
bad = 0
try:
    for _ in range(40):
        time.sleep(0.5)
        if saved().get("params"): break
    time.sleep(2)
    win = x("search", "--onlyvisible", "--name", "^Sweet Spot$")[-1]
    x("windowfocus", win)
    # The tab with the sound field: every control in it is a slider and a number. Tab goes from one to the next.
    x("mousemove", "--window", win, "155", "306", "click", "1"); time.sleep(0.5)
    seen = set()
    for i in range(24):
        x("key", "Tab"); time.sleep(0.1); before = saved(); before = {**before["params"], **before.get("settings", {})}
        x("key", "Down"); x("key", "Down"); time.sleep(0.5); now = saved()
        for k, v in now.get("settings", {}).items():
            if not k.startswith("fs") or before.get(k) == v: continue
            ok = now["params"].get(k) == v
            seen.add(k); bad += not ok
            print("ok  " if ok else "FAIL", k, "shown", v, "engine", now["params"].get(k))
    if len(seen) < 7: bad += 1; print("FAIL too few controls reached:", seen)
finally:
    app.terminate(); screen.terminate()
print(bad, "failed"); sys.exit(bool(bad))
