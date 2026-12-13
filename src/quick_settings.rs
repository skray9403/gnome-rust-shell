use std::process::Command;

use gtk4::gdk;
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

fn bt_enabled() -> bool {
    run_cmd("bluetoothctl", &["show"]).contains("Powered: yes")
}

fn dark_mode_enabled() -> bool {
    run_cmd("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"])
        .contains("prefer-dark")
}

fn dnd_enabled() -> bool {
    run_cmd("gsettings", &["get", "org.gnome.desktop.notifications", "show-banners"]) == "false"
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

#[derive(Clone)]
pub struct QuickSettingsWindow {
    window: ApplicationWindow,
    wifi_btn: Button,
    bt_btn: Button,
    dark_btn: Button,
    dnd_btn: Button,
    vol_scale: Scale,
    bright_scale: Scale,
}

fn make_tile(icon_name: &str, label_text: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class("rs-qs-tile");
    btn.set_hexpand(true);
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_halign(Align::Start);
    let icon = Image::from_icon_name(icon_name);
    icon.set_pixel_size(18);
    let lbl = Label::new(Some(label_text));
    row.append(&icon);
    row.append(&lbl);
    btn.set_child(Some(&row));
    btn
}

fn set_tile_active(btn: &Button, active: bool) {
    if active {
        btn.add_css_class("active");
    } else {
        btn.remove_css_class("active");
    }
}

impl QuickSettingsWindow {
    pub fn new(app: &Application) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("gnome-rust-shell:qs")
            .decorated(false)
            .resizable(false)
            .default_width(340)
            .build();
        window.add_css_class("rs-window");

        let root = GtkBox::new(Orientation::Vertical, 12);
        root.add_css_class("rs-notch-top");

        let header = Label::new(Some("Quick Settings"));
        header.add_css_class("rs-section-header");
        header.set_halign(Align::Start);
        root.append(&header);

        let grid = Grid::new();
        grid.set_row_spacing(8);
        grid.set_column_spacing(8);
        grid.set_column_homogeneous(true);

        let wifi_btn = make_tile("network-wireless-signal-excellent-symbolic", "Wi-Fi");
        let bt_btn = make_tile("bluetooth-active-symbolic", "Bluetooth");
        let dark_btn = make_tile("weather-clear-night-symbolic", "Dark Mode");
        let dnd_btn = make_tile("notifications-disabled-symbolic", "Do Not Disturb");

        grid.attach(&wifi_btn, 0, 0, 1, 1);
        grid.attach(&bt_btn, 1, 0, 1, 1);
        grid.attach(&dark_btn, 0, 1, 1, 1);
        grid.attach(&dnd_btn, 1, 1, 1, 1);
        root.append(&grid);

        // Volume row
        let vol_row = GtkBox::new(Orientation::Horizontal, 8);
        let vol_icon = Image::from_icon_name("audio-volume-high-symbolic");
        vol_icon.set_pixel_size(18);
        let vol_scale = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 2.0);
        vol_scale.set_hexpand(true);
        vol_scale.set_draw_value(false);
        vol_row.append(&vol_icon);
        vol_row.append(&vol_scale);
        root.append(&vol_row);

        // Brightness row
        let bright_row = GtkBox::new(Orientation::Horizontal, 8);
        let bright_icon = Image::from_icon_name("display-brightness-symbolic");
        bright_icon.set_pixel_size(18);
        let bright_scale = Scale::with_range(Orientation::Horizontal, 5.0, 100.0, 2.0);
        bright_scale.set_hexpand(true);
        bright_scale.set_draw_value(false);
        bright_row.append(&bright_icon);
        bright_row.append(&bright_scale);
        root.append(&bright_row);

        // Wire toggle clicks
        {
            let b = wifi_btn.clone();
            wifi_btn.connect_clicked(move |_| {
                let next = !wifi_enabled();
                let _ = Command::new("nmcli")
                    .args(["radio", "wifi", if next { "on" } else { "off" }])
                    .spawn();
                set_tile_active(&b, next);
            });
        }
        {
            let b = bt_btn.clone();
            bt_btn.connect_clicked(move |_| {
                let next = !bt_enabled();
                let _ = Command::new("bluetoothctl")
                    .args(["power", if next { "on" } else { "off" }])
                    .spawn();
                set_tile_active(&b, next);
            });
        }
        {
            let b = dark_btn.clone();
            dark_btn.connect_clicked(move |_| {
                let next = !dark_mode_enabled();
                let val = if next { "prefer-dark" } else { "default" };
                let _ = Command::new("gsettings")
                    .args(["set", "org.gnome.desktop.interface", "color-scheme", val])
                    .spawn();
                set_tile_active(&b, next);
            });
        }
        {
            let b = dnd_btn.clone();
            dnd_btn.connect_clicked(move |_| {
                let next = !dnd_enabled();
                let val = if next { "false" } else { "true" };
                let _ = Command::new("gsettings")
                    .args(["set", "org.gnome.desktop.notifications", "show-banners", val])
                    .spawn();
                set_tile_active(&b, next);
            });
        }

        vol_scale.connect_value_changed(|s| {
            let pct = s.value().round() as i32;
            let _ = Command::new("wpctl")
                .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{pct}%")])
                .spawn();
        });

        bright_scale.connect_value_changed(|s| {
            let pct = s.value().round() as i32;
            let _ = Command::new("brightnessctl")
                .args(["set", &format!("{pct}%")])
                .spawn();
        });

        // Esc closes popup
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
            wifi_btn,
            bt_btn,
            dark_btn,
            dnd_btn,
            vol_scale,
            bright_scale,
        }
    }

    pub fn refresh(&self) {
        set_tile_active(&self.wifi_btn, wifi_enabled());
        set_tile_active(&self.bt_btn, bt_enabled());
        set_tile_active(&self.dark_btn, dark_mode_enabled());
        set_tile_active(&self.dnd_btn, dnd_enabled());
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
