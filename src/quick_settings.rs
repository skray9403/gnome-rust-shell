use std::process::Command;

use gtk4::gdk;
use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, EventControllerKey, Grid, Image,
    Label, Orientation, Scale,
};

fn run_cmd(prog: &str, args: &[&str]) -> String {
    Command::new(prog)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn wifi_enabled() -> bool {
    run_cmd("nmcli", &["radio", "wifi"]).eq_ignore_ascii_case("enabled")
}

fn wifi_ssid() -> String {
    let out = run_cmd("nmcli", &["-t", "-f", "ACTIVE,SSID", "dev", "wifi"]);
    for line in out.lines() {
        if let Some(ssid) = line.strip_prefix("yes:") {
            if !ssid.is_empty() {
                return ssid.to_string();
            }
        }
    }
    if wifi_enabled() { "Not connected".into() } else { "Off".into() }
}

fn bt_enabled() -> bool {
    run_cmd("bluetoothctl", &["show"]).contains("Powered: yes")
}

fn bt_device_name() -> String {
    if !bt_enabled() {
        return "Off".into();
    }
    let out = run_cmd("bluetoothctl", &["devices", "Connected"]);
    for line in out.lines() {
        let parts: Vec<&str> = line.splitn(3, ' ').collect();
        if parts.len() == 3 && !parts[2].is_empty() {
            return parts[2].to_string();
        }
    }
    "On".into()
}

fn dark_mode_enabled() -> bool {
    run_cmd("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"])
        .contains("prefer-dark")
}

fn dnd_enabled() -> bool {
    run_cmd("gsettings", &["get", "org.gnome.desktop.notifications", "show-banners"]) == "false"
}

fn night_light_enabled() -> bool {
    run_cmd("gsettings", &["get", "org.gnome.settings-daemon.plugins.color", "night-light-enabled"])
        == "true"
}

fn power_saver_enabled() -> bool {
    run_cmd("powerprofilesctl", &["get"]) == "power-saver"
}

fn airplane_enabled() -> bool {
    !wifi_enabled() && !bt_enabled()
}

fn caffeine_enabled() -> bool {
    run_cmd("gsettings", &["get", "org.gnome.desktop.session", "idle-delay"]).contains(" 0")
}

fn battery_pct() -> Option<u32> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with("BAT") {
            if let Ok(s) = std::fs::read_to_string(e.path().join("capacity")) {
                if let Ok(v) = s.trim().parse::<u32>() {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn get_volume_pct() -> f64 {
    let out = run_cmd("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]);
    out.split_whitespace()
        .nth(1)
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| (v * 100.0).clamp(0.0, 100.0))
        .unwrap_or(50.0)
}

fn get_brightness_pct() -> Option<f64> {
    let entries = std::fs::read_dir("/sys/class/backlight").ok()?;
    for entry in entries.flatten() {
        let cur = std::fs::read_to_string(entry.path().join("brightness"))
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok())?;
        let max = std::fs::read_to_string(entry.path().join("max_brightness"))
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok())?;
        if max > 0.0 {
            return Some((cur / max * 100.0).clamp(5.0, 100.0));
        }
    }
    None
}

fn make_primary_tile(icon_name: &str, title: &str, sub: &str) -> (Button, Label) {
    let btn = Button::new();
    btn.add_css_class("rs-qs-primary-tile");
    btn.set_hexpand(true);

    let row = GtkBox::new(Orientation::Horizontal, 10);
    row.set_valign(Align::Center);
    let icon = Image::from_icon_name(icon_name);
    icon.set_pixel_size(18);

    let col = GtkBox::new(Orientation::Vertical, 1);
    col.set_hexpand(true);
    let t = Label::new(Some(title));
    t.add_css_class("rs-qs-primary-title");
    t.set_halign(Align::Start);
    let s = Label::new(Some(sub));
    s.add_css_class("rs-qs-primary-sub");
    s.set_halign(Align::Start);
    s.set_ellipsize(EllipsizeMode::End);
    s.set_max_width_chars(16);
    col.append(&t);
    col.append(&s);

    row.append(&icon);
    row.append(&col);
    btn.set_child(Some(&row));
    (btn, s)
}

fn make_mini_tile(icon_name: &str, label_text: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class("rs-qs-mini-tile");
    btn.set_hexpand(true);

    let col = GtkBox::new(Orientation::Vertical, 5);
    col.set_halign(Align::Center);
    col.set_valign(Align::Center);
    let icon = Image::from_icon_name(icon_name);
    icon.set_pixel_size(18);
    let lbl = Label::new(Some(label_text));
    lbl.add_css_class("rs-qs-mini-label");
    col.append(&icon);
    col.append(&lbl);
    btn.set_child(Some(&col));
    btn
}

fn make_circle_btn(icon_name: &str, tooltip: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class("rs-qs-circle-btn");
    btn.set_tooltip_text(Some(tooltip));
    let ic = Image::from_icon_name(icon_name);
    ic.set_pixel_size(15);
    btn.set_child(Some(&ic));
    btn
}

fn set_active(btn: &Button, active: bool) {
    if active {
        btn.add_css_class("active");
    } else {
        btn.remove_css_class("active");
    }
}

#[derive(Clone)]
pub struct QuickSettingsWindow {
    window: ApplicationWindow,
    bat_lbl: Label,
    wifi_btn: Button,
    wifi_sub: Label,
    bt_btn: Button,
    bt_sub: Label,
    night_btn: Button,
    dark_btn: Button,
    dnd_btn: Button,
    power_btn: Button,
    airplane_btn: Button,
    caffeine_btn: Button,
    vol_scale: Scale,
    bright_scale: Scale,
}

impl QuickSettingsWindow {
    pub fn new(app: &Application) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("gnome-rust-shell:qs")
            .decorated(false)
            .resizable(false)
            .default_width(376)
            .build();
        window.add_css_class("rs-window");

        let root = GtkBox::new(Orientation::Vertical, 12);
        root.add_css_class("rs-notch-top");

        // Header: Battery pill + 4 compact circular utility buttons
        let header_row = GtkBox::new(Orientation::Horizontal, 8);
        let bat_pill = GtkBox::new(Orientation::Horizontal, 6);
        bat_pill.add_css_class("rs-qs-header-pill");
        let bat_ic = Image::from_icon_name("battery-good-symbolic");
        bat_ic.set_pixel_size(15);
        let bat_lbl = Label::new(Some("—%"));
        bat_pill.append(&bat_ic);
        bat_pill.append(&bat_lbl);
        header_row.append(&bat_pill);

        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        header_row.append(&spacer);

        let shot_btn = make_circle_btn("applets-screenshooter-symbolic", "Screenshot");
        let settings_btn = make_circle_btn("emblem-system-symbolic", "Settings");
        let lock_btn = make_circle_btn("system-lock-screen-symbolic", "Lock Screen");
        let power_off_btn = make_circle_btn("system-shutdown-symbolic", "Power Off");

        let w_s = window.clone();
        shot_btn.connect_clicked(move |_| {
            w_s.set_visible(false);
            let _ = Command::new("gnome-screenshot").arg("-i").spawn();
        });
        let w_c = window.clone();
        settings_btn.connect_clicked(move |_| {
            w_c.set_visible(false);
            let _ = Command::new("gnome-control-center").spawn();
        });
        let w_l = window.clone();
        lock_btn.connect_clicked(move |_| {
            w_l.set_visible(false);
            let _ = Command::new("loginctl").arg("lock-session").spawn();
        });
        let w_p = window.clone();
        power_off_btn.connect_clicked(move |_| {
            w_p.set_visible(false);
            let _ = Command::new("gnome-session-quit").arg("--power-off").spawn();
        });

        header_row.append(&shot_btn);
        header_row.append(&settings_btn);
        header_row.append(&lock_btn);
        header_row.append(&power_off_btn);
        root.append(&header_row);

        // Tactile sliders (Volume & Brightness)
        let vol_row = GtkBox::new(Orientation::Horizontal, 10);
        let vol_icon = Image::from_icon_name("audio-volume-high-symbolic");
        vol_icon.set_pixel_size(17);
        let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 2.0);
        vol_scale.add_css_class("rs-slider");
        vol_scale.set_hexpand(true);
        vol_scale.set_draw_value(false);
        vol_row.append(&vol_icon);
        vol_row.append(&vol_scale);
        root.append(&vol_row);

        let bright_row = GtkBox::new(Orientation::Horizontal, 10);
        let bright_icon = Image::from_icon_name("display-brightness-symbolic");
        bright_icon.set_pixel_size(17);
        let bright_scale = Scale::with_range(Orientation::Horizontal, 5.0, 100.0, 2.0);
        bright_scale.add_css_class("rs-slider");
        bright_scale.set_hexpand(true);
        bright_scale.set_draw_value(false);
        bright_row.append(&bright_icon);
        bright_row.append(&bright_scale);
        root.append(&bright_row);

        // Primary 2-column connectivity pills
        let primary_grid = Grid::new();
        primary_grid.set_column_spacing(8);
        primary_grid.set_column_homogeneous(true);
        let (wifi_btn, wifi_sub) = make_primary_tile("network-wireless-signal-excellent-symbolic", "Wi-Fi", "On");
        let (bt_btn, bt_sub) = make_primary_tile("bluetooth-active-symbolic", "Bluetooth", "On");
        primary_grid.attach(&wifi_btn, 0, 0, 1, 1);
        primary_grid.attach(&bt_btn, 1, 0, 1, 1);
        root.append(&primary_grid);

        // Symmetrical 3x2 labeled toggle grid (zero orphan buttons)
        let mini_grid = Grid::new();
        mini_grid.set_row_spacing(8);
        mini_grid.set_column_spacing(8);
        mini_grid.set_column_homogeneous(true);

        let night_btn = make_mini_tile("night-light-symbolic", "Night Light");
        let dark_btn = make_mini_tile("weather-clear-night-symbolic", "Dark");
        let dnd_btn = make_mini_tile("notifications-disabled-symbolic", "DND");
        let power_btn = make_mini_tile("power-profile-power-saver-symbolic", "Eco");
        let airplane_btn = make_mini_tile("airplane-mode-symbolic", "Airplane");
        let caffeine_btn = make_mini_tile("preferences-desktop-screensaver-symbolic", "Awake");

        mini_grid.attach(&night_btn, 0, 0, 1, 1);
        mini_grid.attach(&dark_btn, 1, 0, 1, 1);
        mini_grid.attach(&dnd_btn, 2, 0, 1, 1);
        mini_grid.attach(&power_btn, 0, 1, 1, 1);
        mini_grid.attach(&airplane_btn, 1, 1, 1, 1);
        mini_grid.attach(&caffeine_btn, 2, 1, 1, 1);
        root.append(&mini_grid);

        // Wire toggle clicks
        {
            let b = wifi_btn.clone();
            let sub = wifi_sub.clone();
            wifi_btn.connect_clicked(move |_| {
                let next = !wifi_enabled();
                let _ = Command::new("nmcli").args(["radio", "wifi", if next { "on" } else { "off" }]).spawn();
                set_active(&b, next);
                sub.set_text(if next { "Connecting…" } else { "Off" });
            });
        }
        {
            let b = bt_btn.clone();
            let sub = bt_sub.clone();
            bt_btn.connect_clicked(move |_| {
                let next = !bt_enabled();
                let _ = Command::new("bluetoothctl").args(["power", if next { "on" } else { "off" }]).spawn();
                set_active(&b, next);
                sub.set_text(if next { "On" } else { "Off" });
            });
        }
        {
            let b = night_btn.clone();
            night_btn.connect_clicked(move |_| {
                let next = !night_light_enabled();
                let _ = Command::new("gsettings")
                    .args(["set", "org.gnome.settings-daemon.plugins.color", "night-light-enabled", if next { "true" } else { "false" }])
                    .spawn();
                set_active(&b, next);
            });
        }
        {
            let b = dark_btn.clone();
            dark_btn.connect_clicked(move |_| {
                let next = !dark_mode_enabled();
                let _ = Command::new("gsettings")
                    .args(["set", "org.gnome.desktop.interface", "color-scheme", if next { "prefer-dark" } else { "default" }])
                    .spawn();
                set_active(&b, next);
            });
        }
        {
            let b = dnd_btn.clone();
            dnd_btn.connect_clicked(move |_| {
                let next = !dnd_enabled();
                let _ = Command::new("gsettings")
                    .args(["set", "org.gnome.desktop.notifications", "show-banners", if next { "false" } else { "true" }])
                    .spawn();
                set_active(&b, next);
            });
        }
        {
            let b = power_btn.clone();
            power_btn.connect_clicked(move |_| {
                let next = !power_saver_enabled();
                let _ = Command::new("powerprofilesctl")
                    .args(["set", if next { "power-saver" } else { "balanced" }])
                    .spawn();
                set_active(&b, next);
            });
        }
        {
            let b = airplane_btn.clone();
            airplane_btn.connect_clicked(move |_| {
                let next = !airplane_enabled();
                let _ = Command::new("nmcli").args(["radio", "all", if next { "off" } else { "on" }]).spawn();
                let _ = Command::new("bluetoothctl").args(["power", if next { "off" } else { "on" }]).spawn();
                set_active(&b, next);
            });
        }
        {
            let b = caffeine_btn.clone();
            caffeine_btn.connect_clicked(move |_| {
                let next = !caffeine_enabled();
                let _ = Command::new("gsettings")
                    .args(["set", "org.gnome.desktop.session", "idle-delay", if next { "0" } else { "300" }])
                    .spawn();
                set_active(&b, next);
            });
        }

        vol_scale.connect_value_changed(|s| {
            let pct = s.value().round() as i32;
            let _ = Command::new("wpctl").args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{pct}%")]).spawn();
        });
        bright_scale.connect_value_changed(|s| {
            let pct = s.value().round() as i32;
            let _ = Command::new("brightnessctl").args(["set", &format!("{pct}%")]).spawn();
        });

        let key_ctrl = EventControllerKey::new();
        let win_esc = window.clone();
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                win_esc.set_visible(false);
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        window.add_controller(key_ctrl);
        window.set_child(Some(&root));

        Self {
            window,
            bat_lbl,
            wifi_btn,
            wifi_sub,
            bt_btn,
            bt_sub,
            night_btn,
            dark_btn,
            dnd_btn,
            power_btn,
            airplane_btn,
            caffeine_btn,
            vol_scale,
            bright_scale,
        }
    }

    pub fn refresh(&self) {
        if let Some(pct) = battery_pct() {
            self.bat_lbl.set_text(&format!("{pct}%"));
        }
        set_active(&self.wifi_btn, wifi_enabled());
        self.wifi_sub.set_text(&wifi_ssid());
        set_active(&self.bt_btn, bt_enabled());
        self.bt_sub.set_text(&bt_device_name());
        set_active(&self.night_btn, night_light_enabled());
        set_active(&self.dark_btn, dark_mode_enabled());
        set_active(&self.dnd_btn, dnd_enabled());
        set_active(&self.power_btn, power_saver_enabled());
        set_active(&self.airplane_btn, airplane_enabled());
        set_active(&self.caffeine_btn, caffeine_enabled());
        self.vol_scale.set_value(get_volume_pct());
        if let Some(b) = get_brightness_pct() {
            self.bright_scale.set_value(b);
        }
    }

    pub fn toggle(&self) {
        if self.window.is_visible() {
            self.window.set_visible(false);
        } else {
            self.refresh();
            self.window.present();
        }
    }
}
