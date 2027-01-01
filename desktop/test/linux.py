#!/usr/bin/env python3
"""End-to-end check on Linux: a private PipeWire with fake devices, real players, the real app engine.
Needs pipewire, wireplumber, pipewire-pulse, dbus. Usage: test/linux.py [path of the headless example]"""
import json, math, os, pathlib, re, shutil, struct, subprocess, sys, tempfile, time, wave

here = pathlib.Path(__file__).resolve().parent.parent
if "SWEET_SPOT_BUS" not in os.environ:
    os.environ["SWEET_SPOT_BUS"] = "1"
    os.execvp("dbus-run-session", ["dbus-run-session", "--", sys.executable, *sys.argv])
exe = sys.argv[1] if len(sys.argv) > 1 else str(here / "target/release/examples/headless")
tmp = pathlib.Path(tempfile.mkdtemp(prefix="sweet-spot-test-"))
run = tmp / "run"; run.mkdir(mode=0o700)
env = {**os.environ, "XDG_RUNTIME_DIR": str(run), "XDG_STATE_HOME": str(tmp / "state"), "XDG_CONFIG_HOME": str(tmp / "config")}
env.pop("PULSE_SERVER", None); env.pop("DISPLAY", None)
procs, failed = [], []
# WirePlumber 0.4 quits without systemd-logind, which only its Bluetooth part wants.
quiet = tmp / "config/wireplumber/bluetooth.lua.d"; quiet.mkdir(parents=True); (quiet / "90-enable-all.lua").write_text("")
RATE = 48000

def spawn(*a, **k):
    p = subprocess.Popen(a, env=env, stdout=k.pop("stdout", subprocess.DEVNULL), stderr=k.pop("stderr", subprocess.DEVNULL), **k); procs.append(p); return p
def sh(*a): return subprocess.run(a, env=env, capture_output=True, text=True).stdout
def check(name, ok, detail=""):
    print("ok  " if ok else "FAIL", name, detail); 
    if not ok: failed.append(name)
def tone(name, freqs, secs=30):
    """One frequency per channel; 0 is silence."""
    path = tmp / name
    period = [[int(6000 * math.sin(2 * math.pi * f * i / RATE)) for i in range(RATE // 10)] for f in freqs]  # multiples of 10 Hz loop cleanly
    block = b"".join(struct.pack(f"<{len(freqs)}h", *(c[i] for c in period)) for i in range(RATE // 10))
    with wave.open(str(path), "wb") as w:
        w.setnchannels(len(freqs)); w.setsampwidth(2); w.setframerate(RATE); w.writeframes(block * (secs * 10))
    return str(path)
def sink(name, pos):
    sh("pw-cli", "create-node", "adapter", "{ factory.name=support.null-audio-sink node.name=%s node.description=%s media.class=Audio/Sink object.linger=true audio.position=[%s] monitor.channel-volumes=true }" % (name, name, " ".join(pos)))
def record(target, n, secs=1.0):
    """Level of each channel, plus the raw samples."""
    path = tmp / "rec.wav"; path.unlink(missing_ok=True)
    p = spawn("pw-record", "--target", target, "-P", "{ stream.capture.sink=true stream.dont-remix=true node.name=probe }", "--channels", str(n), "--channel-map", ",".join(POS[target]), "--format", "f32", "--rate", str(RATE), str(path))
    time.sleep(secs + 0.6); p.terminate(); p.wait()
    data = path.read_bytes(); at = data.find(b"data") + 8
    x = struct.unpack(f"<{(len(data) - at) // 4}f", data[at:at + (len(data) - at) // 4 * 4])
    ch = [x[c::n] for c in range(n)]
    return ch
def level(x, f):
    """Amplitude of frequency f in dBFS over the last half second."""
    x = x[-RATE // 2:]
    if len(x) < RATE // 2: return -999
    a = sum(v * math.sin(2 * math.pi * f * i / RATE) for i, v in enumerate(x)); b = sum(v * math.cos(2 * math.pi * f * i / RATE) for i, v in enumerate(x))
    return 20 * math.log10(2 * math.hypot(a, b) / len(x) + 1e-9)
def default(): 
    for l in sh("pw-metadata", "0", "default.configured.audio.sink").splitlines():
        if "value:'" in l: return json.loads(l.split("value:'")[1].split("'")[0])["name"]
POS = {"stereo": ["FL", "FR"], "five": ["FL", "FR", "FC", "LFE", "RL", "RR"], "height": ["FL", "FR", "FC", "LFE", "SL", "SR", "TFL", "TFR", "TRL", "TRR"]}
TEN = -14.7  # 6000/32768 in dB

try:
    spawn("pipewire"); time.sleep(0.5); spawn("wireplumber"); spawn("pipewire-pulse"); time.sleep(1.5)
    for n, p in POS.items(): sink(n, p)
    time.sleep(0.5)
    sh("wpctl", "set-default", next("".join(c for c in l.split(".")[0] if c.isdigit()) for l in sh("wpctl", "status").splitlines() if "stereo" in l)); time.sleep(0.3)
    check("test bench ready", default() == "stereo", str(default()))
    app = spawn(exe, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=None, text=True)
    def say(**k): app.stdin.write(json.dumps(k) + "\n"); app.stdin.flush()
    def show(): say(show=1); return json.loads(app.stdout.readline()), app.stdout.readline().strip()
    time.sleep(0.7)
    snap, _ = show()
    check("sees the devices", {(d["id"], d["channels"]) for d in snap["devices"]} == {("stereo", 2), ("five", 6), ("height", 10)}, str(snap["devices"]))
    for n in ("good", "bad"): shutil.copy(shutil.which("pw-play"), tmp / n)
    film = tone("film.wav", [400, 500, 600, 50, 800, 900]); song = tone("song.wav", [440, 550]); other = tone("other.wav", [1000, 1100])
    def play(who, f, *a): return spawn(str(tmp / who), "-p", *a, f)

    print("-- 5.1 film on stereo speakers")
    say(params={"profile": "stereo", "normalize": False}); say(setup={"on": True}); time.sleep(0.5)
    check("takes the default", default() == "sweet-spot")
    p = play("good", film); time.sleep(0.8)
    x = record("stereo", 2); snap, st = show()
    check("recognises 5.1", "src_n: 6" in st and "Downmix" in st, st[:60])
    check("front left stays left", abs(level(x[0], 400) - TEN) < 0.3 and level(x[1], 400) < -80, f"{level(x[0], 400):.1f} {level(x[1], 400):.1f}")
    check("centre goes to both at 0.71", all(abs(level(c, 600) - TEN + 3) < 0.3 for c in x), f"{level(x[0], 600):.1f}")
    check("surround goes to its side", abs(level(x[0], 800) - TEN + 3) < 0.3 and level(x[1], 800) < -80, f"{level(x[0], 800):.1f} {level(x[1], 800):.1f}")
    def late(f):
        r = subprocess.run(["timeout", "1.5", "pw-play", "-v", f], env=env, capture_output=True, text=True)
        return int((re.findall(r"delay:(-?\d+)", r.stdout + r.stderr) or ["0"])[-1]) / 48
    told = late(song); check("players are told how late the sound is", 5 <= told <= 60, f"{told:.0f} ms")
    say(setup={"on": True, "ahead": 40}); time.sleep(0.6); more = late(song)
    check("and of the correction made by ear", 33 <= more - told <= 47, f"{more - told:.0f} ms"); say(setup={"on": True})
    check("lists the program", any(a["id"] == "good" and a["playing"] for a in snap["apps"]), str(snap["apps"]))
    p.terminate()

    print("-- stereo song on 5.1")
    say(setup={"on": True, "output": "five"}, params={"profile": "s51", "upMode": "surround", "frontInRear": 0.5, "upRear": 1}); time.sleep(0.6)
    p = play("good", song); time.sleep(0.8)
    # the film may have left its layout behind: a second of stereo settles it
    for _ in range(4):
        time.sleep(0.5); st = show()[1]
        if "src_n: 2" in st: break
    x = record("five", 6)
    check("recognises stereo in a 7.1 stream", "src_n: 2" in st and "Upmix" in st, st[:60])
    check("fronts untouched", abs(level(x[0], 440) - TEN) < 0.3 and level(x[1], 440) < -80, f"{level(x[0], 440):.1f} {level(x[1], 440):.1f}")
    check("surrounds play", level(x[4], 440) > TEN - 3 and level(x[5], 550) > TEN - 3, f"{level(x[4], 440):.1f}")
    d2 = [abs(a - 2 * b + c) for a, b, c in zip(x[0][-40000:], x[0][-39999:], x[0][-39998:])]
    check("no gaps or clicks", max(d2, default=9) < 0.19 * (2 * math.pi * 440 / RATE) ** 2 * 1.2, f"{max(d2, default=9):.6f}")

    print("-- one program left out")
    say(setup={"on": True, "output": "five", "rules": {"others": True, "apps": {"bad": False}}})
    q = play("bad", other); time.sleep(1.2)
    x = record("five", 6)
    check("left-out program plays on the fronts only", abs(level(x[0], 1000) - TEN) < 1 and level(x[4], 1000) < -80, f"{level(x[0], 1000):.1f} {level(x[4], 1000):.1f}")
    check("the other one is still treated", level(x[4], 440) > TEN - 3, f"{level(x[4], 440):.1f}")
    say(setup={"on": True, "output": "five", "rules": {"others": True, "apps": {}}}); time.sleep(0.8)
    x = record("five", 6)
    check("let back in while playing", level(x[4], 1000) > TEN - 3, f"{level(x[4], 1000):.1f}")
    say(setup={"on": True, "output": "five", "rules": {"others": False, "apps": {"bad": True}}}); time.sleep(0.8)
    x = record("five", 6)
    check("only the chosen program", level(x[4], 1000) > TEN - 3 and level(x[4], 440) < -80, f"{level(x[4], 1000):.1f} {level(x[4], 440):.1f}")
    q.terminate()

    print("-- heights, tones, headphones")
    say(setup={"on": True, "output": "height"}, params={"profile": "s514", "upMode": "surround", "upHeight": 1, "frontInRear": 0.5}); time.sleep(1.5)
    x = record("height", 10); check("height speakers play", all(level(x[c], 440 if c % 2 == 0 else 550) > -45 for c in range(6, 10)), str([round(level(x[c], 440)) for c in range(10)]))
    say(tone=["speaker", 9]); time.sleep(0.5); x = record("height", 10)
    rms = [math.sqrt(sum(v * v for v in c[-RATE // 2:]) / (RATE // 2)) for c in x]; check("test tone only on TFR", rms[7] > 0.02 and max(rms[:7] + rms[8:]) < 1e-6, str([round(r, 4) for r in rms]))
    say(tone=None); say(setup={"on": True, "output": "stereo"}, params={"profile": "headphones", "upMode": "off"}); time.sleep(1.5)
    x = record("stereo", 2); d = level(x[0], 440) - level(x[1], 440); check("headphones: left speaker louder in the left ear, heard by both", 1 < d < 30, f"{d:.1f} dB")

    print("-- the person changes the default output while it runs")
    sh("pw-metadata", "0", "default.configured.audio.sink", '{ "name": "five" }', "Spa:String:JSON"); say(setup={"on": True}); time.sleep(0.8)
    snap, _ = show(); check("follows", snap["output"] == "five" and default() == "sweet-spot", f"{snap['output']} {default()}")

    print("-- off, and quitting")
    say(setup={"on": False}); time.sleep(1); snap, _ = show(); x = record("five", 6)
    check("gives the default back", default() == "five" and not snap["running"], str(default()))
    check("programs play on, straight", abs(level(x[0], 440) - TEN) < 1, f"{level(x[0], 440):.1f}")
    say(setup={"on": True}); time.sleep(0.7); on = default(); say(quit=1); app.wait(5); time.sleep(0.4)
    check("gives the default back on exit", on == "sweet-spot" and default() == "five", f"{on} {default()}")
    app = spawn(exe, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True); time.sleep(0.5); say(setup={"on": True}); time.sleep(0.8); app.kill(); time.sleep(0.8); x = record("stereo", 2); y = record("five", 6)
    check("after a crash the sound goes on", max(level(x[0], 440), level(y[0], 440)) > TEN - 1, f"{level(x[0], 440):.1f} {level(y[0], 440):.1f}")
finally:
    for p in reversed(procs):
        if p.poll() is None: p.kill()
    shutil.rmtree(tmp, ignore_errors=True)
print(f"{len(failed)} failed"); sys.exit(bool(failed))
