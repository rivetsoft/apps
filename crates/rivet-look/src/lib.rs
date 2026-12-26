//! The look shared by the Rivet apps: live desktop colours (`palette`), fonts, icon themes and
//! Rivet's own icons (`icons`, `builtin_icons`, `nerd`), theme-coloured code (`highlight`), and
//! the egui theme built from them (`theme`) in the desktop's Modern or Retro style (`style`, drawn
//! with `ink`), in-app windows (`windows`), the status bar Mail and Calendar share (`status`), and
//! the toolbar Rivet Files and Rivet Vice share (`toolbar`), and the search box the apps and the
//! shell share (`search`).

use rivet_xdg::places;

rivet_i18n::catalog!("rivet-look");

/// The palette's color type, for a program that paints in the desktop's colors with no window.
pub use eframe::egui::Color32;

pub mod a11y;
pub mod access_surface;
pub mod app_icon;
pub mod beige;
pub mod builtin_icons;
pub mod chooser;
pub mod clip;
pub mod crash;
pub mod decor;
pub mod dialog;
pub mod empty;
pub mod fonts;
pub mod glass;
pub mod glow;
pub mod glyphs;
pub mod highlight;
pub mod ink;
pub mod keys;
pub mod list;
pub mod live;
pub mod icon;
pub mod icons;
pub mod ime;
pub mod mdi;
pub mod nerd;
pub mod palette;
pub mod people;
pub mod panes;
pub mod prefs;
pub mod qt;
pub mod quick;
pub mod reading;
pub mod schemes;
pub mod search;
pub mod sidebar;
pub mod status;
pub mod style;
pub mod tabdrag;
pub mod tabs;
pub mod theme;
pub mod toolbar;
pub mod touch;
pub mod widgets;
pub mod windows;

#[cfg(test)]
mod words {
    #[test]
    fn every_language_has_every_word() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
