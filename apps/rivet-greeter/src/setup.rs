//! `sudo rivet-greeter --setup`: make the shared folder, and say how to have greetd use the
//! greeter.

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::process::ExitCode;

/// How greetd should name this program: plain `rivet-greeter` when the system's own folders
/// have it (a package, or a link to a build), since greetd's user has nobody's own folders on
/// its path. Otherwise where this program is, in quotes when the path has a space, which would
/// split the command in two.
pub fn command_name() -> String {
    let here = std::env::current_exe().ok();
    let real = here.as_ref().and_then(|p| std::fs::canonicalize(p).ok());
    if ["/usr/bin/rivet-greeter", "/usr/local/bin/rivet-greeter"].iter().any(|p| std::fs::canonicalize(p).ok() == real && real.is_some()) {
        return "rivet-greeter".to_string();
    }
    quoted(&here.map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| "rivet-greeter".into()))
}

/// A path as one word of a shell command.
pub fn quoted(path: &str) -> String {
    if path.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+=:".contains(c)) { path.to_string() } else { format!("'{}'", path.replace('\'', "'\\''")) }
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
    let user = greeter_user(&std::fs::read_to_string(rivet_lockscreen::greetd_config::path()).unwrap_or_default());
    let (uid, gid) = ids(&std::fs::read_to_string("/etc/passwd").unwrap_or_default(), &user).ok_or_else(|| format!("There's no {user} account for greetd to run the greeter as"))?;
    let dir = root.join(rivet_lockscreen::handoff::CHOSEN);
    if std::fs::symlink_metadata(&dir).is_ok_and(|m| !m.is_dir() || m.uid() != uid) {
        let gone = if std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) { std::fs::remove_dir_all(&dir) } else { std::fs::remove_file(&dir) };
        gone.map_err(|e| format!("Couldn't replace {} ({e})", dir.display()))?;
    }
    if std::fs::symlink_metadata(&dir).is_err() {
        std::fs::create_dir(&dir).map_err(|e| format!("Couldn't make {} ({e})", dir.display()))?;
    }
    // Through the folder itself, opened without following a link: anyone may add to the
    // shared folder, and a link put here in the meantime mustn't be what root hands over.
    use std::os::unix::fs::OpenOptionsExt;
    let open = std::fs::File::options().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(&dir);
    open.and_then(|f| std::os::unix::fs::fchown(&f, Some(uid), Some(gid)).and_then(|_| f.set_permissions(std::fs::Permissions::from_mode(0o755)))).map_err(|e| format!("Couldn't give {} to {user} ({e})", dir.display()))
}

/// Take away what was left under an account's name by someone else (a folder, or a link to
/// somewhere of that person's), so their session can leave its own. The session refuses to
/// write through one, and only root can remove it from a folder like /tmp.
fn clear_squatted(root: &std::path::Path, passwd: &str) {
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let Some((uid, _)) = entry.file_name().to_str().and_then(|n| ids(passwd, n)) else { continue };
        let Ok(m) = std::fs::symlink_metadata(entry.path()) else { continue };
        if m.is_dir() && m.uid() != uid {
            let _ = std::fs::remove_dir_all(entry.path());
        } else if !m.is_dir() {
            let _ = std::fs::remove_file(entry.path());
        }
    }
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
    clear_squatted(root, &std::fs::read_to_string("/etc/passwd").unwrap_or_default());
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
    if std::fs::read_to_string(rivet_lockscreen::greetd_config::path()).is_ok_and(|c| old_command(&c)) {
        println!(
            "\nYour greetd settings still start the greeter with `rivet-shell greeter`. That keeps\n\
             working for now, through this program, but Rivet Shell will stop offering it: change\n\
             it to {me} as above."
        );
    }
    offer_lockbox();
    ExitCode::SUCCESS
}

/// The lines that hand the login password to Rivet Lockbox (docs/keyring.md), naming where its
/// program is. The leading `-` makes a missing module harmless.
fn lockbox_lines(helper: &str) -> String {
    ["auth    ", "session ", "password"].iter().map(|t| format!("-{t}  optional  pam_rivet_lockbox.so helper={helper}\n")).collect()
}

/// Where Rivet Lockbox's program is: a package's place, or install.sh's.
fn lockbox_helper() -> &'static str {
    ["/usr/bin/rivet-lockbox", "/usr/local/bin/rivet-lockbox"].into_iter().find(|p| std::path::Path::new(p).is_file()).unwrap_or("/usr/bin/rivet-lockbox")
}
const GREETD_PAM: &str = "/etc/pam.d/greetd";
/// Where a distribution keeps greetd's own PAM file when /etc/pam.d has none (Fedora,
/// openSUSE). A file of the same name in /etc/pam.d takes its place, so the lines go in a copy there.
const GREETD_PAM_VENDOR: [&str; 2] = ["/usr/lib/pam.d/greetd", "/usr/etc/pam.d/greetd"];

/// greetd's PAM file as it is now: the one in /etc/pam.d, else the distribution's, with where
/// that came from.
fn greetd_pam(etc: &std::path::Path, vendor: &[&std::path::Path]) -> Option<(String, Option<std::path::PathBuf>)> {
    if let Ok(text) = std::fs::read_to_string(etc) {
        return Some((text, None));
    }
    if etc.symlink_metadata().is_ok() {
        return None;
    }
    vendor.iter().find_map(|v| std::fs::read_to_string(v).ok().map(|text| (text, Some(v.to_path_buf()))))
}

/// Whether Rivet Lockbox's PAM module is installed, beside the system's own modules.
fn lockbox_installed() -> bool {
    ["/usr/lib/security", "/usr/lib64/security", "/lib/security", "/lib64/security", "/usr/lib/x86_64-linux-gnu/security", "/lib/x86_64-linux-gnu/security", "/usr/lib/aarch64-linux-gnu/security", "/lib/aarch64-linux-gnu/security"]
        .iter()
        .any(|d| std::path::Path::new(d).join("pam_rivet_lockbox.so").is_file())
}

/// Whether a PAM file already names Rivet Lockbox's module, outside comments.
fn has_lockbox(pam: &str) -> bool {
    pam.lines().any(|l| !l.trim_start().starts_with('#') && l.contains("pam_rivet_lockbox.so"))
}

/// The PAM file with Rivet Lockbox's lines at its end.
fn with_lockbox(pam: &str, helper: &str) -> String {
    let mut out = pam.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("# Rivet Lockbox: unlock the keyring with the login password.\n");
    out.push_str(&lockbox_lines(helper));
    out
}

/// With Rivet Lockbox installed and greetd's PAM file not handing it the password yet: asked at
/// a terminal, adds the lines (greetd's file is never changed without a yes); otherwise says
/// what to add.
fn offer_lockbox() {
    if !lockbox_installed() {
        return;
    }
    let vendor = GREETD_PAM_VENDOR.map(std::path::Path::new);
    let Some((pam, from)) = greetd_pam(std::path::Path::new(GREETD_PAM), &vendor) else { return };
    if has_lockbox(&pam) {
        return;
    }
    use std::io::{BufRead, IsTerminal, Write};
    let helper = lockbox_helper();
    let lines = lockbox_lines(helper).lines().map(|l| format!("  {l}")).collect::<Vec<_>>().join("\n");
    // Copied from the distribution's file first, which then stays as it is.
    let copy = from.as_ref().map(|f| format!("copy {} to {GREETD_PAM} and ", f.display())).unwrap_or_default();
    if !std::io::stdin().is_terminal() {
        println!("\nTo unlock Rivet Lockbox with the login password, {copy}add these lines to the end of {GREETD_PAM}:\n\n{lines}");
        return;
    }
    let adds = match &from {
        Some(f) => format!("This copies {} to {GREETD_PAM} and adds three lines to its end", f.display()),
        None => format!("This adds three lines to the end of {GREETD_PAM}"),
    };
    print!("\nUnlock Rivet Lockbox with the login password? {adds}:\n\n{lines}\n\nAdd them? [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().lock().read_line(&mut answer);
    if !matches!(answer.trim(), "y" | "Y" | "yes" | "Yes") {
        println!("Left {GREETD_PAM} as it was.");
        return;
    }
    let tmp = format!("{GREETD_PAM}.rivet-greeter");
    let mode = std::fs::metadata(from.as_deref().unwrap_or(std::path::Path::new(GREETD_PAM))).map(|m| m.permissions().mode() & 0o7777).unwrap_or(0o644);
    let written = std::fs::write(&tmp, with_lockbox(&pam, helper)).and_then(|_| std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode))).and_then(|_| std::fs::rename(&tmp, GREETD_PAM));
    match written {
        Ok(()) => println!("Added them. The next login unlocks Rivet Lockbox."),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            eprintln!("Couldn't change {GREETD_PAM} ({e}). Add the lines yourself.");
        }
    }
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

    /// A folder or a link under an account's name that the account doesn't own is cleared;
    /// its own folder, and what isn't named for an account, stay.
    #[test]
    fn what_someone_else_left_under_a_name_is_cleared() {
        let uid = unsafe { libc::getuid() };
        let root = std::env::temp_dir().join(format!("rivet-greeter-squat-{}", std::process::id()));
        for d in ["sam", "kim", "notes"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::os::unix::fs::symlink(root.join("notes"), root.join("lee")).unwrap();
        clear_squatted(&root, &format!("sam:x:{uid}:{uid}::/home/sam:/bin/sh\nkim:x:{0}:{0}::/home/kim:/bin/sh\nlee:x:{uid}:{uid}::/home/lee:/bin/sh\n", uid + 1));
        assert!(root.join("sam").is_dir() && root.join("notes").is_dir());
        assert!(!root.join("kim").exists() && std::fs::symlink_metadata(root.join("lee")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// /etc/pam.d's file when there is one; else the distribution's (Fedora's /usr/lib/pam.d),
    /// named so it's copied to /etc/pam.d; nothing when neither is there.
    #[test]
    fn finds_greetds_pam_file_in_etc_or_the_distributions() {
        let root = std::env::temp_dir().join(format!("rivet-greeter-pam-{}", std::process::id()));
        let (etc, usr, other) = (root.join("etc/pam.d/greetd"), root.join("usr/lib/pam.d/greetd"), root.join("usr/etc/pam.d/greetd"));
        std::fs::create_dir_all(usr.parent().unwrap()).unwrap();
        std::fs::create_dir_all(etc.parent().unwrap()).unwrap();
        let vendor = [usr.as_path(), other.as_path()];
        assert_eq!(greetd_pam(&etc, &vendor), None);
        std::fs::write(&usr, "#%PAM-1.0\nauth substack system-auth\n").unwrap();
        assert_eq!(greetd_pam(&etc, &vendor), Some(("#%PAM-1.0\nauth substack system-auth\n".into(), Some(usr.clone()))));
        std::fs::write(&etc, "#%PAM-1.0\nauth include login\n").unwrap();
        assert_eq!(greetd_pam(&etc, &vendor), Some(("#%PAM-1.0\nauth include login\n".into(), None)));
        // One in /etc/pam.d that can't be read is never replaced by a copy.
        std::fs::remove_file(&etc).unwrap();
        std::os::unix::fs::symlink(root.join("nowhere"), &etc).unwrap();
        assert_eq!(greetd_pam(&etc, &vendor), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn lockbox_lines_go_at_the_end_once() {
        let pam = "#%PAM-1.0\nauth       include      login\nsession    include      login";
        assert!(!has_lockbox(pam));
        let out = with_lockbox(pam, "/usr/local/bin/rivet-lockbox");
        assert!(out.starts_with("#%PAM-1.0\nauth       include      login\nsession    include      login\n# Rivet Lockbox"), "{out}");
        assert!(out.ends_with("-password  optional  pam_rivet_lockbox.so helper=/usr/local/bin/rivet-lockbox\n"), "{out}");
        assert_eq!(out.matches("helper=/usr/local/bin/rivet-lockbox").count(), 3);
        assert!(out.contains("-auth      optional  pam_rivet_lockbox.so helper="), "{out}");
        assert!(has_lockbox(&out));
        assert!(!has_lockbox("# -auth optional pam_rivet_lockbox.so\n"), "a comment isn't the line");
    }

    #[test]
    fn finds_the_old_command() {
        assert!(old_command("[default_session]\ncommand = \"cage -s -- rivet-shell greeter\"\n"));
        assert!(old_command("command = \"cage -s -- '/opt/my rivet/rivet-shell' greeter\"\n"));
        assert!(!old_command("# command = \"cage -s -- rivet-shell greeter\"\ncommand = \"cage -s -- rivet-greeter\"\n"));
    }
}
