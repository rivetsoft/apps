//! Desktop plumbing shared by the Rivet apps, with no user interface: the XDG folders,
//! bookmarks and drives (`places`), file types from shared-mime-info (`mime`), and default
//! applications, Open With and terminals (`launch`), and the default app for each role, such as
//! the web browser or the terminal (`defaults`), the program that marks pictures up (`edit`), and
//! the marker on folders kept from AI (`ai`), an app's `key=value` settings file (`settings`), one
//! copy of an app per session (`instance`), what an app had open for the desktop to put back after a login (`session`), the computer's processor, memory, uptime and processes (`system`), whether this copy is installed or a build (`install`), sizes and paths as they're shown (`text`), private temporary files (`private`), and what starts when you sign in (`autostart`).

rivet_i18n::catalog!("rivet-xdg");

pub mod ai;
#[cfg(feature = "portal")]
pub mod appearance;
pub mod autostart;
pub mod crash;
pub mod defaults;
pub mod edit;
pub mod install;
pub mod instance;
pub mod keyring;
pub mod launch;
pub mod mime;
#[cfg(feature = "portal")]
pub mod notify;
pub mod order;
pub mod places;
#[cfg(feature = "portal")]
pub mod portal;
pub mod private;
pub mod session;
pub mod settings;
pub mod system;
pub mod text;
pub mod trash;
#[cfg(feature = "portal")]
pub mod tray;

#[cfg(test)]
mod words {
    #[test]
    fn every_language_has_every_message() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
