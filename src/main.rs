mod apps;
mod dock;
mod fillet;
mod hud;
mod orb;
mod quick_settings;
mod spotlight;
mod style;

use std::sync::mpsc;

use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Application, CssProvider};
use zbus::{connection, interface};

use crate::apps::load_installed_apps;
use crate::dock::DockWindow;
use crate::hud::HudWindow;
use crate::orb::OrbWindow;
use crate::quick_settings::QuickSettingsWindow;
use crate::spotlight::{SpotlightMode, SpotlightWindow};

enum UiCommand {
    ToggleSpotlight(String),
    ToggleQuickSettings,
    SetDockVisible(bool),
    HudProgress {
        id: String,
        title: String,
        fraction: f64,
        status: String,
        icon: String,
    },
    HudComplete {
        id: String,
        message: String,
    },
    UpdateRunningApps(Vec<String>),
    CollapseToOrb(bool),
    RestoreFromOrb,
}

struct RustShellDbus {
    tx: mpsc::Sender<UiCommand>,
}

#[interface(name = "org.gnome.Shell.RustShell")]
impl RustShellDbus {
    fn toggle_spotlight(&self, mode: &str) {
        let _ = self.tx.send(UiCommand::ToggleSpotlight(mode.to_string()));
    }

    fn toggle_quick_settings(&self) {
        let _ = self.tx.send(UiCommand::ToggleQuickSettings);
    }

    fn set_dock_visible(&self, visible: bool) {
        let _ = self.tx.send(UiCommand::SetDockVisible(visible));
    }

    fn show_hud(&self, id: &str, title: &str, fraction: f64, status: &str, icon: &str) {
        let _ = self.tx.send(UiCommand::HudProgress {
            id: id.to_string(),
            title: title.to_string(),
            fraction,
            status: status.to_string(),
            icon: icon.to_string(),
        });
    }

    fn complete_hud(&self, id: &str, message: &str) {
        let _ = self.tx.send(UiCommand::HudComplete {
            id: id.to_string(),
            message: message.to_string(),
        });
    }

    fn update_running_apps(&self, app_ids: Vec<String>) {
        let _ = self.tx.send(UiCommand::UpdateRunningApps(app_ids));
    }
    fn collapse_to_orb(&self, loading: bool) { let _ = self.tx.send(UiCommand::CollapseToOrb(loading)); }
    fn restore_from_orb(&self) { let _ = self.tx.send(UiCommand::RestoreFromOrb); }
}

fn spawn_dbus_server(tx: mpsc::Sender<UiCommand>) {
    std::thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        rt.block_on(async move {
            let iface = RustShellDbus { tx };
            if let Ok(fut) = connection::Builder::session()
                .and_then(|b| b.name("org.gnome.Shell.RustShell"))
                .and_then(|b| b.serve_at("/org/gnome/Shell/RustShell", iface))
                .map(|b| b.build())
            {
                if let Ok(_conn) = fut.await {
                    std::future::pending::<()>().await;
                }
            }
        });
    });
}

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().collect();

    // Fast CLI remote triggers so keybindings can invoke gnome-rust-shell directly
    if let Some(flag) = args.get(1).map(|s| s.as_str()) {
        let call = match flag {
            "--toggle-spotlight" => Some(("ToggleSpotlight", Some(("all",).to_variant()))),
            "--toggle-clipboard" => Some(("ToggleSpotlight", Some(("clipboard",).to_variant()))),
            "--toggle-qs" => Some(("ToggleQuickSettings", None)),
            _ => None,
        };
        if let Some((method, params)) = call {
            if let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) {
                if bus
                    .call_sync(
                        Some("org.gnome.Shell.RustShell"),
                        "/org/gnome/Shell/RustShell",
                        "org.gnome.Shell.RustShell",
                        method,
                        params.as_ref(),
                        None,
                        gio::DBusCallFlags::NONE,
                        1500,
                        gio::Cancellable::NONE,
                    )
                    .is_ok()
                {
                    return glib::ExitCode::SUCCESS;
                }
            }
        }
    }

    let app = Application::builder()
        .application_id("org.gnome.Shell.RustShellApp")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_activate(|app| {
        // Keep the resident shell process alive even when all popups are hidden
        let _hold = app.hold();
        std::mem::forget(_hold);

        if let Some(display) = gdk::Display::default() {
            let provider = CssProvider::new();
            provider.load_from_string(style::SHELL_CSS);
            gtk4::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let installed = load_installed_apps();
        let spotlight = SpotlightWindow::new(app, installed.clone());
        let qs = QuickSettingsWindow::new(app);
        let hud = HudWindow::new(app);
        let spot_for_orb = spotlight.clone();
        let orb = OrbWindow::new(app, move || { spot_for_orb.restore_in_corner(); });
        let orb_for_spot = orb.clone();
        spotlight.set_orb_callback(move || { orb_for_spot.show(false, "system-search-symbolic"); });

        let spot_for_dock = spotlight.clone();
        let qs_for_dock = qs.clone();
        let dock = DockWindow::new(
            app,
            &installed,
            move || spot_for_dock.toggle(SpotlightMode::All),
            move || qs_for_dock.toggle(),
        );

        let (tx, rx) = mpsc::channel::<UiCommand>();
        spawn_dbus_server(tx);

        // Drain D-Bus UI commands on GTK main thread (25ms responsive cadence)
        glib::timeout_add_local(std::time::Duration::from_millis(25), move || {
            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    UiCommand::ToggleSpotlight(mode) => {
                        let m = match mode.as_str() {
                            "apps" => SpotlightMode::Apps,
                            "files" => SpotlightMode::Files,
                            "clipboard" => SpotlightMode::Clipboard,
                            _ => SpotlightMode::All,
                        };
                        spotlight.toggle(m);
                    }
                    UiCommand::ToggleQuickSettings => qs.toggle(),
                    UiCommand::SetDockVisible(v) => dock.set_visible(v),
                    UiCommand::HudProgress {
                        id,
                        title,
                        fraction,
                        status,
                        icon,
                    } => hud.set_progress(id, title, fraction, status, icon),
                    UiCommand::HudComplete { id, message } => hud.complete(&id, &message),
                    UiCommand::UpdateRunningApps(ids) => dock.update_running(&ids),
                    UiCommand::CollapseToOrb(loading) => { spotlight.collapse_to_orb(); orb.show(loading, if loading { "emblem-synchronizing-symbolic" } else { "system-search-symbolic" }); }
                    UiCommand::RestoreFromOrb => { orb.hide(); spotlight.restore_in_corner(); }
                }
            }
            glib::ControlFlow::Continue
        });
    });

    app.run_with_args::<&str>(&[])
}
