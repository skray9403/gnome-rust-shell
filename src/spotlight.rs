use crate::fillet::{make_fillet, FilletCorner};
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, EventControllerKey, Image,
    Label, ListBox, ListBoxRow, Orientation, PolicyType, ScrolledWindow, SelectionMode,
};
use serde::Deserialize;

use crate::apps::{search_apps, AppItem};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpotlightMode {
    All,
    Apps,
    Files,
    Clipboard,
}

#[derive(Clone)]
enum RowAction {
    LaunchApp(gio::AppInfo),
    OpenUri(String),
    CopyText(String),
    RunTerminal(String),
    RunAi { provider: String, prompt: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileHit {
    uri: String,
    name: String,
    dir: String,
}

#[derive(Deserialize)]
struct EvalHit {
    found: bool,
    label: String,
    value: String,
    kind: String,
}

#[derive(Deserialize)]
struct ClipHit {
    text: String,
    preview: Option<String>,
    pinned: Option<bool>,
}

#[derive(Clone)]
pub struct SpotlightWindow {
    window: ApplicationWindow,
    root_box: GtkBox,
    on_orb: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    entry: Entry,
    results_scroll: ScrolledWindow,
    list: ListBox,
    mode: Rc<RefCell<SpotlightMode>>,
    mode_btns: Rc<Vec<(SpotlightMode, Button)>>,
    apps: Rc<Vec<AppItem>>,
    actions: Rc<RefCell<Vec<RowAction>>>,
    query_seq: Rc<RefCell<u64>>,
}

fn call_spotlightd(method: &str, params: Option<&glib::Variant>, on_reply: impl FnOnce(String) + 'static) {
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return;
    };
    bus.call(
        Some("org.gnome.Shell.SpotlightBackend"),
        "/org/gnome/Shell/SpotlightBackend",
        "org.gnome.Shell.SpotlightBackend",
        method,
        params,
        None,
        gio::DBusCallFlags::NONE,
        3000,
        gio::Cancellable::NONE,
        move |res| {
            if let Ok(val) = res {
                if let Some(s) = val.child_value(0).str() {
                    on_reply(s.to_string());
                }
            }
        },
    );
}

fn make_row(icon_name: &str, gicon: Option<&gio::Icon>, title: &str, subtitle: &str, badge: &str) -> ListBoxRow {
    let row = ListBoxRow::new();
    let hbox = GtkBox::new(Orientation::Horizontal, 10);
    hbox.set_valign(Align::Center);

    let img = if let Some(gi) = gicon {
        Image::from_gicon(gi)
    } else {
        Image::from_icon_name(icon_name)
    };
    img.set_pixel_size(24);

    let text_col = GtkBox::new(Orientation::Vertical, 1);
    text_col.set_hexpand(true);

    let t = Label::new(Some(title));
    t.add_css_class("rs-row-title");
    t.set_halign(Align::Start);
    t.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let s = Label::new(Some(subtitle));
    s.add_css_class("rs-row-sub");
    s.set_halign(Align::Start);
    s.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    text_col.append(&t);
    if !subtitle.is_empty() {
        text_col.append(&s);
    }

    hbox.append(&img);
    hbox.append(&text_col);

    if !badge.is_empty() {
        let b = Label::new(Some(badge));
        b.add_css_class("rs-badge");
        b.set_valign(Align::Center);
        hbox.append(&b);
    }

    row.set_child(Some(&hbox));
    row
}

impl SpotlightWindow {
    pub fn new(app: &Application, installed: Vec<AppItem>) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("gnome-rust-shell:spotlight")
            .decorated(false)
            .resizable(false)
            .default_width(640)
            .build();
        window.add_css_class("rs-window");

        let root = GtkBox::new(Orientation::Vertical, 10);
        root.add_css_class("rs-droop-top");

        let search_row = GtkBox::new(Orientation::Horizontal, 8);
        let entry = Entry::new();
        entry.add_css_class("rs-search-entry");
        entry.set_hexpand(true);
        entry.set_placeholder_text(Some("Search apps, files, math, gem/gpt, > cmd…"));
        let orb_btn = Button::with_label("Orb");
        orb_btn.add_css_class("rs-icon-btn");
        orb_btn.set_tooltip_text(Some("Collapse to bottom-right Orb (Ctrl+M)"));
        search_row.append(&entry);
        search_row.append(&orb_btn);
        root.append(&search_row);

        // Mode pill row
        let mode_row = GtkBox::new(Orientation::Horizontal, 6);
        let modes = [
            (SpotlightMode::All, "All"),
            (SpotlightMode::Apps, "Apps"),
            (SpotlightMode::Files, "Files"),
            (SpotlightMode::Clipboard, "Clipboard"),
        ];
        let mut mode_btns_vec = Vec::new();
        for (m, label) in modes {
            let b = Button::with_label(label);
            b.add_css_class("rs-mode-btn");
            if m == SpotlightMode::All {
                b.add_css_class("active");
            }
            mode_row.append(&b);
            mode_btns_vec.push((m, b));
        }
        root.append(&mode_row);

        let list = ListBox::new();
        list.add_css_class("rs-list");
        list.set_selection_mode(SelectionMode::Single);

        let results_scroll = ScrolledWindow::builder()
            .hscrollbar_policy(PolicyType::Never)
            .vscrollbar_policy(PolicyType::Automatic)
            .min_content_height(320)
            .max_content_height(420)
            .child(&list)
            .visible(false)
            .build();
        root.append(&results_scroll);

        let outer = GtkBox::new(Orientation::Horizontal, 0);
        outer.append(&make_fillet(FilletCorner::TopLeft, 18));
        outer.append(&root);
        outer.append(&make_fillet(FilletCorner::TopRight, 18));
        window.set_child(Some(&outer));

        let on_orb: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let this = Self {
            window,
            root_box: root,
            on_orb,
            entry,
            results_scroll,
            list,
            mode: Rc::new(RefCell::new(SpotlightMode::All)),
            mode_btns: Rc::new(mode_btns_vec),
            apps: Rc::new(installed),
            actions: Rc::new(RefCell::new(Vec::new())),
            query_seq: Rc::new(RefCell::new(0)),
        };

        { let me = this.clone(); orb_btn.connect_clicked(move |_| { me.collapse_to_orb(); }); }

        // Wire mode buttons
        for (m, b) in this.mode_btns.iter() {
            let me = this.clone();
            let target_mode = *m;
            b.connect_clicked(move |_| {
                me.set_mode(target_mode);
            });
        }

        // Wire live search
        {
            let me = this.clone();
            this.entry.connect_changed(move |_| {
                me.refresh_results();
            });
        }

        // Wire Enter on entry
        {
            let me = this.clone();
            this.entry.connect_activate(move |_| {
                me.activate_selected();
            });
        }

        // Wire row activation
        {
            let me = this.clone();
            this.list.connect_row_activated(move |_, row| {
                me.activate_index(row.index());
            });
        }

        // Keyboard navigation (Esc, Up, Down)
        let key_ctrl = EventControllerKey::new();
        let me_key = this.clone();
        key_ctrl.connect_key_pressed(move |_, key, _, mods| {
            if mods.contains(gdk::ModifierType::CONTROL_MASK) && (key == gdk::Key::m || key == gdk::Key::M) {
                me_key.collapse_to_orb();
                return glib::Propagation::Stop;
            }
            match key {
            gdk::Key::Escape => {
                me_key.window.set_visible(false);
                glib::Propagation::Stop
            }
            gdk::Key::Down => {
                me_key.move_selection(1);
                glib::Propagation::Stop
            }
            gdk::Key::Up => {
                me_key.move_selection(-1);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
        });
        this.window.add_controller(key_ctrl);

        this
    }

    pub fn set_mode(&self, mode: SpotlightMode) {
        *self.mode.borrow_mut() = mode;
        for (m, b) in self.mode_btns.iter() {
            if *m == mode {
                b.add_css_class("active");
            } else {
                b.remove_css_class("active");
            }
        }
        self.refresh_results();
    }

    pub fn set_orb_callback(&self, cb: impl Fn() + 'static) { *self.on_orb.borrow_mut() = Some(Box::new(cb)); }
    pub fn collapse_to_orb(&self) { self.window.set_visible(false); if let Some(cb) = self.on_orb.borrow().as_ref() { cb(); } }
    pub fn restore_in_corner(&self) {
        self.window.set_title(Some("gnome-rust-shell:spotlight-corner"));
        self.root_box.remove_css_class("rs-droop-top");
        self.root_box.add_css_class("rs-droop-bottom-right");
        self.window.present();
        self.entry.grab_focus();
    }

    pub fn toggle(&self, mode: SpotlightMode) {
        if self.window.is_visible() && *self.mode.borrow() == mode {
            self.window.set_visible(false);
            return;
        }
        self.window.set_title(Some("gnome-rust-shell:spotlight"));
        self.root_box.remove_css_class("rs-droop-bottom-right");
        self.root_box.add_css_class("rs-droop-top");
        self.entry.set_text("");
        self.set_mode(mode);
        self.window.present();
        self.entry.grab_focus();
    }

    fn clear_list(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        self.actions.borrow_mut().clear();
    }

    fn push_item(&self, icon: &str, gicon: Option<&gio::Icon>, title: &str, sub: &str, badge: &str, action: RowAction) {
        let row = make_row(icon, gicon, title, sub, badge);
        self.list.append(&row);
        self.actions.borrow_mut().push(action);
        if self.list.selected_row().is_none() {
            self.list.select_row(Some(&row));
        }
        self.results_scroll.set_visible(true);
    }

    fn move_selection(&self, delta: i32) {
        let count = self.actions.borrow().len() as i32;
        if count == 0 {
            return;
        }
        let cur = self.list.selected_row().map(|r| r.index()).unwrap_or(0);
        let next = (cur + delta).clamp(0, count - 1);
        if let Some(row) = self.list.row_at_index(next) {
            self.list.select_row(Some(&row));
            row.grab_focus();
            self.entry.grab_focus();
        }
    }

    fn activate_selected(&self) {
        let idx = self.list.selected_row().map(|r| r.index()).unwrap_or(0);
        self.activate_index(idx);
    }

    fn activate_index(&self, idx: i32) {
        if idx < 0 {
            return;
        }
        let action = self.actions.borrow().get(idx as usize).cloned();
        let Some(action) = action else { return };
        match action {
            RowAction::LaunchApp(info) => {
                let _ = info.launch(&[], gio::AppLaunchContext::NONE);
                self.window.set_visible(false);
            }
            RowAction::OpenUri(uri) => {
                let _ = gio::AppInfo::launch_default_for_uri(&uri, gio::AppLaunchContext::NONE);
                self.window.set_visible(false);
            }
            RowAction::CopyText(text) => {
                if let Some(display) = gdk::Display::default() {
                    display.clipboard().set_text(&text);
                }
                self.window.set_visible(false);
            }
            RowAction::RunTerminal(cmd) => {
                let _ = Command::new("gnome-terminal")
                    .args(["--", "bash", "-lc", &format!("{cmd}; exec bash")])
                    .spawn();
                self.window.set_visible(false);
            }
            RowAction::RunAi { provider, prompt } => {
                let bin = format!("{}/.local/bin/spotlight-ai", std::env::var("HOME").unwrap_or_default());
                let _ = Command::new(bin).args([&provider, &prompt]).spawn();
                self.window.set_visible(false);
            }
        }
    }

    fn refresh_results(&self) {
        let seq = {
            let mut s = self.query_seq.borrow_mut();
            *s += 1;
            *s
        };
        self.clear_list();

        let raw = self.entry.text().to_string();
        let q = raw.trim().to_string();
        let mode = *self.mode.borrow();

        // Compact pill mode when empty in All
        if mode == SpotlightMode::All && q.is_empty() {
            self.results_scroll.set_visible(false);
            return;
        }
        self.results_scroll.set_visible(true);

        // AI commands: gem / gpt
        if let Some(prompt) = q.strip_prefix("gem ").or_else(|| q.strip_prefix("GEM ")) {
            self.push_item(
                "starred-symbolic",
                None,
                &format!("Ask Gemini: {prompt}"),
                "Opens spotlight-ai persistent webview",
                "Gemini",
                RowAction::RunAi {
                    provider: "gem".into(),
                    prompt: prompt.trim().into(),
                },
            );
            return;
        }
        if let Some(prompt) = q.strip_prefix("gpt ").or_else(|| q.strip_prefix("GPT ")) {
            self.push_item(
                "starred-symbolic",
                None,
                &format!("Ask ChatGPT: {prompt}"),
                "Opens spotlight-ai persistent webview",
                "GPT",
                RowAction::RunAi {
                    provider: "gpt".into(),
                    prompt: prompt.trim().into(),
                },
            );
            return;
        }

        // Terminal command: > cmd
        if let Some(cmd) = q.strip_prefix('>') {
            let trimmed = cmd.trim();
            if !trimmed.is_empty() {
                self.push_item(
                    "utilities-terminal-symbolic",
                    None,
                    trimmed,
                    "Run in GNOME Terminal",
                    "Shell",
                    RowAction::RunTerminal(trimmed.into()),
                );
            }
            return;
        }

        // Clipboard mode via spotlightd
        if mode == SpotlightMode::Clipboard {
            let me = self.clone();
            let filter = q.to_ascii_lowercase();
            call_spotlightd("LoadClipboard", None, move |json| {
                if *me.query_seq.borrow() != seq {
                    return;
                }
                if let Ok(items) = serde_json::from_str::<Vec<ClipHit>>(&json) {
                    for it in items.into_iter().take(25) {
                        let prev = it.preview.unwrap_or_else(|| it.text.chars().take(100).collect());
                        if !filter.is_empty() && !it.text.to_ascii_lowercase().contains(&filter) {
                            continue;
                        }
                        let badge = if it.pinned.unwrap_or(false) { "Pinned" } else { "Copy" };
                        me.push_item(
                            "edit-paste-symbolic",
                            None,
                            &prev,
                            "Press Enter to copy",
                            badge,
                            RowAction::CopyText(it.text),
                        );
                    }
                }
            });
            return;
        }

        // Native installed apps (All or Apps)
        if mode == SpotlightMode::All || mode == SpotlightMode::Apps {
            let cap = if mode == SpotlightMode::Apps { 24 } else { 5 };
            for app in search_apps(&self.apps, &q, cap) {
                let gicon = app.app_info.icon();
                self.push_item(
                    &app.icon_name,
                    gicon.as_ref(),
                    &app.name,
                    &app.desc,
                    "App",
                    RowAction::LaunchApp(app.app_info.clone()),
                );
            }
        }

        // Direct path lookup via spotlightd
        if q.starts_with("~/") || q == "~" || q.starts_with('/') {
            let expanded = if q.starts_with('~') {
                format!("{}{}", std::env::var("HOME").unwrap_or_default(), &q[1..])
            } else {
                q.clone()
            };
            let me = self.clone();
            let params = (expanded,).to_variant();
            call_spotlightd("ResolvePath", Some(&params), move |json| {
                if *me.query_seq.borrow() != seq {
                    return;
                }
                if let Ok(hits) = serde_json::from_str::<Vec<FileHit>>(&json) {
                    for f in hits {
                        me.push_item("folder-symbolic", None, &f.name, &f.dir, "Path", RowAction::OpenUri(f.uri));
                    }
                }
            });
            return;
        }

        // Instant math / unit evaluation via spotlightd
        if mode == SpotlightMode::All && q.len() >= 2 {
            let me = self.clone();
            let params = (q.clone(),).to_variant();
            call_spotlightd("Evaluate", Some(&params), move |json| {
                if *me.query_seq.borrow() != seq {
                    return;
                }
                if let Ok(ev) = serde_json::from_str::<EvalHit>(&json) {
                    if ev.found {
                        me.push_item(
                            "accessories-calculator-symbolic",
                            None,
                            &ev.value,
                            &ev.label,
                            &ev.kind,
                            RowAction::CopyText(ev.value.clone()),
                        );
                    }
                }
            });
        }

        // Indexed file search via spotlightd
        if (mode == SpotlightMode::All || mode == SpotlightMode::Files) && q.len() >= 2 {
            let limit: u32 = if mode == SpotlightMode::Files { 20 } else { 6 };
            let me = self.clone();
            let params = (q.clone(), limit).to_variant();
            call_spotlightd("SearchFiles", Some(&params), move |json| {
                if *me.query_seq.borrow() != seq {
                    return;
                }
                if let Ok(hits) = serde_json::from_str::<Vec<FileHit>>(&json) {
                    for f in hits {
                        me.push_item("text-x-generic-symbolic", None, &f.name, &f.dir, "File", RowAction::OpenUri(f.uri));
                    }
                }
            });
        } else if mode == SpotlightMode::Files && q.is_empty() {
            let me = self.clone();
            call_spotlightd("GetRecentFiles", None, move |json| {
                if *me.query_seq.borrow() != seq {
                    return;
                }
                if let Ok(hits) = serde_json::from_str::<Vec<FileHit>>(&json) {
                    for f in hits.into_iter().take(20) {
                        me.push_item("document-open-recent-symbolic", None, &f.name, &f.dir, "Recent", RowAction::OpenUri(f.uri));
                    }
                }
            });
        }
    }
}
