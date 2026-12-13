import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

const BUS_NAME = 'org.gnome.Shell.RustShell';
const BUS_PATH = '/org/gnome/Shell/RustShell';

export default class RustShellBridgeExtension extends Extension {
    enable() {
        this._dockVisible = false;
        this._dockHideTimer = 0;

        this._winCreatedId = global.display.connect('window-created', (_d, win) => {
            this._hookWindow(win);
        });
        for (const actor of global.get_window_actors()) {
            const win = actor.get_meta_window?.();
            if (win)
                this._hookWindow(win);
        }

        this._appSys = Shell.AppSystem.get_default();
        this._appStateId = this._appSys.connect('app-state-changed', () => this._pushRunningApps());
        this._pushRunningApps();

        // Top Search button (dontCreateMenu = true so clicks are never swallowed!)
        this._searchBtn = new PanelMenu.Button(0.0, 'Rust Spotlight', true);
        this._searchBtn.add_child(new St.Icon({
            icon_name: 'system-search-symbolic',
            style_class: 'system-status-icon',
        }));
        this._searchBtn.connect('button-press-event', (_a, ev) => {
            const btn = ev.get_button();
            if (btn === Clutter.BUTTON_SECONDARY) {
                this._callRust('ToggleQuickSettings', null);
                return Clutter.EVENT_STOP;
            }
            this._callRust('ToggleSpotlight', new GLib.Variant('(s)', ['all']));
            return Clutter.EVENT_STOP;
        });
        Main.panel.addToStatusArea(`${this.uuid}-search`, this._searchBtn, 0, 'right');

        // Dedicated Control Center trigger button right beside system icons
        this._qsBtn = new PanelMenu.Button(0.0, 'Rust Control Center', true);
        this._qsBtn.add_child(new St.Icon({
            icon_name: 'open-menu-symbolic',
            style_class: 'system-status-icon',
        }));
        this._qsBtn.connect('button-press-event', () => {
            this._callRust('ToggleQuickSettings', null);
            return Clutter.EVENT_STOP;
        });
        Main.panel.addToStatusArea(`${this.uuid}-qs`, this._qsBtn, 1, 'right');

        // True autohiding bottom-edge reactive hotspot for the Dock
        this._setupDockHotspot();
        this._callRust('SetDockVisible', new GLib.Variant('(b)', [false]));
    }

    disable() {
        if (this._dockHideTimer) {
            GLib.source_remove(this._dockHideTimer);
            this._dockHideTimer = 0;
        }
        if (this._dockHotspot) {
            Main.layoutManager.removeChrome(this._dockHotspot);
            this._dockHotspot.destroy();
            this._dockHotspot = null;
        }
        if (this._winCreatedId) {
            global.display.disconnect(this._winCreatedId);
            this._winCreatedId = 0;
        }
        if (this._appStateId && this._appSys) {
            this._appSys.disconnect(this._appStateId);
            this._appStateId = 0;
        }
        if (this._searchBtn) {
            this._searchBtn.destroy();
            this._searchBtn = null;
        }
        if (this._qsBtn) {
            this._qsBtn.destroy();
            this._qsBtn = null;
        }
        this._appSys = null;
    }

    _setupDockHotspot() {
        const mon = Main.layoutManager.primaryMonitor;
        if (!mon)
            return;
        this._dockHotspot = new St.Widget({
            reactive: true,
            x: mon.x + Math.round(mon.width * 0.2),
            y: mon.y + mon.height - 4,
            width: Math.round(mon.width * 0.6),
            height: 4,
        });
        this._dockHotspot.connect('enter-event', () => {
            this._showDock();
        });
        Main.layoutManager.addChrome(this._dockHotspot, {
            affectsInputRegion: true,
            trackFullscreen: true,
        });
    }

    _showDock() {
        if (!this._dockVisible) {
            this._dockVisible = true;
            this._callRust('SetDockVisible', new GLib.Variant('(b)', [true]));
        }
        this._startDockWatch();
    }

    _startDockWatch() {
        if (this._dockHideTimer)
            GLib.source_remove(this._dockHideTimer);
        this._dockHideTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 420, () => {
            const mon = Main.layoutManager.primaryMonitor;
            if (!mon) {
                this._dockHideTimer = 0;
                return GLib.SOURCE_REMOVE;
            }
            const [_x, py] = global.get_pointer();
            if (py < mon.y + mon.height - 78) {
                this._dockVisible = false;
                this._callRust('SetDockVisible', new GLib.Variant('(b)', [false]));
                this._dockHideTimer = 0;
                return GLib.SOURCE_REMOVE;
            }
            return GLib.SOURCE_CONTINUE;
        });
    }

    _callRust(method, params) {
        Gio.DBus.session.call(
            BUS_NAME,
            BUS_PATH,
            BUS_NAME,
            method,
            params,
            null,
            Gio.DBusCallFlags.NONE,
            1500,
            null,
            () => {}
        );
    }

    _pushRunningApps() {
        if (!this._appSys)
            return;
        const ids = this._appSys.get_running().map(a => a.get_id()).filter(Boolean);
        this._callRust('UpdateRunningApps', new GLib.Variant('(as)', [ids]));
    }

    _hookWindow(win) {
        const positionIfRust = () => {
            const title = win.get_title?.() || '';
            if (!title.startsWith('gnome-rust-shell:'))
                return;

            win.make_above();
            win.stick();

            const mon = Main.layoutManager.primaryMonitor;
            if (!mon)
                return;
            const rect = win.get_frame_rect();
            const topBarH = Main.panel?.height || 32;

            let x = mon.x + Math.round((mon.width - rect.width) / 2);
            let y = mon.y + topBarH;

            if (title === 'gnome-rust-shell:spotlight' || title === 'gnome-rust-shell:hud') {
                // Flush top-center Alcove drooping notch
                y = mon.y + topBarH;
            } else if (title === 'gnome-rust-shell:qs') {
                // Flush top-right corner drooping Control Center (0px gap top & right)
                x = mon.x + mon.width - rect.width;
                y = mon.y + topBarH;
            } else if (title === 'gnome-rust-shell:dock') {
                // Flush bottom-center drooping Dock (0px gap bottom)
                y = mon.y + mon.height - rect.height;
            } else if (title === 'gnome-rust-shell:orb') {
                // Bottom-right hover-reactive Orb
                x = mon.x + mon.width - rect.width - 16;
                y = mon.y + mon.height - rect.height - 16;
            } else if (title === 'gnome-rust-shell:spotlight-corner') {
                // Flush bottom-right corner drooping Spotlight
                x = mon.x + mon.width - rect.width;
                y = mon.y + mon.height - rect.height;
            }

            win.move_frame(true, x, y);
        };

        GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            positionIfRust();
            return GLib.SOURCE_REMOVE;
        });
        win.connect('notify::title', positionIfRust);
        win.connect('size-changed', positionIfRust);
    }
}
