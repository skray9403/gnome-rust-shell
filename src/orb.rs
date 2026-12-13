use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Button, Image};

#[derive(Clone)]
pub struct OrbWindow {
    window: ApplicationWindow,
    btn: Button,
    icon: Image,
}

impl OrbWindow {
    pub fn new(app: &Application, on_restore: impl Fn() + 'static) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("gnome-rust-shell:orb")
            .decorated(false)
            .resizable(false)
            .default_width(52)
            .default_height(52)
            .build();
        window.add_css_class("rs-window");

        let btn = Button::new();
        btn.add_css_class("rs-orb-btn");
        btn.set_tooltip_text(Some("Restore Spotlight (Corner)"));

        let icon = Image::from_icon_name("system-search-symbolic");
        icon.set_pixel_size(22);
        btn.set_child(Some(&icon));

        let win_click = window.clone();
        btn.connect_clicked(move |_| {
            win_click.set_visible(false);
            on_restore();
        });
        window.set_child(Some(&btn));

        Self { window, btn, icon }
    }

    pub fn show(&self, loading: bool, icon_name: &str) {
        if loading {
            self.btn.add_css_class("loading");
        } else {
            self.btn.remove_css_class("loading");
        }
        self.icon.set_icon_name(Some(if icon_name.is_empty() {
            "system-search-symbolic"
        } else {
            icon_name
        }));
        self.window.present();
    }

    pub fn hide(&self) {
        self.window.set_visible(false);
    }
}
