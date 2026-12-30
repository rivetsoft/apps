//! `rivet-greeter configure`: the changes to the login screen that need root, which Rivet
//! Shell's Settings makes through pkexec. Only accounts that are on the login screen and
//! desktops that are installed can be named, and greetd's settings are checked before they're
//! written, with the file before kept beside them (rivet_lockscreen::greetd_config).

use std::os::unix::fs::PermissionsExt;
use std::process::ExitCode;

use rivet_lockscreen::greetd_config::{self as config, Change, Run};
use rivet_lockscreen::handoff;

use crate::setup;

const USAGE: &str = "\
sudo rivet-greeter configure --use                 Make this greetd's login screen
sudo rivet-greeter configure --auto LOGIN DESKTOP  Sign LOGIN in to DESKTOP without asking
sudo rivet-greeter configure --no-auto             Ask for the password again
sudo rivet-greeter configure --hide LOGIN,LOGIN    Leave accounts off the login screen (none: \"\")
sudo rivet-greeter configure --undo                Put back greetd's settings from before
";

/// A word of a command line as `sh -c` reads it.
fn word(w: &str) -> String {
    setup::quoted(w)
}

/// What greetd runs to sign someone in without the login screen: the desktop's command, with
/// what the login screen would have told greetd about it.
fn automatic(login: &str, desktop: &str, accounts: &[(String, String)], sessions: &[handoff::Session]) -> Result<Run, String> {
    if !accounts.iter().any(|(l, _)| l == login) {
        return Err(format!("{login} isn't an account on the login screen"));
    }
    let Some(session) = sessions.iter().find(|s| s.exec == desktop) else { return Err(format!("{desktop} isn't an installed desktop")) };
    let (command, env) = handoff::launch(&session.command());
    let words: Vec<String> = std::iter::once("env".to_string()).chain(env.iter().chain(&command).map(|w| word(w))).collect();
    Ok(Run { command: words.join(" "), user: login.to_string() })
}

/// The command greetd shows this greeter with, by the compositor there is.
fn greeter_command(me: &str, has: impl Fn(&str) -> bool) -> Result<String, String> {
    if has("cage") {
        Ok(format!("cage -s -- {me}"))
    } else if has("softcore") {
        Ok(format!("softcore --greeter {me}"))
    } else {
        Err("Install cage to show the login screen in".into())
    }
}

fn has_program(name: &str) -> bool {
    if name.contains('/') {
        return std::path::Path::new(name).is_file();
    }
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

/// Where greetd looks for a PAM service.
fn has_pam(name: &str) -> bool {
    ["/etc/pam.d", "/usr/lib/pam.d"].iter().any(|d| std::path::Path::new(&format!("{d}/{name}")).exists())
}

fn has_user(name: &str) -> bool {
    std::fs::read_to_string("/etc/passwd").is_ok_and(|t| t.lines().any(|l| l.split(':').next() == Some(name)))
}

fn save(change: Change) -> Result<(), String> {
    let path = config::path();
    let before = std::fs::read_to_string(&path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    let after = config::apply(&before, &change)?;
    if after == before {
        return Ok(());
    }
    config::check(&after, has_user, has_program, has_pam)?;
    config::write(&path, &after)
}

fn undo() -> Result<(), String> {
    let path = config::path();
    let backup = config::backup_path(&path);
    let before = std::fs::read_to_string(&backup).map_err(|e| format!("There's nothing to put back ({e})"))?;
    config::check(&before, has_user, has_program, has_pam)?;
    config::write(&path, &before)
}

/// Leave `logins` off the login screen: root's own file in the shared folder.
fn hide(logins: &str, accounts: &[(String, String)]) -> Result<(), String> {
    let root = handoff::dir();
    let file = root.join(handoff::HIDDEN);
    let hidden: Vec<&str> = logins.split(',').filter(|l| !l.is_empty()).collect();
    if let Some(l) = hidden.iter().find(|l| !accounts.iter().any(|(a, _)| a == *l)) {
        return Err(format!("{l} isn't an account on the login screen"));
    }
    if !accounts.is_empty() && accounts.iter().all(|(a, _)| hidden.contains(&a.as_str())) {
        return Err("Someone has to stay on the login screen".into());
    }
    let said = |e: std::io::Error| format!("Couldn't write {}: {e}", file.display());
    // A new file of root's own moves in over whatever is there.
    let tmp = root.join(format!(".hidden.{}", std::process::id()));
    let mut f = std::fs::File::options().write(true).create_new(true).open(&tmp).map_err(said)?;
    std::io::Write::write_all(&mut f, hidden.join("\n").as_bytes()).map_err(said)?;
    f.set_permissions(std::fs::Permissions::from_mode(0o644)).map_err(said)?;
    std::fs::rename(&tmp, &file).map_err(said)
}

pub fn run(args: &[String]) -> ExitCode {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["--use"] => greeter_command(&setup::command_name(), has_program).and_then(|c| save(Change::Greeter(c))),
        ["--auto", login, desktop] => automatic(login, desktop, &handoff::accounts(), &handoff::sessions()).and_then(|r| save(Change::Automatic(r))),
        ["--no-auto"] => save(Change::NoAutomatic),
        ["--hide", logins] => hide(logins, &handoff::accounts()),
        ["--undo"] => undo(),
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_listed_account_and_an_installed_desktop_are_signed_in() {
        let accounts = [("sam".to_string(), "Sam".to_string())];
        let sessions = [handoff::Session { name: "A".into(), desktops: vec!["a".into()], exec: "a-session --x".into(), x11: false }];
        let run = automatic("sam", "a-session --x", &accounts, &sessions).unwrap();
        assert!(run.command.starts_with("env ") && run.command.ends_with(" a-session --x") && run.user == "sam", "{run:?}");
        assert!(automatic("root", "a-session --x", &accounts, &sessions).is_err());
        assert!(automatic("sam", "rm -rf /", &accounts, &sessions).is_err());
    }

    #[test]
    fn the_compositor_there_is_shows_the_greeter() {
        assert_eq!(greeter_command("rivet-greeter", |p| p == "cage").unwrap(), "cage -s -- rivet-greeter");
        assert_eq!(greeter_command("rivet-greeter", |p| p == "softcore").unwrap(), "softcore --greeter rivet-greeter");
        assert!(greeter_command("rivet-greeter", |_| false).is_err());
    }
}
