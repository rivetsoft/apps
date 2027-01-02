//! `rivet-tui system-update`: the system's own updates, on Rivet Manager's engine
//! (`rivet_install::system`). On Rivet Mixtape it updates pacman's packages and Flatpak's apps;
//! elsewhere it names the updater the system has, until `rivet-tui system-update on`.

use std::io::Write;
use std::process::ExitCode;

use rivet_install::system::{self, Ask, Env, Platform, Step};
use serde_json::json;

use crate::{Opts, fail, print_json};

fn system_key(p: &Platform) -> &'static str {
    match p.system {
        system::System::Mixtape => "mixtape",
        system::System::Arch => "arch",
        system::System::Linux => "linux",
        system::System::Image => "image",
        system::System::Live => "live",
        system::System::FreeBsd => "freebsd",
    }
}

/// Why nothing can update the system from here, in a sentence.
fn no_backend(p: &Platform) -> String {
    match (p.system, &p.other) {
        (system::System::Image, _) => "This system updates as a whole image, so rivet-tui leaves updates to it.".into(),
        (system::System::Live, _) => "A live session isn't updated. System updates start once it's installed.".into(),
        (system::System::FreeBsd, _) => "pkg isn't installed, so there's nothing to update through.".into(),
        (_, Some(u)) => format!("System updates here are {}'s job, and there's no PackageKit for rivet-tui to go through.", u.name),
        (_, None) => "There's no PackageKit here for rivet-tui to update the system through.".into(),
    }
}

/// The updates as lines: "name  old → new  source  size".
fn print_changes(found: &system::Check) {
    let wide = found.changes.iter().map(|c| c.name.chars().count()).max().unwrap_or(0).min(40);
    for c in &found.changes {
        let version = match &c.from {
            Some(from) => format!("{from} → {}", c.to),
            None => c.to.clone(),
        };
        let size = c.size.map(|s| format!("  {}", rivet_xdg::text::human_size(s))).unwrap_or_default();
        println!("  {:<wide$}  {version}  ({}){size}", c.name, c.source);
    }
}

pub fn cli(o: &Opts) -> ExitCode {
    let env = Env::here();
    let p = system::platform(&env);
    match o.words.first().map(String::as_str) {
        Some("on") => {
            if p.backend.is_none() {
                return fail(no_backend(&p));
            }
            return match system::set_enabled(true) {
                Ok(()) => {
                    println!("rivet-tui and Rivet Manager update the system from now on, through {}.", p.backend.map(|b| b.name()).unwrap_or_default());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("couldn't save the setting: {e}")),
            };
        }
        Some("off") => {
            return match system::set_enabled(false) {
                Ok(()) => {
                    println!("rivet-tui and Rivet Manager leave the system's updates alone from now on.");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("couldn't save the setting: {e}")),
            };
        }
        Some(other) => return fail(format!("system-update takes on, off, --check or --yes, not {other}")),
        None => {}
    }
    let about = json!({"system": system_key(&p), "name": p.name, "enabled": system::enabled(&p), "through": p.backend.map(|b| b.name()), "flatpak": p.flatpak, "other_updater": p.other.as_ref().map(|u| u.name)});
    if !system::enabled(&p) {
        if o.json {
            print_json(&about);
            return ExitCode::SUCCESS;
        }
        match (&p.other, p.backend) {
            (_, None) => println!("{}", no_backend(&p)),
            (Some(u), Some(b)) => println!("System updates here are {}'s job. To update through {} with rivet-tui and Rivet Manager instead, run: rivet-tui system-update on", u.name, b.name()),
            (None, Some(b)) => println!("rivet-tui leaves the system's updates alone here. To update through {} with rivet-tui and Rivet Manager, run: rivet-tui system-update on", b.name()),
        }
        return ExitCode::SUCCESS;
    }
    if !o.json {
        eprintln!("Looking for system updates…");
    }
    let found = match system::check(&env, &p) {
        Ok(f) => f,
        Err(e) => return fail(format!("couldn't look for system updates: {e}")),
    };
    if o.check {
        if o.json {
            let mut v = about;
            if let (Some(a), Some(c)) = (v.as_object_mut(), found.json().as_object()) {
                a.extend(c.clone());
            }
            print_json(&v);
        } else {
            print_changes(&found);
            println!("{}", found.summary());
            notes(&found);
        }
        return if found.changes.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(2) };
    }
    if found.changes.is_empty() {
        println!("{}", found.summary());
        return ExitCode::SUCCESS;
    }
    print_changes(&found);
    println!("{}", found.summary());
    notes(&found);
    // SAFETY: isatty only looks at the descriptor.
    let terminal = unsafe { libc::isatty(0) == 1 };
    if !o.yes {
        if !terminal {
            return fail("say --yes to update without being asked");
        }
        print!("Update the system? [Y/n] ");
        let _ = std::io::stdout().flush();
        let mut answer = String::new();
        let _ = std::io::stdin().read_line(&mut answer);
        if !matches!(answer.trim().to_lowercase().as_str(), "" | "y" | "yes") {
            println!("Nothing was updated.");
            return ExitCode::SUCCESS;
        }
    }
    let out = system::update(&env, &p, &found, Ask::here(), &|s| match s {
        Step::Line(l) => println!("  {l}"),
        s => println!("{}", s.label()),
    });
    match out {
        Ok(out) => {
            println!("The system is updated.");
            for note in [out.flatpak_note(), out.pacnew_note(), out.reboot.map(|r| r.now().to_string())].into_iter().flatten() {
                println!("{note}");
            }
            if out.flatpak_error.is_some() { ExitCode::FAILURE } else { ExitCode::SUCCESS }
        }
        Err(e) => fail(e.text()),
    }
}

/// What to know before updating: a restart, snapshots to go back to.
fn notes(found: &system::Check) {
    if let Some(e) = &found.flatpak_error {
        eprintln!("rivet-tui: couldn't look for Flatpak updates: {e}");
    }
    if let Some(r) = found.reboot {
        println!("{}", r.ahead());
    }
    if let Some(s) = &found.snapshots {
        println!("{}", rivet_install::system::snapshots_note(s));
    }
}
