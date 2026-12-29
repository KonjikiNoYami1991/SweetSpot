#!/usr/bin/env python3
"""End-to-end check in Firefox: the packed extension on a real page, recorded from a private PipeWire.
Needs firefox, geckodriver, pipewire, wireplumber, pipewire-pulse, dbus."""
import functools, http.server, json, math, os, pathlib, struct, subprocess, sys, tempfile, threading, time, urllib.request, wave, zipfile

if "SWEET_SPOT_BUS" not in os.environ:
    os.environ["SWEET_SPOT_BUS"] = "1"
    os.execvp("dbus-run-session", ["dbus-run-session", "--", sys.executable, *sys.argv])
root = pathlib.Path(__file__).resolve().parent.parent
tmp = pathlib.Path(tempfile.mkdtemp(prefix="sweet-spot-firefox-"))
run = tmp / "run"; run.mkdir(mode=0o700)
env = {**os.environ, "XDG_RUNTIME_DIR": str(run), "XDG_STATE_HOME": str(tmp / "state"), "XDG_CONFIG_HOME": str(tmp / "config")}
quiet = tmp / "config/wireplumber/bluetooth.lua.d"; quiet.mkdir(parents=True); (quiet / "90-enable-all.lua").write_text("")
RATE, procs, failed = 48000, [], []

def spawn(*a, **k): p = subprocess.Popen(a, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **k); procs.append(p); return p
def check(name, ok, detail=""):
    print("ok  " if ok else "FAIL", name, detail, flush=True)
    if not ok: failed.append(name)
def driver(path, data=None, method=None):
    r = urllib.request.Request(f"http://127.0.0.1:4488{path}", json.dumps(data).encode() if data is not None else None, {"Content-Type": "application/json"}, method=method)
    try: return json.load(urllib.request.urlopen(r, timeout=60))["value"]
    except urllib.error.HTTPError as e: sys.exit(f"{path}: {e.read().decode()[:600]}")
def record(secs=1.5):
    path = tmp / "rec.wav"
    p = spawn("pw-record", "--target", "ears", "-P", "{ stream.capture.sink=true }", "--channels", "2", "--format", "f32", "--rate", str(RATE), str(path))
    time.sleep(secs + 0.6); p.terminate(); p.wait()
    data = path.read_bytes(); at = data.find(b"data") + 8; n = (len(data) - at) // 8 * 2
    x = struct.unpack(f"<{n}f", data[at:at + n * 4]); return x[0::2], x[1::2]
def level(x, f):
    x = x[-RATE // 2:]
    if len(x) < RATE // 2: return -999
    a = sum(v * math.sin(2 * math.pi * f * i / RATE) for i, v in enumerate(x)); b = sum(v * math.cos(2 * math.pi * f * i / RATE) for i, v in enumerate(x))
    return round(20 * math.log10(2 * math.hypot(a, b) / len(x) + 1e-9), 1)

# The real package, plus a starting state: allowed everywhere, on by itself, plain stereo into headphones.
subprocess.run([sys.executable, root / "tools/build-zip.py"], check=True, stdout=subprocess.DEVNULL)
def package(profile):
    src, out = max((root / "dist").glob("*-firefox.xpi"), key=lambda p: p.stat().st_mtime), tmp / f"{profile}.xpi"
    with zipfile.ZipFile(src) as a, zipfile.ZipFile(out, "w") as b:
        for n in a.namelist():
            d = a.read(n)
            if n == "manifest.json":
                m = json.loads(d); m["host_permissions"] = ["<all_urls>"]; m.pop("optional_host_permissions"); m["background"]["scripts"].append("start.js"); d = json.dumps(m)
            b.writestr(n, d)
        b.writestr("start.js", "chrome.storage.local.set({ rules: { sites: {}, other: 'on' }, settings: { ...globalThis.SweetSpot.defaults(), profile: '%s', upMode: 'off' } });" % profile)
    return str(out)
site = tmp / "site"; site.mkdir()
with wave.open(str(site / "a.wav"), "wb") as w:
    w.setnchannels(2); w.setsampwidth(2); w.setframerate(RATE)
    w.writeframes(b"".join(struct.pack("<2h", int(6000 * math.sin(2 * math.pi * 1000 * i / RATE)), 0) for i in range(RATE)) * 40)
(site / "index.html").write_text("<!doctype html><audio src=a.wav autoplay loop controls></audio>")
class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass
web = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(site)))
threading.Thread(target=web.serve_forever, daemon=True).start()

try:
    spawn("pipewire"); time.sleep(0.5); spawn("wireplumber"); spawn("pipewire-pulse"); time.sleep(1.5)
    subprocess.run(["pw-cli", "create-node", "adapter", "{ factory.name=support.null-audio-sink node.name=ears node.description=ears media.class=Audio/Sink object.linger=true audio.position=[FL FR] }"], env=env, stdout=subprocess.DEVNULL)
    spawn(os.path.join(os.environ.get("GECKOWEBDRIVER", ""), "geckodriver"), "--port", "4488"); time.sleep(1)
    for profile in ("stereo", "headphones"):
        s = driver("/session", {"capabilities": {"alwaysMatch": {"moz:firefoxOptions": {"args": ["-headless"], "prefs": {"media.autoplay.default": 0, "media.autoplay.blocking_policy": 0}}}}})
        if profile == "stereo": print("Firefox", s["capabilities"]["browserVersion"])
        at = f"/session/{s['sessionId']}"
        driver(f"{at}/moz/addon/install", {"path": package(profile), "temporary": True}); time.sleep(1.5)
        driver(f"{at}/url", {"url": f"http://127.0.0.1:{web.server_port}/"}); time.sleep(3)
        l, r = (level(c, 1000) for c in record())
        if profile == "stereo": check("left only stays left only", abs(l + 14.7) < 0.5 and r < -80, f"{l} {r}")
        else: check("both ears hear the left speaker, the left one more", l > -30 and r > -40 and l - r > 2, f"{l} {r}")
        driver(at, method="DELETE")
finally:
    for p in reversed(procs): p.terminate()
print(len(failed), "failed"); sys.exit(bool(failed))
