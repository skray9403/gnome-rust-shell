use gtk4::gio;
use gtk4::prelude::*;

#[derive(Clone)]
pub struct AppItem {
    pub id: String,
    pub name: String,
    pub name_lower: String,
    pub desc: String,
    pub icon_name: String,
    pub app_info: gio::AppInfo,
}

pub fn load_installed_apps() -> Vec<AppItem> {
    let mut out = Vec::new();
    for info in gio::AppInfo::all() {
        if !info.should_show() {
            continue;
        }
        let Some(id) = info.id().map(|s| s.to_string()) else {
            continue;
        };
        let name = info.display_name().to_string();
        let desc = info.description().map(|s| s.to_string()).unwrap_or_default();
        let icon_name = info
            .icon()
            .and_then(|ic| ic.to_string().map(|s| s.to_string()))
            .unwrap_or_else(|| "application-x-executable-symbolic".to_string());
        out.push(AppItem {
            id,
            name_lower: name.to_ascii_lowercase(),
            name,
            desc,
            icon_name,
            app_info: info,
        });
    }
    out.sort_by(|a, b| a.name_lower.cmp(&b.name_lower));
    out
}

pub fn search_apps<'a>(apps: &'a [AppItem], query: &str, limit: usize) -> Vec<&'a AppItem> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return apps.iter().take(limit).collect();
    }
    let mut scored: Vec<(i32, &AppItem)> = apps
        .iter()
        .filter_map(|app| {
            let score = if app.name_lower == q {
                1000
            } else if app.name_lower.starts_with(&q) {
                700
            } else if app.name_lower.contains(&q) {
                450
            } else if app.desc.to_ascii_lowercase().contains(&q) || app.id.to_ascii_lowercase().contains(&q) {
                250
            } else {
                return None;
            };
            Some((score, app))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name_lower.cmp(&b.1.name_lower)));
    scored.into_iter().take(limit).map(|(_, a)| a).collect()
}
