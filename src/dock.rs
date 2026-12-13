use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gtk4::gio;
use gtk4::prelude::*;
use gtk4::{Align, Application, ApplicationWindow, Box as GtkBox, Button, Image, Orientation, Separator};

use crate::apps::AppItem;
use crate::fillet::{make_fillet, FilletCorner};

#[derive(Clone)]
pub struct DockWindow {
    window: ApplicationWindow,
    dots: Rc<RefCell<HashMap<String, GtkBox>>>,
}

impl DockWindow {
    pub fn new(
        app: &Application,
        installed: &[AppItem],
        on_spotlight: impl Fn() + 'static,
        on_qs: impl Fn() + 'static,
    ) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("gnome-rust-shell:dock")
            .decorated(false)
            .resizable(false)
            .build();
        window.add_css_class("rs-window");

        // Outer horizontal wrapper with concave bottom-left and bottom-right flowing fillets
        let outer = GtkBox::new(Orientation::Horizontal, 0);
        outer.set_valign(Align::End);

        let bar = GtkBox::new(Orientation::Horizontal, 6);
        bar.add_css_class("rs-dock-bottom");
        bar.set_valign(Align::End);

        let spot_btn = Button::new();
        spot_btn.add_css_class("rs-dock-btn");
        spot_btn.set_tooltip_text(Some("Spotlight Search"));
        let spot_ic = Image::from_icon_name("system-search-symbolic");
        spot_ic.set_pixel_size(24);
        spot_btn.set_child(Some(&spot_ic));
        spot_btn.connect_clicked(move |_| on_spotlight());
        bar.append(&spot_btn);

        let sep1 = Separator::new(Orientation::Vertical);
        sep1.add_css_class("rs-dock-sep");
        bar.append(&sep1);

        let fav_ids: Vec<String> = gio::Settings::new("org.gnome.shell")
            .strv("favorite-apps")
            .into_iter()
            .map(|s| s.to_string())
            .collect();

        let by_id: HashMap<&str, &AppItem> = installed.iter().map(|a| (a.id.as_str(), a)).collect();
        let dots: Rc<RefCell<HashMap<String, GtkBox>>> = Rc::new(RefCell::new(HashMap::new()));

        for fav in fav_ids.into_iter().take(12) {
            let Some(item) = by_id.get(fav.as_str()) else {
                continue;
            };
            let btn = Button::new();
            btn.add_css_class("rs-dock-btn");
            btn.set_tooltip_text(Some(&item.name));

            let col = GtkBox::new(Orientation::Vertical, 3);
            col.set_halign(Align::Center);
            col.set_valign(Align::Center);

            let img = if let Some(gicon) = item.app_info.icon() {
                Image::from_gicon(&gicon)
            } else if !item.icon_name.is_empty() {
                Image::from_icon_name(&item.icon_name)
            } else {
                Image::from_icon_name("application-x-executable-symbolic")
            };
            img.set_pixel_size(34);

            let dot = GtkBox::new(Orientation::Horizontal, 0);
            dot.add_css_class("rs-dot");
            dot.set_halign(Align::Center);

            col.append(&img);
            col.append(&dot);
            btn.set_child(Some(&col));

            let info = item.app_info.clone();
            btn.connect_clicked(move |_| {
                let _ = info.launch(&[], gio::AppLaunchContext::NONE);
            });

            dots.borrow_mut().insert(item.id.clone(), dot);
            bar.append(&btn);
        }

        let sep2 = Separator::new(Orientation::Vertical);
        sep2.add_css_class("rs-dock-sep");
        bar.append(&sep2);

        let qs_btn = Button::new();
        qs_btn.add_css_class("rs-dock-btn");
        qs_btn.set_tooltip_text(Some("Control Center"));
        let qs_ic = Image::from_icon_name("emblem-system-symbolic");
        qs_ic.set_pixel_size(24);
        qs_btn.set_child(Some(&qs_ic));
        qs_btn.connect_clicked(move |_| on_qs());
        bar.append(&qs_btn);

        outer.append(&make_fillet(FilletCorner::BottomLeft, 18));
        outer.append(&bar);
        outer.append(&make_fillet(FilletCorner::BottomRight, 18));
        window.set_child(Some(&outer));

        Self { window, dots }
    }

    pub fn set_visible(&self, visible: bool) {
        if visible {
            self.window.present();
        } else {
            self.window.set_visible(false);
        }
    }

    pub fn update_running(&self, app_ids: &[String]) {
        let running: HashSet<&str> = app_ids.iter().map(|s| s.as_str()).collect();
        for (id, dot) in self.dots.borrow().iter() {
            if running.contains(id.as_str()) {
                dot.add_css_class("running");
            } else {
                dot.remove_css_class("running");
            }
        }
    }
}
