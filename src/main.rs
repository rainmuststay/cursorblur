use gtk::{glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

const OPTION_PREFIX: &str = "plugin:cursorblur:";
const START_MARK: &str = "-- cursorblur-settings:start";
const END_MARK: &str = "-- cursorblur-settings:end";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Settings {
    enabled: bool,
    opacity: i32,
    min_speed: i32,
    trail_ms: i32,
    pause_fullscreen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            opacity: 50,
            min_speed: 29,
            trail_ms: 25,
            pause_fullscreen: true,
        }
    }
}

impl Settings {
    fn clamped(self) -> Self {
        Self {
            enabled: self.enabled,
            opacity: self.opacity.clamp(1, 100),
            min_speed: self.min_speed.clamp(0, 100),
            trail_ms: self.trail_ms.clamp(10, 150),
            pause_fullscreen: self.pause_fullscreen,
        }
    }

    fn lua_block(self) -> String {
        let s = self.clamped();
        format!(
            "-- cursorblur-settings:start
hl.plugin.load((os.getenv(\"HOME\") or \"\") .. \"/.local/lib/hyprcursorblur/cursorblur.so\")
hl.window_rule({{ match = {{ class = \"^(cursorblur|com[.]sapiens[.]cursorblur)$\" }}, float = true, center = true }})
hl.config({{
    plugin = {{
        cursorblur = {{
            enabled = {},
            opacity = {},
            min_speed = {},
            trail_ms = {},
            pause_fullscreen = {},
        }},
    }},
}})
-- cursorblur-settings:end",
            s.enabled, s.opacity, s.min_speed, s.trail_ms, s.pause_fullscreen
        )
    }
}

fn config_path() -> PathBuf {
    if let Some(path) = std::env::var_os("CURSORBLUR_CONFIG") {
        return PathBuf::from(path);
    }
    let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map_or_else(|| home.join(".config"), PathBuf::from);
    let caelestia = xdg.join("caelestia/hypr-user.lua");
    let hyprland = xdg.join("hypr/hyprland.lua");
    for candidate in [&caelestia, &hyprland] {
        if std::fs::read_to_string(candidate).is_ok_and(|text| text.contains(START_MARK)) {
            return candidate.clone();
        }
    }
    if hyprland.exists() {
        return hyprland;
    }
    if caelestia.exists() {
        return caelestia;
    }
    hyprland
}

fn replace_block(existing: &str, block: &str) -> String {
    let block = block.trim_end();
    if let Some(start) = existing.find(START_MARK) {
        if let Some(rel) = existing[start..].find(END_MARK) {
            let end = start + rel + END_MARK.len();
            let mut out = String::with_capacity(existing.len() + block.len());
            out.push_str(&existing[..start]);
            out.push_str(block);
            out.push_str(&existing[end..]);
            return out;
        }
    }
    let mut out = existing.to_string();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(block);
    out.push('\n');
    out
}

fn parse_saved(existing: &str) -> Option<Settings> {
    let start = existing.find(START_MARK)?;
    let rest = &existing[start..];
    let end = rest.find(END_MARK)?;
    let mut s = Settings::default();
    let mut found = false;
    for line in rest[..end].lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_end_matches(',').trim();
        match key.trim() {
            "enabled" => {
                if let Ok(v) = value.parse() {
                    s.enabled = v;
                    found = true;
                }
            }
            "opacity" => {
                if let Ok(v) = value.parse() {
                    s.opacity = v;
                    found = true;
                }
            }
            "min_speed" => {
                if let Ok(v) = value.parse() {
                    s.min_speed = v;
                    found = true;
                }
            }
            "trail_ms" => {
                if let Ok(v) = value.parse() {
                    s.trail_ms = v;
                    found = true;
                }
            }
            "pause_fullscreen" => {
                if let Ok(v) = value.parse() {
                    s.pause_fullscreen = v;
                    found = true;
                }
            }
            _ => {}
        }
    }
    found.then_some(s.clamped())
}

fn hyprctl(args: &[&str]) -> Result<String, String> {
    let out = Command::new("hyprctl")
        .args(args)
        .output()
        .map_err(|e| format!("Cannot run hyprctl: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(if err.is_empty() {
            "hyprctl failed".into()
        } else {
            err.into()
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn option_value(name: &str) -> Option<String> {
    let out = hyprctl(&["getoption", &format!("{OPTION_PREFIX}{name}")]).ok()?;
    let line = out.lines().next()?;
    Some(line.split_once(':')?.1.trim().to_string())
}

fn read_live() -> Option<Settings> {
    Some(
        Settings {
            enabled: option_value("enabled")? == "true",
            opacity: option_value("opacity")?.parse().ok()?,
            min_speed: option_value("min_speed")?.parse().ok()?,
            trail_ms: option_value("trail_ms")?.parse().ok()?,
            pause_fullscreen: option_value("pause_fullscreen")? == "true",
        }
        .clamped(),
    )
}

fn apply_live(s: Settings) -> Result<(), String> {
    let s = s.clamped();
    let lua = format!(
        "hl.config({{ plugin = {{ cursorblur = {{ enabled = {}, opacity = {}, min_speed = {}, trail_ms = {}, pause_fullscreen = {} }} }} }})",
        s.enabled, s.opacity, s.min_speed, s.trail_ms, s.pause_fullscreen
    );
    let out = hyprctl(&["eval", &lua])?;
    if out.starts_with("error") {
        return Err(out);
    }
    Ok(())
}

fn save_and_apply(s: Settings) -> Result<&'static str, String> {
    let path = config_path();
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let next = replace_block(&existing, &s.lua_block());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Cannot save config: {e}"))?;
    }
    let tmp = path.with_extension("lua.tmp");
    std::fs::write(&tmp, next).map_err(|e| format!("Cannot save config: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("Cannot save config: {e}"))?;
    let loaded = hyprctl(&["plugin", "list"]).is_ok_and(|s| s.contains("cursorblur"));
    if !loaded {
        return Ok("Saved. Load the cursorblur plugin to apply live.");
    }
    apply_live(s)?;
    Ok("Applied live and saved to your Hyprland config")
}

fn label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.style_context().add_class(class);
    label
}

fn row(title: &str, desc: &str, control: &gtk::Widget) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.style_context().add_class("row");
    let texts = gtk::Box::new(gtk::Orientation::Vertical, 2);
    texts.set_valign(gtk::Align::Center);
    texts.set_hexpand(true);
    let title = label(title, "row-title");
    title.set_xalign(0.0);
    let desc = label(desc, "hint");
    desc.set_xalign(0.0);
    texts.add(&title);
    texts.add(&desc);
    row.add(&texts);
    control.set_valign(gtk::Align::Center);
    row.add(control);
    row
}

fn card() -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.style_context().add_class("card");
    card
}

fn separator() -> gtk::Separator {
    gtk::Separator::new(gtk::Orientation::Horizontal)
}

type Hook = Rc<dyn Fn()>;

fn schedule_apply(
    state: Rc<RefCell<Settings>>,
    pending: Rc<Cell<bool>>,
    status: gtk::Label,
) {
    if pending.replace(true) {
        return;
    }
    glib::timeout_add_local(Duration::from_millis(120), move || {
        pending.set(false);
        let s = *state.borrow();
        match save_and_apply(s) {
            Ok(msg) => {
                status.style_context().remove_class("err");
                status.set_text(msg);
            }
            Err(e) => {
                status.style_context().add_class("err");
                status.set_text(&e);
            }
        }
        glib::ControlFlow::Break
    });
}

fn slider_row(
    title: &str,
    desc: &str,
    min: i32,
    max: i32,
    value: i32,
    format: fn(i32) -> String,
    changed: Rc<dyn Fn(i32)>,
) -> (gtk::Box, gtk::Scale) {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min as f64, max as f64, 1.0);
    scale.set_draw_value(false);
    scale.set_value(value as f64);
    scale.set_size_request(190, -1);
    scale.set_valign(gtk::Align::Center);
    let value_label = label(&format(value), "value");
    value_label.set_width_chars(8);
    value_label.set_xalign(1.0);
    let control = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    control.add(&scale);
    control.add(&value_label);
    scale.connect_value_changed(move |s| {
        let v = s.value().round() as i32;
        value_label.set_text(&format(v));
        changed(v);
    });
    (row(title, desc, control.upcast_ref::<gtk::Widget>()), scale)
}

fn switch_row(
    title: &str,
    desc: &str,
    active: bool,
    changed: Rc<dyn Fn(bool)>,
) -> (gtk::Box, gtk::Switch) {
    let sw = gtk::Switch::new();
    sw.set_active(active);
    sw.set_valign(gtk::Align::Center);
    sw.connect_active_notify(move |s| changed(s.is_active()));
    (row(title, desc, sw.upcast_ref::<gtk::Widget>()), sw)
}

const CSS: &str = r#"
window { background: #282828; }
window, button, label, scale { font-family: Inter, sans-serif; color: #f1e9da; font-size: 15px; }
.heading { font-size: 26px; font-weight: 700; }
.hint { font-size: 13px; color: #d4be98; }
.err { color: #f4828a; }
button { background: #3c3836; border: 1px solid #3c3836; box-shadow: none; text-shadow: none; border-radius: 8px; padding: 8px 12px; min-height: 0; min-width: 0; }
button:hover, button:focus { border-color: #d3869b; }
button:active { background: #9e596e; }
.card { background: #31302f; border-radius: 12px; }
.row { padding: 14px 16px; }
.row-title { font-size: 15px; font-weight: 600; }
.value { font-size: 13px; color: #e2a6b8; font-weight: 600; }
separator { background-color: #3c3836; min-height: 1px; }
scale trough { background-color: #3c3836; border: none; border-radius: 999px; min-height: 6px; }
scale highlight { background-color: #d3869b; border: none; border-radius: 999px; }
scale slider { background-color: #f1e9da; border: none; box-shadow: none; border-radius: 999px; min-width: 16px; min-height: 16px; margin: -5px; }
scale slider:hover { background-color: #e2a6b8; }
switch { background-color: #3c3836; border: 1px solid #3c3836; border-radius: 999px; }
switch:checked { background-color: #d3869b; border-color: #d3869b; }
switch slider { background-color: #f1e9da; border: none; border-radius: 999px; min-width: 18px; min-height: 18px; }
"#;

fn build_window(app: &gtk::Application) {
    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Cursor Blur")
        .decorated(false)
        .default_width(680)
        .default_height(520)
        .build();
    win.set_type_hint(gtk::gdk::WindowTypeHint::Dialog);
    win.set_position(gtk::WindowPosition::Center);
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let _ = win.set_icon_from_file(manifest.join("icons/cursorblur.png"));

    let provider = gtk::CssProvider::new();
    provider
        .load_from_data(CSS.as_bytes())
        .expect("cursorblur style");
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let saved = std::fs::read_to_string(config_path())
        .ok()
        .and_then(|text| parse_saved(&text));
    let initial = read_live().or(saved).unwrap_or_default().clamped();
    let loaded = hyprctl(&["plugin", "list"]).is_ok_and(|s| s.contains("cursorblur"));
    let state = Rc::new(RefCell::new(initial));
    let pending = Rc::new(Cell::new(false));

    let page = gtk::Box::new(gtk::Orientation::Vertical, 14);
    page.set_border_width(24);

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let titles = gtk::Box::new(gtk::Orientation::Vertical, 2);
    titles.add(&label("Cursor Blur", "heading"));
    titles.add(&label("Motion blur for the Hyprland pointer", "hint"));
    header.add(&titles);
    let close = gtk::Button::from_icon_name(Some("window-close-symbolic"), gtk::IconSize::Button);
    close.set_tooltip_text(Some("Close (Esc)"));
    close.set_valign(gtk::Align::Center);
    let window = win.downgrade();
    close.connect_clicked(move |_| {
        if let Some(w) = window.upgrade() {
            w.close();
        }
    });
    header.pack_end(&close, false, false, 0);
    page.pack_start(&header, false, false, 0);

    let status = label(
        if loaded {
            "Changes apply live and are saved to your Hyprland config"
        } else {
            "Plugin not loaded - changes are saved for next login"
        },
        "hint",
    );
    status.set_xalign(0.0);

    let schedule = {
        let state = state.clone();
        let pending = pending.clone();
        let status = status.clone();
        Rc::new(move || schedule_apply(state.clone(), pending.clone(), status.clone())) as Hook
    };

    // Enabled
    let enabled_card = card();
    let enabled_hook = schedule.clone();
    let enabled_state = state.clone();
    let (enabled_row, enabled_switch) = switch_row(
        "Enabled",
        "Draw fading afterimages behind the pointer",
        initial.enabled,
        Rc::new(move |v| {
            enabled_state.borrow_mut().enabled = v;
            enabled_hook();
        }),
    );
    enabled_card.add(&enabled_row);
    page.pack_start(&enabled_card, false, false, 0);

    // Blur shape
    let blur_card = card();
    let opacity_hook = schedule.clone();
    let opacity_state = state.clone();
    let (opacity_row, opacity_scale) = slider_row(
        "Opacity",
        "How solid the blur is right behind the pointer",
        1,
        100,
        initial.opacity,
        |v| format!("{v}%"),
        Rc::new(move |v| {
            opacity_state.borrow_mut().opacity = v;
            opacity_hook();
        }),
    );
    let trail_hook = schedule.clone();
    let trail_state = state.clone();
    let (trail_row, trail_scale) = slider_row(
        "Trail length",
        "How far back in time the blur reaches",
        10,
        150,
        initial.trail_ms,
        |v| format!("{v} ms"),
        Rc::new(move |v| {
            trail_state.borrow_mut().trail_ms = v;
            trail_hook();
        }),
    );
    let speed_hook = schedule.clone();
    let speed_state = state.clone();
    let (speed_row, speed_scale) = slider_row(
        "Minimum speed",
        "No blur below this pointer speed (0 = always blur)",
        0,
        100,
        initial.min_speed,
        |v| if v == 0 { "Always".into() } else { format!("{v} cm/s") },
        Rc::new(move |v| {
            speed_state.borrow_mut().min_speed = v;
            speed_hook();
        }),
    );
    blur_card.add(&opacity_row);
    blur_card.add(&separator());
    blur_card.add(&trail_row);
    blur_card.add(&separator());
    blur_card.add(&speed_row);
    page.pack_start(&blur_card, false, false, 0);

    // Fullscreen
    let full_card = card();
    let full_hook = schedule.clone();
    let full_state = state.clone();
    let (full_row, full_switch) = switch_row(
        "Pause in fullscreen",
        "No blur on a monitor showing a fullscreen window",
        initial.pause_fullscreen,
        Rc::new(move |v| {
            full_state.borrow_mut().pause_fullscreen = v;
            full_hook();
        }),
    );
    full_card.add(&full_row);
    page.pack_start(&full_card, false, false, 0);

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    footer.pack_start(&status, true, true, 0);
    let reset = gtk::Button::with_label("Reset defaults");
    reset.set_valign(gtk::Align::Center);
    let defaults = Settings::default();
    reset.connect_clicked(move |_| {
        opacity_scale.set_value(defaults.opacity as f64);
        trail_scale.set_value(defaults.trail_ms as f64);
        speed_scale.set_value(defaults.min_speed as f64);
        enabled_switch.set_active(defaults.enabled);
        full_switch.set_active(defaults.pause_fullscreen);
    });
    footer.pack_end(&reset, false, false, 0);
    page.pack_end(&footer, false, false, 0);

    win.add(&page);
    win.connect_key_press_event(|w, event| {
        if event.keyval() == gtk::gdk::keys::constants::Escape {
            w.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    win.show_all();
}

fn main() -> glib::ExitCode {
    glib::set_prgname(Some("cursorblur"));
    let app = gtk::Application::new(
        Some("com.sapiens.cursorblur"),
        gtk::gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    app.connect_activate(|app| {
        if let Some(win) = app.windows().first() {
            win.present();
        } else {
            build_window(app);
        }
    });
    app.connect_command_line(|app, line| {
        if line.arguments().iter().any(|arg| arg == "--toggle") {
            if let Some(win) = app.windows().first().filter(|w| w.is_visible()) {
                win.close();
                return 0;
            }
        }
        app.activate();
        0
    });
    app.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_block_round_trips_and_preserves_surrounding_config() {
        let s = Settings {
            enabled: false,
            opacity: 70,
            min_speed: 0,
            trail_ms: 60,
            pause_fullscreen: false,
        };
        let block = s.lua_block();
        assert!(block.contains("enabled = false,"));
        assert!(block.contains("opacity = 70,"));
        assert!(block.contains("trail_ms = 60,"));
        assert!(block.contains("hl.plugin.load((os.getenv(\"HOME\") or \"\") .. \"/.local/lib/hyprcursorblur/cursorblur.so\")"));
        assert!(!block.contains("if not (hl.plugin and hl.plugin.cursorblur)"));
        assert_eq!(parse_saved(&block), Some(s));

        let existing = format!("-- user header\n{block}\nhl.bind(\"X\", nil)\n");
        let changed = Settings { opacity: 20, ..s };
        let next = replace_block(&existing, &changed.lua_block());
        assert!(next.starts_with("-- user header\n"));
        assert!(next.ends_with("\nhl.bind(\"X\", nil)\n"));
        assert!(!next.contains("opacity = 70"));
        assert_eq!(parse_saved(&next), Some(changed));

        let appended = replace_block("existing = true\n", &changed.lua_block());
        assert!(appended.starts_with("existing = true\n\n"));
        assert_eq!(parse_saved(&appended), Some(changed));
    }

    #[test]
    fn settings_are_clamped_to_plugin_ranges() {
        let s = Settings {
            enabled: true,
            opacity: 500,
            min_speed: -5,
            trail_ms: 1,
            pause_fullscreen: true,
        }
        .clamped();
        assert_eq!((s.opacity, s.min_speed, s.trail_ms), (100, 0, 10));
    }
}
