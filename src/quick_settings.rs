use std::process::Command;

use gtk4::gdk;
use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, EventControllerKey, Grid, Image,
    Label, Orientation, Scale,
};

use crate::fillet::{make_fillet, FilletCorner};

fn run_cmd(prog: &str, args: &[&str]) -> String {
    Command::new(prog).args(args).output().ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
fn wifi_enabled() -> bool { run_cmd("nmcli", &["radio", "wifi"]).eq_ignore_ascii_case("enabled") }
fn wifi_ssid() -> String {
    for line in run_cmd("nmcli", &["-t", "-f", "ACTIVE,SSID", "dev", "wifi"]).lines() {
        if let Some(ssid) = line.strip_prefix("yes:") { if !ssid.is_empty() { return ssid.to_string(); } }
    }
    if wifi_enabled() { "Not connected".into() } else { "Off".into() }
}
fn bt_enabled() -> bool { run_cmd("bluetoothctl", &["show"]).contains("Powered: yes") }
fn bt_device_name() -> String {
    if !bt_enabled() { return "Off".into(); }
    for line in run_cmd("bluetoothctl", &["devices", "Connected"]).lines() {
        let p: Vec<&str> = line.splitn(3, ' ').collect();
        if p.len() == 3 && !p[2].is_empty() { return p[2].to_string(); }
    }
    "On".into()
}
fn dark_mode_enabled() -> bool { run_cmd("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"]).contains("prefer-dark") }
fn dnd_enabled() -> bool { run_cmd("gsettings", &["get", "org.gnome.desktop.notifications", "show-banners"]) == "false" }
fn night_light_enabled() -> bool { run_cmd("gsettings", &["get", "org.gnome.settings-daemon.plugins.color", "night-light-enabled"]) == "true" }
fn power_saver_enabled() -> bool { run_cmd("powerprofilesctl", &["get"]) == "power-saver" }
fn airplane_enabled() -> bool { !wifi_enabled() && !bt_enabled() }
fn caffeine_enabled() -> bool { run_cmd("gsettings", &["get", "org.gnome.desktop.session", "idle-delay"]).contains(" 0") }

fn battery_pct() -> Option<u32> {
    for e in std::fs::read_dir("/sys/class/power_supply").ok()?.flatten() {
        if e.file_name().to_string_lossy().starts_with("BAT") {
            if let Ok(s) = std::fs::read_to_string(e.path().join("capacity")) {
                if let Ok(v) = s.trim().parse::<u32>() { return Some(v); }
            }
        }
    }
    None
}
fn get_volume_pct() -> f64 {
    run_cmd("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]).split_whitespace().nth(1)
        .and_then(|v| v.parse::<f64>().ok()).map(|v| (v * 100.0).clamp(0.0, 100.0)).unwrap_or(50.0)
}
fn get_brightness_pct() -> Option<f64> {
    for e in std::fs::read_dir("/sys/class/backlight").ok()?.flatten() {
        let cur = std::fs::read_to_string(e.path().join("brightness")).ok()?.trim().parse::<f64>().ok()?;
        let max = std::fs::read_to_string(e.path().join("max_brightness")).ok()?.trim().parse::<f64>().ok()?;
        if max > 0.0 { return Some((cur / max * 100.0).clamp(5.0, 100.0)); }
    }
    None
}
fn make_conn_row(icon_name: &str, title: &str, sub: &str) -> (Button, Label) {
    let btn = Button::new(); btn.add_css_class("rs-conn-btn"); btn.set_hexpand(true);
    let row = GtkBox::new(Orientation::Horizontal, 9); row.set_valign(Align::Center);
    let iw = GtkBox::new(Orientation::Horizontal, 0); iw.add_css_class("rs-conn-icon");
    iw.set_halign(Align::Center); iw.set_valign(Align::Center);
    let ic = Image::from_icon_name(icon_name); ic.set_pixel_size(15); ic.set_hexpand(true); iw.append(&ic);
    let col = GtkBox::new(Orientation::Vertical, 1); col.set_hexpand(true);
    let t = Label::new(Some(title)); t.add_css_class("rs-qs-primary-title"); t.set_halign(Align::Start);
    let s = Label::new(Some(sub)); s.add_css_class("rs-qs-primary-sub"); s.set_halign(Align::Start);
    s.set_ellipsize(EllipsizeMode::End); s.set_max_width_chars(15);
    col.append(&t); col.append(&s); row.append(&iw); row.append(&col); btn.set_child(Some(&row)); (btn, s)
}
fn make_mini_tile(icon_name: &str, label_text: &str) -> Button {
    let btn = Button::new(); btn.add_css_class("rs-qs-mini-tile"); btn.set_hexpand(true);
    let col = GtkBox::new(Orientation::Vertical, 5); col.set_halign(Align::Center); col.set_valign(Align::Center);
    let ic = Image::from_icon_name(icon_name); ic.set_pixel_size(17);
    let l = Label::new(Some(label_text)); l.add_css_class("rs-qs-mini-label");
    col.append(&ic); col.append(&l); btn.set_child(Some(&col)); btn
}
fn make_circle_btn(icon_name: &str, tooltip: &str) -> Button {
    let btn = Button::new(); btn.add_css_class("rs-qs-circle-btn"); btn.set_tooltip_text(Some(tooltip));
    let ic = Image::from_icon_name(icon_name); ic.set_pixel_size(15); btn.set_child(Some(&ic)); btn
}
fn set_active(btn: &Button, active: bool) { if active { btn.add_css_class("active"); } else { btn.remove_css_class("active"); } }

#[derive(Clone)]
pub struct QuickSettingsWindow {
    window: ApplicationWindow, bat_lbl: Label,
    wifi_btn: Button, wifi_sub: Label, bt_btn: Button, bt_sub: Label,
    dnd_btn: Button, dnd_sub: Label, dark_btn: Button, night_btn: Button,
    power_btn: Button, airplane_btn: Button, caffeine_btn: Button,
    vol_scale: Scale, bright_scale: Scale,
}

impl QuickSettingsWindow {
    pub fn new(app: &Application) -> Self {
        let window = ApplicationWindow::builder()
            .application(app).title("gnome-rust-shell:qs").decorated(false).resizable(false).default_width(384).build();
        window.add_css_class("rs-window");
        let outer = GtkBox::new(Orientation::Horizontal, 0); outer.set_valign(Align::Start);
        let root = GtkBox::new(Orientation::Vertical, 10); root.add_css_class("rs-droop-top-right"); root.set_hexpand(true);

        let header_row = GtkBox::new(Orientation::Horizontal, 7);
        let bat_pill = GtkBox::new(Orientation::Horizontal, 6); bat_pill.add_css_class("rs-qs-header-pill");
        let bat_ic = Image::from_icon_name("battery-good-symbolic"); bat_ic.set_pixel_size(15);
        let bat_lbl = Label::new(Some("—%")); bat_pill.append(&bat_ic); bat_pill.append(&bat_lbl);
        header_row.append(&bat_pill);
        let sp = GtkBox::new(Orientation::Horizontal, 0); sp.set_hexpand(true); header_row.append(&sp);

        let shot_btn = make_circle_btn("applets-screenshooter-symbolic", "Screenshot");
        let settings_btn = make_circle_btn("emblem-system-symbolic", "Settings");
        let lock_btn = make_circle_btn("system-lock-screen-symbolic", "Lock Screen");
        let power_off_btn = make_circle_btn("system-shutdown-symbolic", "Power Off");
        let ws = window.clone(); shot_btn.connect_clicked(move |_| { ws.set_visible(false); let _ = Command::new("gnome-screenshot").arg("-i").spawn(); });
        let wc = window.clone(); settings_btn.connect_clicked(move |_| { wc.set_visible(false); let _ = Command::new("gnome-control-center").spawn(); });
        let wl = window.clone(); lock_btn.connect_clicked(move |_| { wl.set_visible(false); let _ = Command::new("loginctl").arg("lock-session").spawn(); });
        let wp = window.clone(); power_off_btn.connect_clicked(move |_| { wp.set_visible(false); let _ = Command::new("gnome-session-quit").arg("--power-off").spawn(); });
        for b in [&shot_btn, &settings_btn, &lock_btn, &power_off_btn] { header_row.append(b); }
        root.append(&header_row);

        let bento = GtkBox::new(Orientation::Horizontal, 9); bento.set_homogeneous(true);
        let conn_card = GtkBox::new(Orientation::Vertical, 4); conn_card.add_css_class("rs-bento-card");
        let (wifi_btn, wifi_sub) = make_conn_row("network-wireless-signal-excellent-symbolic", "Wi-Fi", "On");
        let (bt_btn, bt_sub) = make_conn_row("bluetooth-active-symbolic", "Bluetooth", "On");
        conn_card.append(&wifi_btn); conn_card.append(&bt_btn); bento.append(&conn_card);

        let right_col = GtkBox::new(Orientation::Vertical, 9);
        let dnd_btn = Button::new(); dnd_btn.add_css_class("rs-qs-wide-tile"); dnd_btn.set_hexpand(true);
        let dnd_row = GtkBox::new(Orientation::Horizontal, 9); dnd_row.set_valign(Align::Center);
        let dnd_ic = Image::from_icon_name("notifications-disabled-symbolic"); dnd_ic.set_pixel_size(17);
        let dnd_txt = GtkBox::new(Orientation::Vertical, 1);
        let dnd_t = Label::new(Some("Focus")); dnd_t.add_css_class("rs-qs-primary-title"); dnd_t.set_halign(Align::Start);
        let dnd_sub = Label::new(Some("Off")); dnd_sub.add_css_class("rs-qs-primary-sub"); dnd_sub.set_halign(Align::Start);
        dnd_txt.append(&dnd_t); dnd_txt.append(&dnd_sub); dnd_row.append(&dnd_ic); dnd_row.append(&dnd_txt);
        dnd_btn.set_child(Some(&dnd_row));

        let pair = GtkBox::new(Orientation::Horizontal, 8); pair.set_homogeneous(true);
        let dark_btn = make_mini_tile("weather-clear-night-symbolic", "Dark");
        let night_btn = make_mini_tile("night-light-symbolic", "Night");
        pair.append(&dark_btn); pair.append(&night_btn);
        right_col.append(&dnd_btn); right_col.append(&pair); bento.append(&right_col); root.append(&bento);

        let bright_card = GtkBox::new(Orientation::Vertical, 5); bright_card.add_css_class("rs-slider-card");
        let b_lbl = Label::new(Some("Display")); b_lbl.add_css_class("rs-slider-title"); b_lbl.set_halign(Align::Start);
        let b_row = GtkBox::new(Orientation::Horizontal, 9);
        let b_ic = Image::from_icon_name("display-brightness-symbolic"); b_ic.set_pixel_size(16);
        let bright_scale = Scale::with_range(Orientation::Horizontal, 5.0, 100.0, 2.0);
        bright_scale.add_css_class("rs-slider"); bright_scale.set_hexpand(true); bright_scale.set_draw_value(false);
        b_row.append(&b_ic); b_row.append(&bright_scale); bright_card.append(&b_lbl); bright_card.append(&b_row);
        root.append(&bright_card);

        let vol_card = GtkBox::new(Orientation::Vertical, 5); vol_card.add_css_class("rs-slider-card");
        let v_lbl = Label::new(Some("Sound")); v_lbl.add_css_class("rs-slider-title"); v_lbl.set_halign(Align::Start);
        let v_row = GtkBox::new(Orientation::Horizontal, 9);
        let v_ic = Image::from_icon_name("audio-volume-high-symbolic"); v_ic.set_pixel_size(16);
        let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 2.0);
        vol_scale.add_css_class("rs-slider"); vol_scale.set_hexpand(true); vol_scale.set_draw_value(false);
        v_row.append(&v_ic); v_row.append(&vol_scale); vol_card.append(&v_lbl); vol_card.append(&v_row);
        root.append(&vol_card);

        let bg = Grid::new(); bg.set_column_spacing(8); bg.set_column_homogeneous(true);
        let power_btn = make_mini_tile("power-profile-power-saver-symbolic", "Eco Mode");
        let airplane_btn = make_mini_tile("airplane-mode-symbolic", "Airplane");
        let caffeine_btn = make_mini_tile("preferences-desktop-screensaver-symbolic", "Awake");
        bg.attach(&power_btn, 0, 0, 1, 1); bg.attach(&airplane_btn, 1, 0, 1, 1); bg.attach(&caffeine_btn, 2, 0, 1, 1);
        root.append(&bg);
        { let b = wifi_btn.clone(); let s = wifi_sub.clone(); wifi_btn.connect_clicked(move |_| { let n = !wifi_enabled(); let _ = Command::new("nmcli").args(["radio","wifi",if n {"on"} else {"off"}]).spawn(); set_active(&b, n); s.set_text(if n {"Connecting…"} else {"Off"}); }); }
        { let b = bt_btn.clone(); let s = bt_sub.clone(); bt_btn.connect_clicked(move |_| { let n = !bt_enabled(); let _ = Command::new("bluetoothctl").args(["power",if n {"on"} else {"off"}]).spawn(); set_active(&b, n); s.set_text(if n {"On"} else {"Off"}); }); }
        { let b = dnd_btn.clone(); let s = dnd_sub.clone(); dnd_btn.connect_clicked(move |_| { let n = !dnd_enabled(); let _ = Command::new("gsettings").args(["set","org.gnome.desktop.notifications","show-banners",if n {"false"} else {"true"}]).spawn(); set_active(&b, n); s.set_text(if n {"On"} else {"Off"}); }); }
        { let b = dark_btn.clone(); dark_btn.connect_clicked(move |_| { let n = !dark_mode_enabled(); let _ = Command::new("gsettings").args(["set","org.gnome.desktop.interface","color-scheme",if n {"prefer-dark"} else {"default"}]).spawn(); set_active(&b, n); }); }
        { let b = night_btn.clone(); night_btn.connect_clicked(move |_| { let n = !night_light_enabled(); let _ = Command::new("gsettings").args(["set","org.gnome.settings-daemon.plugins.color","night-light-enabled",if n {"true"} else {"false"}]).spawn(); set_active(&b, n); }); }
        { let b = power_btn.clone(); power_btn.connect_clicked(move |_| { let n = !power_saver_enabled(); let _ = Command::new("powerprofilesctl").args(["set",if n {"power-saver"} else {"balanced"}]).spawn(); set_active(&b, n); }); }
        { let b = airplane_btn.clone(); airplane_btn.connect_clicked(move |_| { let n = !airplane_enabled(); let _ = Command::new("nmcli").args(["radio","all",if n {"off"} else {"on"}]).spawn(); let _ = Command::new("bluetoothctl").args(["power",if n {"off"} else {"on"}]).spawn(); set_active(&b, n); }); }
        { let b = caffeine_btn.clone(); caffeine_btn.connect_clicked(move |_| { let n = !caffeine_enabled(); let _ = Command::new("gsettings").args(["set","org.gnome.desktop.session","idle-delay",if n {"0"} else {"300"}]).spawn(); set_active(&b, n); }); }
        vol_scale.connect_value_changed(|s| { let p = s.value().round() as i32; let _ = Command::new("wpctl").args(["set-volume","@DEFAULT_AUDIO_SINK@",&format!("{p}%")]).spawn(); });
        bright_scale.connect_value_changed(|s| { let p = s.value().round() as i32; let _ = Command::new("brightnessctl").args(["set",&format!("{p}%")]).spawn(); });
        let kc = gtk4::EventControllerKey::new(); let we = window.clone();
        kc.connect_key_pressed(move |_, k, _, _| { if k == gtk4::gdk::Key::Escape { we.set_visible(false); return gtk4::glib::Propagation::Stop; } gtk4::glib::Propagation::Proceed });
        window.add_controller(kc);
        outer.append(&make_fillet(FilletCorner::TopLeft, 20)); outer.append(&root); window.set_child(Some(&outer));
        Self { window, bat_lbl, wifi_btn, wifi_sub, bt_btn, bt_sub, dnd_btn, dnd_sub, dark_btn, night_btn, power_btn, airplane_btn, caffeine_btn, vol_scale, bright_scale }
    }
    pub fn refresh(&self) {
        if let Some(p) = battery_pct() { self.bat_lbl.set_text(&format!("{p}%")); }
        set_active(&self.wifi_btn, wifi_enabled()); self.wifi_sub.set_text(&wifi_ssid());
        set_active(&self.bt_btn, bt_enabled()); self.bt_sub.set_text(&bt_device_name());
        let d = dnd_enabled(); set_active(&self.dnd_btn, d); self.dnd_sub.set_text(if d {"On"} else {"Off"});
        set_active(&self.dark_btn, dark_mode_enabled()); set_active(&self.night_btn, night_light_enabled());
        set_active(&self.power_btn, power_saver_enabled()); set_active(&self.airplane_btn, airplane_enabled());
        set_active(&self.caffeine_btn, caffeine_enabled()); self.vol_scale.set_value(get_volume_pct());
        if let Some(b) = get_brightness_pct() { self.bright_scale.set_value(b); }
    }
    pub fn toggle(&self) { if self.window.is_visible() { self.window.set_visible(false); } else { self.refresh(); self.window.present(); } }
}
