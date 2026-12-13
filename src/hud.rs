use crate::fillet::{make_fillet, FilletCorner};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Application, ApplicationWindow, Box as GtkBox, Image, Label, Orientation, ProgressBar};

#[derive(Clone)]
struct HudTask {
    title: String,
    fraction: f64,
    status: String,
    icon: String,
}

#[derive(Clone)]
pub struct HudWindow {
    window: ApplicationWindow,
    icon: Image,
    title: Label,
    status: Label,
    progress: ProgressBar,
    tasks: Rc<RefCell<HashMap<String, HudTask>>>,
    hide_timer: Rc<RefCell<Option<glib::SourceId>>>,
}

impl HudWindow {
    pub fn new(app: &Application) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("gnome-rust-shell:hud")
            .decorated(false)
            .resizable(false)
            .default_width(280)
            .build();
        window.add_css_class("rs-window");

        let pill = GtkBox::new(Orientation::Horizontal, 10);
        pill.add_css_class("rs-pill-top");
        pill.set_valign(Align::Center);

        let icon = Image::from_icon_name("emblem-synchronizing-symbolic");
        icon.set_pixel_size(18);

        let text_col = GtkBox::new(Orientation::Vertical, 2);
        text_col.set_hexpand(true);

        let title = Label::new(Some("Ready"));
        title.add_css_class("rs-hud-title");
        title.set_halign(Align::Start);
        title.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        let status = Label::new(Some(""));
        status.add_css_class("rs-hud-status");
        status.set_halign(Align::Start);
        status.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        let progress = ProgressBar::new();
        progress.add_css_class("rs-progress");
        progress.set_hexpand(true);

        text_col.append(&title);
        text_col.append(&status);
        text_col.append(&progress);

        pill.append(&icon);
        pill.append(&text_col);
        let outer = GtkBox::new(Orientation::Horizontal, 0);
        outer.append(&make_fillet(FilletCorner::TopLeft, 16));
        outer.append(&pill);
        outer.append(&make_fillet(FilletCorner::TopRight, 16));
        window.set_child(Some(&outer));

        Self {
            window,
            icon,
            title,
            status,
            progress,
            tasks: Rc::new(RefCell::new(HashMap::new())),
            hide_timer: Rc::new(RefCell::new(None)),
        }
    }

    pub fn set_progress(&self, id: String, title: String, fraction: f64, status: String, icon: String) {
        if let Some(src) = self.hide_timer.borrow_mut().take() {
            src.remove();
        }
        self.tasks.borrow_mut().insert(
            id,
            HudTask {
                title,
                fraction,
                status,
                icon,
            },
        );
        self.render_active();
    }

    pub fn complete(&self, id: &str, message: &str) {
        let removed = self.tasks.borrow_mut().remove(id);
        if self.tasks.borrow().is_empty() {
            if let Some(t) = removed {
                self.title.set_text(&t.title);
            }
            self.status.set_text(message);
            self.progress.set_fraction(1.0);
            self.icon.set_icon_name(Some("emblem-ok-symbolic"));
            self.window.set_visible(true);

            if let Some(src) = self.hide_timer.borrow_mut().take() {
                src.remove();
            }
            let win = self.window.clone();
            let timer_ref = self.hide_timer.clone();
            let src = glib::timeout_add_seconds_local_once(2, move || {
                *timer_ref.borrow_mut() = None;
                win.set_visible(false);
            });
            *self.hide_timer.borrow_mut() = Some(src);
        } else {
            self.render_active();
        }
    }

    fn render_active(&self) {
        let tasks = self.tasks.borrow();
        let Some(first) = tasks.values().next() else {
            self.window.set_visible(false);
            return;
        };
        let extra = tasks.len().saturating_sub(1);
        let display_title = if extra > 0 {
            format!("{} (+{})", first.title, extra)
        } else {
            first.title.clone()
        };
        self.title.set_text(&display_title);
        self.status.set_text(&first.status);
        let ic = if first.icon.is_empty() {
            "emblem-synchronizing-symbolic"
        } else {
            &first.icon
        };
        self.icon.set_icon_name(Some(ic));
        if first.fraction < 0.0 {
            self.progress.pulse();
        } else {
            self.progress.set_fraction(first.fraction.clamp(0.0, 1.0));
        }
        self.window.set_visible(true);
    }
}
