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

        this._btn = new PanelMenu.Button(0.0, 'Rust Shell', false);
        const icon = new St.Icon({
            icon_name: 'system-search-symbolic',
            style_class: 'system-status-icon',
        });
        this._btn.add_child(icon);
        this._btn.connect('button-press-event', (_a, ev) => {
            if (ev.get_button() === Clutter.BUTTON_SECONDARY) {
                this._callRust('ToggleQuickSettings', null);
                return Clutter.EVENT_STOP;
            }
            this._callRust('ToggleSpotlight', new GLib.Variant('(s)', ['all']));
            return Clutter.EVENT_STOP;
        });
        Main.panel.addToStatusArea(this.uuid, this._btn, 0, 'right');
    }

    disable() {
        if (this._winCreatedId) {
            global.display.disconnect(this._winCreatedId);
            this._winCreatedId = 0;
        }
        if (this._appStateId && this._appSys) {
            this._appSys.disconnect(this._appStateId);
            this._appStateId = 0;
        }
        if (this._btn) {
            this._btn.destroy();
            this._btn = null;
        }
        this._appSys = null;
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
                // Flush top-edge Alcove/Droppy notch attachment
                y = mon.y + topBarH;
            } else if (title === 'gnome-rust-shell:qs') {
                // Flush top-right edge attachment
                x = mon.x + mon.width - rect.width - 12;
                y = mon.y + topBarH;
            } else if (title === 'gnome-rust-shell:dock') {
                // Flush bottom-edge attachment
                y = mon.y + mon.height - rect.height;
            } else if (title === 'gnome-rust-shell:orb') {
                // Bottom-right reactive Orb
                x = mon.x + mon.width - rect.width - 18;
                y = mon.y + mon.height - rect.height - 18;
            } else if (title === 'gnome-rust-shell:spotlight-corner') {
                // Corner-restored floating window above the orb position
                x = mon.x + mon.width - rect.width - 18;
                y = mon.y + mon.height - rect.height - 18;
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
