#!/usr/bin/env python3
"""End-to-end check on macOS, meant for a throw-away machine (GitHub's): lets itself record system audio,
installs BlackHole when there is no output, and measures the engine's own meters."""
import json, math, os, pathlib, shutil, struct, subprocess, sys, tempfile, time, wave

exe = str(pathlib.Path("target/release/examples/headless").resolve())
tmp = pathlib.Path(tempfile.mkdtemp())
failed = []
def sh(*a):
    r = subprocess.run(a, capture_output=True, text=True); return (r.stdout + r.stderr).strip()
def check(n, ok, d=""):
    print("ok  " if ok else "FAIL", n, d, flush=True)
    if not ok: failed.append(n)
print(sh("sw_vers"))
if os.environ.get("CI"):
    print(sh("brew", "install", "--cask", "blackhole-2ch", "blackhole-16ch")[-300:]); print(sh("sudo", "killall", "coreaudiod")); time.sleep(4)
    db = "/Library/Application Support/com.apple.TCC/TCC.db"; home = os.path.expanduser("~") + db
    for d in (db, home):
        cols = [l.split("|")[1] for l in sh("sudo", "sqlite3", d, "pragma table_info(access)").splitlines() if "|" in l]
        for client, kind in ((exe, 1), ("/bin/bash", 1), (sys.executable, 1), ("/usr/local/opt/runner/provisioner/provisioner", 1), ("/opt/off/opt/runner/provisioner/provisioner", 1)):
            for service in ("kTCCServiceAudioCapture", "kTCCServiceMicrophone", "kTCCServiceScreenCapture"):
                v = {"service": service, "client": client, "client_type": kind, "auth_value": 2, "auth_reason": 4, "auth_version": 1, "indirect_object_identifier": "UNUSED", "flags": 0}
                v = {k: x for k, x in v.items() if k in cols}
                r = sh("sudo", "sqlite3", d, f"insert or replace into access ({','.join(v)}) values ({','.join(repr(x) for x in v.values())})")
                if r: print(r)
    print(sh('sudo', 'sqlite3', db, 'select service,client,auth_value from access')[:3000]); sh('sudo', 'killall', 'tccd'); time.sleep(1)
def tone(name, fr, secs=60):
    rate = 48000; p = tmp / name
    per = b"".join(struct.pack("<%dh" % len(fr), *(int(6000 * math.sin(2 * math.pi * f * i / rate)) for f in fr)) for i in range(rate // 10))
    with wave.open(str(p), "wb") as w: w.setnchannels(len(fr)); w.setsampwidth(2); w.setframerate(rate); w.writeframes(per * (secs * 10))
    return str(p)
app = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
def say(**k): app.stdin.write(json.dumps(k) + "\n"); app.stdin.flush()
def show():
    say(show=1); s = json.loads(app.stdout.readline()); st = app.stdout.readline().strip(); return s, st
time.sleep(1); s, st = show(); print(json.dumps(s, indent=1))
check("sees outputs", len(s["devices"]) > 0)
play = subprocess.Popen(["afplay", tone("a.wav", [440, 550])]); time.sleep(1.5)
say(params={"profile": "stereo", "upMode": "off", "volume": -6}); say(setup={"on": True}); time.sleep(3)
if os.environ.get('CI'):
    print(sh('sudo', 'sample', str(app.pid), '1')[:6000])
    print(sh('log', 'show', '--last', '20s', '--style', 'compact', '--predicate', 'subsystem == "com.apple.TCC" AND eventMessage CONTAINS "AudioCapture"')[-5000:])

s, st = show(); print(st); check("runs", s["running"], json.dumps(s["problem"])); check("sees the program", any(a["id"] == "afplay" and a["playing"] for a in s["apps"]), str(s["apps"]))
def levels(st, which):
    import re
    m = re.search(which + r": \(\[([^\]]*)\]", st); return [20 * math.log10(float(x) + 1e-9) for x in m[1].split(",")] if m else []
i, o = levels(st, "input"), levels(st, "output")
check("hears the program", i and abs(i[0] + 14.7) < 1, str([round(x, 1) for x in i[:2]]))
check("plays it 6 dB down", o and abs(o[0] + 20.7) < 1, str([round(x, 1) for x in o[:2]]))
say(setup={"on": True, "rules": {"others": True, "apps": {"afplay": False}}}); time.sleep(3); s, st = show(); i = levels(st, "input"); check("left out: not heard any more", s["running"] and i and i[0] < -90, str(i[:2]))
say(setup={"on": True, "rules": {"others": False, "apps": {"afplay": True}}}); time.sleep(3); s, st = show(); i = levels(st, "input"); check("only this one: heard again", i and abs(i[0] + 14.7) < 1, str(i[:2]))
say(setup={"on": False}); time.sleep(1); s, st = show(); check("off", not s["running"])
say(quit=1); app.wait(10); play.kill(); shutil.rmtree(tmp, ignore_errors=True)
print(len(failed), "failed"); sys.exit(bool(failed))
