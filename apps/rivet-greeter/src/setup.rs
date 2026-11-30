//! `sudo rivet-greeter --setup`: make the shared folder, and say how to have greetd use the
//! greeter.

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::process::ExitCode;

/// How greetd should name this program: plain `rivet-greeter` when the system's own folders
/// have it (a package, or a link to a build), since greetd's user has nobody's own folders on
/// its path. Otherwise where this program is, in quotes when the path has a space, which would
/// split the command in two.
fn command_name() -> String {
    let here = std::env::current_exe().ok();
    let real = here.as_ref().and_then(|p| std::fs::canonicalize(p).ok());
    if ["/usr/bin/rivet-greeter", "/usr/local/bin/rivet-greeter"].iter().any(|p| std::fs::canonicalize(p).ok() == real && real.is_some()) {
        return "rivet-greeter".to_string();
    }
    quoted(&here.map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| "rivet-greeter".into()))
}

/// A path as one word of a shell command.
fn quoted(path: &str) -> String {
    if path.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c)) { path.to_string() } else { format!("'{}'", path.replace('\'', "'\\''")) }
}

/// The account greetd runs the greeter as: the `user` of its default session, else `greeter`.
fn greeter_user(config: &str) -> String {
    let mut section = "";
    for line in config.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
        } else if section == "[default_session]"
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "user"
        {
            return value.split('#').next().unwrap_or_default().trim().trim_matches('"').to_string();
        }
    }
    "greeter".to_string()
}

/// A login's user and group ids, from passwd's lines.
fn ids(passwd: &str, login: &str) -> Option<(u32, u32)> {
    passwd.lines().map(|l| l.split(':').collect::<Vec<_>>()).find(|f| f.first() == Some(&login)).and_then(|f| Some((f.get(2)?.parse().ok()?, f.get(3)?.parse().ok()?)))
}

/// Make the greeter's own folder for each person's chosen desktop, owned by its account, so
/// nobody else can make it first and turn remembering off. One someone else made is replaced.
fn make_chosen(root: &std::path::Path) -> Result<(), String> {
    let user = greeter_user(&std::fs::read_to_string("/etc/greetd/config.toml").unwrap_or_default());
    let (uid, gid) = ids(&std::fs::read_to_string("/etc/passwd").unwrap_or_default(), &user).ok_or_else(|| format!("There's no {user} account for greetd to run the greeter as"))?;
    let dir = root.join(rivet_lockscreen::handoff::CHOSEN);
    if std::fs::symlink_metadata(&dir).is_ok_and(|m| !m.is_dir() || m.uid() != uid) {
        let gone = if std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) { std::fs::remove_dir_all(&dir) } else { std::fs::remove_file(&dir) };
        gone.map_err(|e| format!("Couldn't replace {} ({e})", dir.display()))?;
    }
    if !dir.exists() {
        std::fs::create_dir(&dir).map_err(|e| format!("Couldn't make {} ({e})", dir.display()))?;
    }
    std::os::unix::fs::chown(&dir, Some(uid), Some(gid)).and_then(|_| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755))).map_err(|e| format!("Couldn't give {} to {user} ({e})", dir.display()))
}

/// Whether greetd's settings still start the greeter through Rivet Shell.
fn old_command(config: &str) -> bool {
    config.lines().filter(|l| !l.trim_start().starts_with('#')).any(|l| l.contains("rivet-shell greeter") || l.contains("rivet-shell\" greeter") || l.contains("rivet-shell' greeter"))
}

pub fn run() -> ExitCode {
    let root = rivet_lockscreen::handoff::dir();
    let root = root.as_path();
    if let Err(e) = std::fs::create_dir_all(root).and_then(|_| std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o1777))) {
        eprintln!("Couldn't make {} ({e}). Run this with sudo.", root.display());
        return ExitCode::FAILURE;
    }
    if let Err(e) = make_chosen(root) {
        eprintln!("{e}. The login screen won't remember the desktop each person picks.");
    }
    let me = command_name();
    println!(
        "Made {}. Rivet Shell leaves each person's wallpaper and look there by itself; on\n\
         another desktop, run `rivet-greeter sync --wallpaper PICTURE` as yourself.\n\n\
         To use the greeter, set greetd's default session in /etc/greetd/config.toml, with a\n\
         compositor to show it in. With cage:\n\n\
         [default_session]\n\
         command = \"cage -s -- {me}\"\n\
         user = \"greeter\"\n\n\
         With Softcore: command = \"softcore --greeter {me}\"\n\n\
         Or with Sway, a file with `exec \"{me}; swaymsg exit\"` in it, run as\n\
         `sway --config FILE`. Then change your wallpaper (or run rivet-greeter sync) so it\n\
         leaves yours, and restart greetd.",
        root.display()
    );
    if std::fs::read_to_string("/etc/greetd/config.toml").is_ok_and(|c| old_command(&c)) {
        println!(
            "\nYour greetd settings still start the greeter with `rivet-shell greeter`. That keeps\n\
             working for now, through this program, but Rivet Shell will stop offering it: change\n\
             it to {me} as above."
        );
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_with_spaces_stay_one_word() {
        assert_eq!(quoted("/usr/bin/rivet-greeter"), "/usr/bin/rivet-greeter");
        assert_eq!(quoted("/home/sam/My Code/rivet-greeter"), "'/home/sam/My Code/rivet-greeter'");
        assert_eq!(quoted("/a/it's"), "'/a/it'\\''s'");
    }

    #[test]
    fn finds_the_greeter_account() {
        assert_eq!(greeter_user("[terminal]\nvt = 1\n\n[default_session]\ncommand = \"cage -s -- rivet-greeter\"\nuser = \"greetd\" # the account\n"), "greetd");
        assert_eq!(greeter_user("[initial_session]\nuser = \"sam\"\n[default_session]\ncommand = \"x\"\n"), "greeter");
        assert_eq!(ids("root:x:0:0::/root:/bin/bash\ngreeter:x:950:951::/:/usr/bin/nologin\n", "greeter"), Some((950, 951)));
        assert_eq!(ids("root:x:0:0::/root:/bin/bash\n", "greeter"), None);
    }

    #[test]
    fn finds_the_old_command() {
        assert!(old_command("[default_session]\ncommand = \"cage -s -- rivet-shell greeter\"\n"));
        assert!(old_command("command = \"cage -s -- '/opt/my rivet/rivet-shell' greeter\"\n"));
        assert!(!old_command("# command = \"cage -s -- rivet-shell greeter\"\ncommand = \"cage -s -- rivet-greeter\"\n"));
    }
}
