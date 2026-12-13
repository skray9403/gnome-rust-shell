pub const SHELL_CSS: &str = r#"
window.rs-window {
    background-color: transparent;
}

/* Top-center drooping Alcove notch (Spotlight) */
.rs-droop-top {
    background-color: #1c1c20;
    color: #f6f6f8;
    border-left: 1px solid #36363e;
    border-right: 1px solid #36363e;
    border-bottom: 1px solid #36363e;
    border-top: none;
    border-radius: 0px 0px 26px 26px;
    padding: 14px 16px 16px 16px;
}

/* Top-right corner drooping Control Center */
.rs-droop-top-right {
    background-color: #1c1c20;
    color: #f6f6f8;
    border-left: 1px solid #36363e;
    border-bottom: 1px solid #36363e;
    border-top: none;
    border-right: none;
    border-radius: 0px 0px 0px 28px;
    padding: 14px 16px 16px 16px;
}

/* Bottom-right corner drooping Spotlight (restored from Orb) */
.rs-droop-bottom-right {
    background-color: #1c1c20;
    color: #f6f6f8;
    border-left: 1px solid #36363e;
    border-top: 1px solid #36363e;
    border-right: none;
    border-bottom: none;
    border-radius: 26px 0px 0px 0px;
    padding: 14px 16px 14px 16px;
}

/* Top-center HUD capsule */
.rs-pill-top {
    background-color: #1c1c20;
    color: #f6f6f8;
    border-left: 1px solid #36363e;
    border-right: 1px solid #36363e;
    border-bottom: 1px solid #36363e;
    border-top: none;
    border-radius: 0px 0px 22px 22px;
    padding: 7px 16px 9px 16px;
}

/* Bottom-center drooping Dock */
.rs-dock-bottom {
    background-color: #1c1c20;
    border-left: 1px solid #36363e;
    border-right: 1px solid #36363e;
    border-top: 1px solid #36363e;
    border-bottom: none;
    border-radius: 24px 24px 0px 0px;
    padding: 8px 14px 6px 14px;
}

.rs-dock-sep {
    background-color: #36363e;
    min-width: 1px;
    margin: 8px 5px;
}

/* Bottom-right Orb */
.rs-orb-btn {
    background-color: #1c1c20;
    color: #f6f6f8;
    border: 1.5px solid #36363e;
    border-radius: 999px;
    min-width: 48px;
    min-height: 48px;
    padding: 0;
    transition: all 140ms ease-out;
}

.rs-orb-btn:hover,
.rs-orb-btn.loading {
    background-color: #26262c;
    border-color: #3584e4;
}

/* Control Center (macOS Bento x Adwaita Matte Dark) */
.rs-qs-header-pill {
    background-color: #26262c;
    color: #f6f6f8;
    border: 1px solid #36363e;
    border-radius: 999px;
    padding: 5px 12px;
    font-size: 12px;
    font-weight: 600;
}

.rs-qs-circle-btn {
    background-color: #26262c;
    color: #f6f6f8;
    border: 1px solid #36363e;
    border-radius: 999px;
    min-width: 31px;
    min-height: 31px;
    padding: 0;
    transition: all 120ms ease-out;
}

.rs-qs-circle-btn:hover {
    background-color: #35353d;
    border-color: #62a0ea;
}

.rs-bento-card {
    background-color: #26262c;
    border: 1px solid #32323a;
    border-radius: 16px;
    padding: 10px;
}

.rs-conn-btn {
    background-color: transparent;
    color: #f6f6f8;
    border: none;
    border-radius: 11px;
    padding: 5px 6px;
    transition: all 120ms ease-out;
}

.rs-conn-btn:hover {
    background-color: #32323a;
}

.rs-conn-icon {
    background-color: #35353d;
    color: #a1a1aa;
    border-radius: 999px;
    min-width: 32px;
    min-height: 32px;
}

.rs-conn-btn.active .rs-conn-icon {
    background-color: #3584e4;
    color: #ffffff;
}

.rs-qs-primary-title {
    font-size: 12.5px;
    font-weight: 700;
}

.rs-qs-primary-sub {
    font-size: 11px;
    color: #a1a1aa;
}

.rs-qs-wide-tile {
    background-color: #26262c;
    color: #f6f6f8;
    border: 1px solid #32323a;
    border-radius: 16px;
    padding: 10px 12px;
    transition: all 120ms ease-out;
}

.rs-qs-wide-tile:hover {
    background-color: #32323a;
}

.rs-qs-wide-tile.active {
    background-color: #3584e4;
    color: #ffffff;
    border-color: #3584e4;
}

.rs-qs-mini-tile {
    background-color: #26262c;
    color: #f6f6f8;
    border: 1px solid #32323a;
    border-radius: 15px;
    padding: 9px 6px;
    transition: all 120ms ease-out;
}

.rs-qs-mini-tile:hover {
    background-color: #32323a;
}

.rs-qs-mini-tile.active {
    background-color: #3584e4;
    color: #ffffff;
    border-color: #3584e4;
}

.rs-qs-mini-label {
    font-size: 11px;
    font-weight: 600;
}

.rs-slider-card {
    background-color: #26262c;
    border: 1px solid #32323a;
    border-radius: 16px;
    padding: 9px 12px;
}

.rs-slider-title {
    font-size: 11.5px;
    font-weight: 700;
    color: #f6f6f8;
}

scale.rs-slider trough {
    min-height: 11px;
    border-radius: 999px;
    background-color: #141418;
    border: 1px solid #32323a;
}

scale.rs-slider highlight {
    min-height: 11px;
    border-radius: 999px;
    background-color: #3584e4;
}

scale.rs-slider slider {
    min-width: 17px;
    min-height: 17px;
    border-radius: 999px;
    background-color: #f6f6f8;
    border: 2px solid #3584e4;
}

/* Spotlight */
.rs-search-entry {
    background-color: #141418;
    color: #ffffff;
    border: 1px solid #36363e;
    border-radius: 14px;
    padding: 9px 14px;
    font-size: 14.5px;
    font-weight: 500;
}

.rs-search-entry:focus {
    border-color: #3584e4;
}

.rs-icon-btn {
    background-color: #26262c;
    color: #f6f6f8;
    border: 1px solid #36363e;
    border-radius: 12px;
    padding: 6px 10px;
    font-size: 12px;
    font-weight: 600;
}

.rs-icon-btn:hover {
    background-color: #35353d;
    border-color: #62a0ea;
}

.rs-mode-btn {
    background-color: #26262c;
    color: #a1a1aa;
    border: 1px solid #32323a;
    border-radius: 999px;
    padding: 4px 12px;
    font-size: 12px;
    font-weight: 600;
}

.rs-mode-btn.active {
    background-color: #3584e4;
    color: #ffffff;
    border-color: #3584e4;
}

.rs-section-header {
    color: #8e8e98;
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
    background-color: #2a2a32;
}

.rs-row-title {
    color: #f6f6f8;
    font-size: 13.5px;
    font-weight: 600;
}

.rs-row-sub {
    color: #a1a1aa;
    font-size: 11.5px;
}

.rs-badge {
    background-color: #26262c;
    color: #d4d4d8;
    border-radius: 999px;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 600;
}

/* Dock Buttons & Running Pill Dash */
.rs-dock-btn {
    background-color: transparent;
    color: #f6f6f8;
    border: 1px solid transparent;
    border-radius: 13px;
    padding: 6px 8px;
    transition: all 120ms ease-out;
}

.rs-dock-btn:hover {
    background-color: #2c2c34;
    border-color: #3e3e48;
}

.rs-dot {
    min-width: 10px;
    min-height: 3px;
    border-radius: 999px;
    background-color: transparent;
    margin-top: 2px;
}

.rs-dot.running {
    background-color: #62a0ea;
}

/* HUD */
.rs-hud-title {
    color: #ffffff;
    font-size: 13px;
    font-weight: 600;
}

.rs-hud-status {
    color: #a1a1aa;
    font-size: 11px;
}

progressbar.rs-progress trough {
    min-height: 4px;
    border-radius: 999px;
    background-color: #2c2c34;
}

progressbar.rs-progress progress {
    min-height: 4px;
    border-radius: 999px;
    background-color: #3584e4;
}
"#;
