#!/usr/bin/env python3
"""Builds _locales/ from tools/lang/<code>.txt: one string per line, in KEYS order."""
import json, pathlib, re, sys
KEYS = """appDesc turnOn turnOff srcLabel output device preset reset import export p_stereo p_headphones p_headset71 p_speakers p_soundbar p_s514
pr_custom pr_standard pr_dialogue pr_movie pr_music pr_night tab_main tab_field tab_sub volume width limiter engine source source_auto source_direct
source_capture allSites noteFewer noteMulti upMode upMode_off upMode_copy upMode_surround upCenter upRear frontInRear rearInFront upInvert upHeight
rearDelay fsCenter fsShift fsDepth fsWrap fsFocus fsFrontSep fsRearSep downFront downCenter downRear downLfe normalize useSub subUpVolume bassRedir
bassFreq satIntact matrixHint matrixOff stIdle stDirect stCapture stWaiting stSilent stShort stLinux stPass stUnsupported stNoDirect stBadFile stWindows stDouble testTitle testHint stNoMedia stSilentFx
tab_rules ruleSite ruleTab ruleOther rule_auto rule_on rule_off rule_manual ruleList ruleAdd ruleRemove ruleTabHint ruleAccess ruleAllow stReady stRuleOff
abTitle stBypass presetSave presetName presetSaveDo presetDelete pr_mine rulePreset rulePreset_none siteSound levelOn levelTarget levelMax calTitle calHint calFor calLevel calDelay calCycle calReset grp_speakers grp_headphones downMode_adaptive
syncDelay h_profile h_preset h_meters h_volume h_width h_limiter h_levelOn h_levelTarget h_levelMax h_engine h_source h_syncDelay h_upMode
h_upCenter h_upRear h_frontInRear h_rearInFront h_upInvert h_upHeight h_rearDelay h_fsCenter h_fsShift h_fsDepth h_fsWrap h_fsFocus h_fsFrontSep h_fsRearSep
h_downMode h_downFront h_downCenter h_downRear h_downLfe h_downInvert h_normalize h_useSub h_subVolume h_subUpVolume h_bassRedir h_bassFreq h_satIntact h_matrix""".split()
root = pathlib.Path(__file__).resolve().parent
ref = None; bad = 0
files = sorted((root / "lang").glob("*.txt"), key=lambda p: p.stem != "en")
for f in files:
    lines = f.read_text(encoding="utf-8").strip().split("\n")
    if len(lines) != len(KEYS): print(f.stem, "has", len(lines), "lines, expected", len(KEYS)); bad = 1; continue
    s = dict(zip(KEYS, (l.strip() for l in lines)))
    ref = ref or dict(s)
    for k in KEYS:
        if sorted(re.findall(r"\{\d\}", s[k])) != sorted(re.findall(r"\{\d\}", ref[k])) or not s[k]: print(f.stem, k, "placeholder mismatch or empty"); bad = 1
    if len(s["appDesc"]) > 132: print(f.stem, "appDesc too long", len(s["appDesc"])); bad = 1
    sp = s.pop("p_speakers")
    s |= {"appName": "Sweet Spot", **{k: sp.replace("{1}", v) for k, v in {"p_s21": "2.1", "p_s30": "3.0", "p_s31": "3.1", "p_quad": "4.0", "p_s41": "4.1", "p_s50": "5.0", "p_s51": "5.1", "p_s71": "7.1"}.items()},
          "p_s714": s["p_s514"].replace("5.1.4", "7.1.4"), "tab_upmix": "Upmix", "tab_downmix": "Downmix", "tab_matrix": "Matrix", "upMode_freesurround": s["tab_field"], "downInvert": s["upInvert"], "subVolume": s["volume"], "downMode": s["upMode"], "downMode_standard": s["pr_standard"]}
    out = root.parent / "_locales" / f.stem; out.mkdir(parents=True, exist_ok=True)
    (out / "messages.json").write_text(json.dumps({k: {"message": v} for k, v in s.items()}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
print(len(files), "languages"); sys.exit(bad)
