#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The desktop app: a window with the extension's panel, a tray icon, and the engine behind them.
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use sweetspot_core::layout::SPEAKERS;
use sweetspot_core::params::Params;
use sweetspot_core::rack::Tone;
use sweetspot_sys::{Rules, Setup, System};
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent, Wry};
use tauri_plugin_autostart::ManagerExt;

type Json = Map<String, Value>;
struct App {
    sys: System,
    /// Everything the panel saves, by name, as in the browser's own storage.
    store: Mutex<Json>,
    file: PathBuf,
    /// Turned on by the test page only, and off again when it closes.
    borrowed: AtomicBool,
    menu: Mutex<Option<(MenuItem<Wry>, CheckMenuItem<Wry>, MenuItem<Wry>)>>,
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
impl App {
    fn on(&self) -> bool {
        lock(&self.store).get("on").and_then(Value::as_bool).unwrap_or(false)
    }
    fn write(&self, some: Json) {
        let mut s = lock(&self.store);
        for (k, v) in some {
            if v.is_null() {
                s.remove(&k);
            } else {
                s.insert(k, v);
            }
        }
        // A new file put in place of the old one: a crash never leaves half a file.
        let new = self.file.with_extension("new");
        let done = serde_json::to_vec_pretty(&*s).map_err(std::io::Error::from).and_then(|b| std::fs::write(&new, b)).and_then(|_| std::fs::rename(&new, &self.file));
        if let Err(e) = done {
            eprintln!("settings not saved: {e}");
        }
    }
    /// Tells the engine what the saved choices ask for.
    fn apply(&self) {
        let s = lock(&self.store);
        let app = s.get("app").cloned().unwrap_or_default();
        let text = |k: &str| app.get(k).and_then(Value::as_str).filter(|v| !v.is_empty()).map(String::from);
        let rules = Rules {
            others: app.get("others").and_then(Value::as_bool).unwrap_or(true),
            apps: app.get("apps").and_then(Value::as_object).map(|a| a.iter().filter_map(|(k, v)| Some((k.clone(), v.as_bool()?))).collect()).unwrap_or_default(),
        };
        self.sys.apply(Setup { on: s.get("on").and_then(Value::as_bool).unwrap_or(false), output: text("output"), capture: text("capture"), rules, share: app.get("share").and_then(Value::as_bool).unwrap_or(false), ahead: app.get("ahead").and_then(Value::as_i64).unwrap_or(0).clamp(-100, 100) });
    }
    fn sound(&self) {
        if let Some(p) = lock(&self.store).get("params").and_then(|p| serde_json::from_value::<Params>(p.clone()).ok()) {
            self.sys.set(p);
        }
    }
}
fn names(list: &[usize]) -> Vec<&'static str> {
    list.iter().map(|c| SPEAKERS[*c]).collect()
}

#[tauri::command]
fn stored(app: State<App>) -> Json {
    lock(&app.store).clone()
}
#[tauri::command]
fn store(handle: AppHandle, app: State<App>, some: Json) {
    let keys: Vec<String> = some.keys().cloned().collect();
    // The profile belongs to the device in use: each one gets its own back when it returns.
    let profile = some.get("settings").and_then(|s| s.get("profile")).cloned();
    app.write(some);
    if let (Some(p), Some(d)) = (profile, app.sys.snapshot().output) {
        let mut all = lock(&app.store).get("deviceProfile").and_then(Value::as_object).cloned().unwrap_or_default();
        if all.get(&d) != Some(&p) {
            all.insert(d, p);
            app.write(Map::from_iter([("deviceProfile".to_string(), Value::Object(all))]));
        }
    }
    app.apply();
    let _ = handle.emit("store", keys);
}
#[tauri::command]
fn params(app: State<App>, params: Value) {
    app.write(Map::from_iter([("params".to_string(), params)]));
    app.sound();
}
#[tauri::command]
fn power(handle: AppHandle, app: State<App>, on: bool, borrowed: Option<bool>) {
    app.borrowed.store(borrowed == Some(true), Ordering::Relaxed);
    app.write(Map::from_iter([("on".to_string(), json!(on))]));
    app.apply();
    if let Some((_, c, _)) = &*lock(&app.menu) {
        let _ = c.set_checked(on);
    }
    let _ = handle.emit("store", ["on"]);
}
#[tauri::command]
fn compare(app: State<App>) {
    app.sys.compare(!app.sys.bypassed());
}
#[tauri::command]
fn tone(app: State<App>, stage: Option<String>, speaker: String) {
    let c = SPEAKERS.iter().position(|s| *s == speaker);
    app.sys.tone(match (stage.as_deref(), c) {
        (Some("source"), Some(c)) => Some(Tone::Source(c)),
        (Some("speaker"), Some(c)) => Some(Tone::Speaker(c)),
        _ => None,
    });
}
#[tauri::command]
fn state(app: State<App>) -> Value {
    let on = app.on();
    let status = app.sys.status().filter(|_| on).map(|s| {
        let r = s.route;
        let (n_in, n_out) = (s.src_n, r.speakers.len());
        json!({
            "route": { "device": r.device, "bus": r.bus, "virtual": r.virtual_, "short": r.short, "name": r.name, "speakers": names(r.speakers), "ends": names(r.ends), "max": r.max },
            "meter": {
                "srcN": n_in, "kind": s.kind.as_str(), "level": s.level, "delay": s.delay_ms,
                "input": { "vu": s.input.0[..n_in], "peak": s.input.1[..n_in] }, "output": { "vu": s.output.0[..n_out], "peak": s.output.1[..n_out] },
            },
        })
    });
    json!({ "on": on, "bypass": app.sys.bypassed(), "status": status, "system": app.sys.snapshot(), "os": std::env::consts::OS })
}
/// `async`: these look at other programs' files, which must not hold up the window.
#[tauri::command]
async fn players(app: State<'_, App>) -> Result<Vec<sweetspot_sys::players::Player>, ()> {
    Ok(app.sys.players())
}
#[tauri::command]
async fn connect(app: State<'_, App>, id: String, on: bool) -> Result<Option<sweetspot_sys::players::Refusal>, ()> {
    Ok(app.sys.connect(&id, on).err())
}
#[tauri::command]
fn autostart(handle: AppHandle, on: Option<bool>) -> bool {
    let a = handle.autolaunch();
    let done = match on {
        Some(true) => a.enable(),
        Some(false) => a.disable(),
        None => Ok(()),
    };
    if let Err(e) = done {
        eprintln!("autostart: {e}");
    }
    a.is_enabled().unwrap_or(false)
}
#[tauri::command]
fn menu(app: State<App>, show: String, on: String, quit: String) {
    if let Some((a, b, c)) = &*lock(&app.menu) {
        let _ = (a.set_text(show), b.set_text(on), c.set_text(quit));
    }
}
#[tauri::command]
async fn save(handle: AppHandle, text: String) {
    use tauri_plugin_dialog::DialogExt;
    handle.dialog().file().set_file_name("sweet-spot.json").add_filter("JSON", &["json"]).save_file(move |p| {
        if let Some(p) = p.and_then(|p| p.into_path().ok()) {
            if let Err(e) = std::fs::write(&p, text) {
                eprintln!("{}: {e}", p.display());
            }
        }
    });
}
/// `async`: on Windows, making a window from a plain command stops the event loop.
#[tauri::command]
async fn window(handle: AppHandle, page: String) {
    if ["vu", "test"].contains(&page.as_str()) {
        open(&handle, &page, true);
    }
}

fn open(handle: &AppHandle, page: &str, visible: bool) {
    if let Some(w) = handle.get_webview_window(page) {
        let _ = (w.unminimize(), w.show(), w.set_focus());
        return;
    }
    let (w, h, title) = match page {
        "vu" => (640.0, 360.0, "Sweet Spot: VU meter"),
        "test" => (560.0, 760.0, "Sweet Spot"),
        _ => (560.0, 740.0, "Sweet Spot"),
    };
    if let Err(e) = WebviewWindowBuilder::new(handle, page, WebviewUrl::App(format!("ui/{page}.html").into())).title(title).inner_size(w, h).min_inner_size(if page == "vu" { 280.0 } else { 420.0 }, if page == "vu" { 180.0 } else { 300.0 }).visible(visible).build() {
        eprintln!("window: {e}");
    }
}
fn toggle(handle: &AppHandle) {
    let app = handle.state::<App>();
    let on = !app.on();
    power(handle.clone(), app, on, None);
}

/// Each output remembers its profile. One never seen before starts from its number of channels.
fn follow_device(handle: AppHandle) {
    let mut last = None;
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let app = handle.state::<App>();
        let snap = app.sys.snapshot();
        if snap.output == last || snap.output.is_none() {
            continue;
        }
        last = snap.output;
        let Some(id) = &last else { continue };
        let (known, mut settings, calibration) = {
            let s = lock(&app.store);
            let known = s.get("deviceProfile").and_then(|d| d.get(id)).and_then(Value::as_str).map(String::from);
            (known, s.get("settings").and_then(Value::as_object).cloned().unwrap_or_default(), s.get("calibration").cloned().unwrap_or_default())
        };
        let n = snap.devices.iter().find(|d| d.id == *id).map_or(2, |d| d.channels);
        let guess = match n {
            0..=3 => "stereo",
            4 | 5 => "quad",
            6 | 7 => "s51",
            8 | 9 => "s71",
            10 | 11 => "s514",
            _ => "s714",
        };
        let profile = known.unwrap_or_else(|| guess.into());
        if settings.get("profile").and_then(Value::as_str) == Some(&profile) {
            continue;
        }
        settings.insert("profile".into(), json!(profile));
        let mut params = lock(&app.store).get("params").and_then(Value::as_object).cloned().unwrap_or_default();
        params.insert("calibration".into(), calibration.get(&profile).cloned().unwrap_or(json!({})));
        params.insert("profile".into(), json!(profile));
        app.write(Map::from_iter([("settings".to_string(), Value::Object(settings)), ("params".to_string(), Value::Object(params))]));
        app.sound();
        let _ = handle.emit("store", ["settings"]);
        let _ = handle.emit("device", ());
    }
}

fn main() {
    if sweetspot_sys::guard() {
        return;
    }
    let hidden = std::env::args().any(|a| a == "--hidden");
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|h, _, _| open(h, "popup", true)))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(tauri_plugin_dialog::init());
    #[cfg(any(windows, target_os = "macos"))]
    let builder = builder.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|h, _, e| {
                if e.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                    compare(h.state::<App>());
                }
            })
            .build(),
    );
    let app = builder
        .invoke_handler(tauri::generate_handler![stored, store, params, power, compare, tone, state, players, connect, autostart, menu, save, window])
        .setup(move |a| {
            let dir = a.path().app_config_dir()?;
            std::fs::create_dir_all(&dir)?;
            let file = dir.join("settings.json");
            let mut store: Json = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            // The first time, the sound changes only when the person says so.
            store.entry("on").or_insert(json!(false));
            let on = store["on"] == json!(true);
            a.manage(App { sys: System::new(), store: Mutex::new(store), file, borrowed: AtomicBool::new(false), menu: Mutex::new(None) });
            let app = a.state::<App>();
            app.sound();
            app.apply();
            let h = a.handle().clone();
            let show = MenuItem::with_id(a, "show", "Sweet Spot", true, None::<&str>)?;
            let sw = CheckMenuItem::with_id(a, "on", "On", true, on, None::<&str>)?;
            let quit = MenuItem::with_id(a, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(a, &[&show, &sw, &quit])?;
            *lock(&app.menu) = Some((show, sw, quit));
            let tray = TrayIconBuilder::with_id("main")
                .icon(tauri::include_image!("icons/tray.png"))
                .tooltip("Sweet Spot")
                .menu(&menu)
                .show_menu_on_left_click(cfg!(target_os = "macos"))
                .on_menu_event(|h, e| match e.id().as_ref() {
                    "show" => open(h, "popup", true),
                    "on" => toggle(h),
                    "quit" => h.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        if !cfg!(target_os = "macos") {
                            open(t.app_handle(), "popup", true);
                        }
                    }
                })
                .build(a);
            if let Err(e) = tray {
                eprintln!("no tray: {e}"); // some Linux desktops have none; starting the app again shows the window
            }
            #[cfg(any(windows, target_os = "macos"))]
            {
                use tauri_plugin_global_shortcut::GlobalShortcutExt;
                // Another program may own the keys already: not worth stopping for.
                let _ = a.global_shortcut().register("Alt+Shift+B");
            }
            // The panel turns the settings into the engine's parameters, so it is loaded even when hidden.
            open(&h, "popup", !hidden);
            std::thread::spawn(move || follow_device(h));
            Ok(())
        })
        .on_window_event(|w, e| {
            let app = w.state::<App>();
            match (e, w.label()) {
                // Closing the window leaves the sound as it is; "Quit" is in the tray.
                (WindowEvent::CloseRequested { api, .. }, "popup") => {
                    api.prevent_close();
                    let _ = w.hide();
                }
                (WindowEvent::Destroyed, "test") => {
                    app.sys.tone(None);
                    if app.borrowed.load(Ordering::Relaxed) {
                        power(w.app_handle().clone(), app, false, None);
                    }
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("the app cannot start");
    app.run(|h, e| match e {
        tauri::RunEvent::Exit => h.state::<App>().sys.shut(),
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen { .. } => open(h, "popup", true),
        _ => {}
    });
}
