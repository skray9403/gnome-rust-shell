pub const SHELL_CSS: &str = r#"
window.rs-window {
    background-color: transparent;
}

/* Alcove / Droppy top-edge attached notch surface */
.rs-notch-top {
    background-color: #141414;
    color: #f2f2f7;
    border-left: 1px solid #2f2f2f;
    border-right: 1px solid #2f2f2f;
    border-bottom: 1px solid #2f2f2f;
    border-top: none;
    border-radius: 0px 0px 24px 24px;
    padding: 14px 16px 16px 16px;
}

/* Corner-restored floating window when expanded from bottom-right Orb */
.rs-surface-corner {
    background-color: #141414;
    color: #f2f2f7;
    border: 1px solid #2f2f2f;
    border-radius: 22px;
    padding: 12px 14px;
}

/* Alcove / Droppy top-edge HUD capsule */
.rs-pill-top {
    background-color: #141414;
    color: #f2f2f7;
    border-left: 1px solid #2f2f2f;
    border-right: 1px solid #2f2f2f;
    border-bottom: 1px solid #2f2f2f;
    border-top: none;
    border-radius: 0px 0px 20px 20px;
    padding: 6px 16px 8px 16px;
}

/* Bottom-edge attached Dock */
.rs-dock-bottom {
    background-color: #141414;
    border-left: 1px solid #2f2f2f;
    border-right: 1px solid #2f2f2f;
    border-top: 1px solid #2f2f2f;
    border-bottom: none;
    border-radius: 22px 22px 0px 0px;
    padding: 8px 14px 6px 14px;
}

.rs-dock-sep {
    background-color: #2f2f2f;
    min-width: 1px;
    margin: 8px 6px;
}

/* Bottom-right hover-reactive Orb */
.rs-orb-btn {
    background-color: #141414;
    color: #f2f2f7;
    border: 1.5px solid #3a3a3e;
    border-radius: 999px;
    min-width: 48px;
    min-height: 48px;
    padding: 0;
    transition: all 140ms ease-out;
}

.rs-orb-btn:hover {
    background-color: #202024;
    border-color: #8ab4f8;
}

.rs-orb-btn.loading {
    border-color: #8ab4f8;
    background-color: #1b2230;
}

/* Quick Settings Header & Tiles */
.rs-qs-header-pill {
    background-color: #1d1d1f;
    color: #f2f2f7;
    border: 1px solid #2f2f2f;
    border-radius: 999px;
    padding: 5px 12px;
    font-size: 12px;
    font-weight: 600;
}

.rs-qs-circle-btn {
    background-color: #1d1d1f;
    color: #f2f2f7;
    border: 1px solid #2f2f2f;
    border-radius: 999px;
    min-width: 32px;
    min-height: 32px;
    padding: 0;
    transition: all 120ms ease-out;
}

.rs-qs-circle-btn:hover {
    background-color: #2a2a2e;
    border-color: #8ab4f8;
}

.rs-qs-primary-tile {
    background-color: #1d1d1f;
    color: #f2f2f7;
    border: 1px solid #2f2f2f;
    border-radius: 16px;
    padding: 10px 12px;
    transition: all 120ms ease-out;
}

.rs-qs-primary-tile:hover {
    background-color: #242428;
    border-color: #3f3f46;
}

.rs-qs-primary-tile.active {
    background-color: #8ab4f8;
    color: #111113;
    border-color: #8ab4f8;
}

.rs-qs-primary-title {
    font-size: 13px;
    font-weight: 700;
}

.rs-qs-primary-sub {
    font-size: 11px;
    opacity: 0.78;
}

.rs-qs-mini-tile {
    background-color: #1d1d1f;
    color: #e5e5ea;
    border: 1px solid #2f2f2f;
    border-radius: 16px;
    padding: 10px 6px;
    transition: all 120ms ease-out;
}

.rs-qs-mini-tile:hover {
    background-color: #242428;
    border-color: #3f3f46;
}

.rs-qs-mini-tile.active {
    background-color: #8ab4f8;
    color: #111113;
    border-color: #8ab4f8;
}

.rs-qs-mini-label {
    font-size: 11px;
    font-weight: 600;
}

/* Tactile Pill Sliders */
scale.rs-slider trough {
    min-height: 12px;
    border-radius: 999px;
    background-color: #1d1d1f;
    border: 1px solid #2f2f2f;
}

scale.rs-slider highlight {
    min-height: 12px;
    border-radius: 999px;
    background-color: #8ab4f8;
}

scale.rs-slider slider {
    min-width: 18px;
    min-height: 18px;
    border-radius: 999px;
    background-color: #f2f2f7;
    border: 2px solid #8ab4f8;
}

/* Spotlight */
.rs-search-entry {
    background-color: #1d1d1f;
    color: #ffffff;
    border: 1px solid #2f2f2f;
    border-radius: 14px;
    padding: 9px 14px;
    font-size: 15px;
    font-weight: 500;
}

.rs-search-entry:focus {
    border-color: #8ab4f8;
}

.rs-icon-btn {
    background-color: #1d1d1f;
    color: #d1d1d6;
    border: 1px solid #2f2f2f;
    border-radius: 12px;
    padding: 6px 10px;
    font-size: 12px;
    font-weight: 600;
}

.rs-icon-btn:hover {
    background-color: #2a2a2e;
    border-color: #8ab4f8;
    color: #ffffff;
}

.rs-mode-btn {
    background-color: #1d1d1f;
    color: #a1a1a6;
    border: 1px solid #2a2a2d;
    border-radius: 999px;
    padding: 4px 12px;
    font-size: 12px;
    font-weight: 600;
}

.rs-mode-btn.active {
    background-color: #8ab4f8;
    color: #111113;
    border-color: #8ab4f8;
}

.rs-section-header {
    color: #8e8e93;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    margin-top: 6px;
    margin-bottom: 4px;
    margin-left: 6px;
}

list.rs-list {
    background-color: transparent;
}

list.rs-list > row {
    border-radius: 12px;
    padding: 6px 10px;
    margin: 2px 0;
    background-color: transparent;
}

list.rs-list > row:selected,
list.rs-list > row:hover {
    background-color: #242428;
}

.rs-row-title {
    color: #f5f5f7;
    font-size: 14px;
    font-weight: 600;
}

.rs-row-sub {
    color: #98989d;
    font-size: 12px;
}

.rs-badge {
    background-color: #26262a;
    color: #d1d1d6;
    border-radius: 999px;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 600;
}

/* Dock Buttons & Running Pill Dash */
.rs-dock-btn {
    background-color: transparent;
    color: #f2f2f7;
    border: 1px solid transparent;
    border-radius: 14px;
    padding: 6px 8px;
    transition: all 120ms ease-out;
}

.rs-dock-btn:hover {
    background-color: #242428;
    border-color: #3a3a3e;
}

.rs-dot {
    min-width: 10px;
    min-height: 3px;
    border-radius: 999px;
    background-color: transparent;
    margin-top: 2px;
}

.rs-dot.running {
    background-color: #8ab4f8;
}

/* HUD */
.rs-hud-title {
    color: #ffffff;
    font-size: 13px;
    font-weight: 600;
}

.rs-hud-status {
    color: #a1a1a6;
    font-size: 11px;
}

progressbar.rs-progress trough {
    min-height: 4px;
    border-radius: 999px;
    background-color: #2a2a2e;
}

progressbar.rs-progress progress {
    min-height: 4px;
    border-radius: 999px;
    background-color: #8ab4f8;
}
"#;
