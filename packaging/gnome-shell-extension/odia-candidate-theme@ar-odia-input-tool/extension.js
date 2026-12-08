import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

export default class OdiaCandidateThemeExtension extends Extension {
    enable() {
        this._stylesheet = this.dir.get_child('stylesheet.css');
        this._themeContext = St.ThemeContext.get_for_stage(global.stage);
        this._themeContext.get_theme().load_stylesheet(this._stylesheet);
    }

    disable() {
        if (!this._stylesheet)
            return;

        this._themeContext.get_theme().unload_stylesheet(this._stylesheet);
        this._stylesheet = null;
        this._themeContext = null;
    }
}
