//! rivetctl: installs, updates, removes and builds the Rivet apps from the terminal. Run bare,
//! it opens a full-screen list; with a command it does one thing and ends, for scripts; and
//! `rivetctl mcp` lets an AI assistant do the same through the Model Context Protocol. It runs
//! on rivet-install, Rivet Manager's engine, so both read and change the same things.

mod apps;
mod doctor;
mod mcp;
mod plugins;
mod system;
mod tui;

use std::process::ExitCode;

use rivet_install::build;
use rivet_install::install::Stage;
use serde_json::{Value, json};

use apps::{Done, World};

const HELP: &str = "rivetctl: install, update and build Rivetsoft's apps from the terminal

Usage:
  rivetctl                          The apps in a full-screen list, to install, update, remove
                                    and move between channels
  rivetctl list                     Every app, with what's installed and what each channel offers
  rivetctl install APP... [--channel stable|alpha|edge]
                                    Install apps, or update them; --channel gives them that
                                    channel from now on. APP@VERSION installs that version
  rivetctl update [APP...|--all]    Install updates: these apps', or every app's, except the
                                    ones kept at a version
  rivetctl pin APP [VERSION]        Keep an app at the version it has, or at VERSION (installed
                                    first): its updates are listed but never installed
  rivetctl unpin APP                Let a kept app update again
  rivetctl remove APP...            Remove apps (their settings and files stay)
  rivetctl channel [APP [CHANNEL]]  Show the channels, or set a per-app channel:
                                    stable, alpha, edge, or default to follow Rivet Manager's again
  rivetctl build APP[@REF]          Build an app from source at a branch, tag or commit (main
                                    when there's none) and install it
  rivetctl doctor                   What the installed apps do without here, and how to
                                    install it, and where the catalog of apps came from
  rivetctl catalog [refresh]        Where the catalog of apps came from, or fetch it now
  rivetctl plugin [COMMAND]         Plugins for Rivet Notes, Edit and Files: list, available,
                                    install, update, remove, on and off (rivetctl plugin help)
  rivetctl system-update [--check] [--yes]
                                    Update the system itself (pacman and Flatpak on Rivet
                                    Mixtape); --check only lists what would change. Elsewhere
                                    it names your system's updater until: system-update on
  rivetctl mcp                      Serve the Model Context Protocol on standard input and
                                    output, for AI assistants
  rivetctl -h, --help               This help
  rivetctl -V, --version            The version

Options:
  --json     Print JSON instead (list, install, update, remove, pin, unpin, channel, doctor,
             catalog, system-update --check)
  --held     Include the apps held back from release

Apps go in ~/.local/bin and your app launcher, for you alone, from
https://github.com/rivetsoft/apps/releases. Installing Softcore, the compositor, also adds it
to the login screen, which sudo asks your password for. Rivet Manager sees everything rivetctl does.";

pub fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("rivetctl: {msg}");
    ExitCode::FAILURE
}

fn stderr_is_terminal() -> bool {
    // SAFETY: isatty only looks at the descriptor.
    unsafe { libc::isatty(2) == 1 }
}

/// Progress on one line of the terminal, written over as it changes.
fn progress(title: &str) -> impl Fn(Stage) + '_ {
    let live = stderr_is_terminal();
    move |s: Stage| {
        if live && s == Stage::Listing {
            // On a line of its own: sudo asks for the password right after it.
            eprintln!("\r\x1b[K{title}: {}", s.label());
        } else if live && !s.finished() {
            eprint!("\r\x1b[K{title}: {}", s.label());
        }
    }
}

fn clear_progress() {
    if stderr_is_terminal() {
        eprint!("\r\x1b[K");
    }
}

pub struct Opts {
    pub json: bool,
    pub held: bool,
    pub all: bool,
    /// system-update: only look.
    pub check: bool,
    /// system-update: don't ask first.
    pub yes: bool,
    pub channel: Option<String>,
    pub words: Vec<String>,
}

fn parse(args: Vec<String>) -> Result<Opts, String> {
    let mut o = Opts {
        json: false,
        held: false,
        all: false,
        check: false,
        yes: false,
        channel: None,
        words: Vec::new(),
    };
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => o.json = true,
            "--held" => o.held = true,
            "--all" => o.all = true,
            "--check" => o.check = true,
            "--yes" | "-y" => o.yes = true,
            "--help" | "--version" => {}
            "--channel" => {
                o.channel = Some(
                    it.next()
                        .ok_or("--channel needs one of stable, alpha or edge")?,
                )
            }
            s if s.starts_with("--channel=") => {
                o.channel = Some(s["--channel=".len()..].to_string())
            }
            s if s.starts_with('-') && s.len() > 1 && !matches!(s, "-h" | "-V") => {
                return Err(format!("unknown option {s} (see rivetctl --help)"));
            }
            _ => o.words.push(a),
        }
    }
    Ok(o)
}

pub fn print_json(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

fn cli_list(o: &Opts) -> ExitCode {
    let w = World::load(o.held);
    if let Some(e) = &w.offline {
        eprintln!("rivetctl: {e} (showing the releases from the last check)");
    }
    if let Some(note) = rivet_install::feed::update_note() {
        eprintln!("rivetctl: {note}: rivetctl update rivetctl");
    }
    if o.json {
        print_json(&Value::Array(
            apps::ordered(&w.rows)
                .iter()
                .map(|r| apps::row_json(&w, r))
                .collect(),
        ));
        return ExitCode::SUCCESS;
    }
    let mut group = "";
    println!(
        "{:<10} {:<16} {:<15} {:<5} {:<10} {:<10} {:<15} channel",
        "app", "", "installed", "kept", "stable", "alpha", "edge"
    );
    for r in apps::ordered(&w.rows) {
        let cat = apps::category(&r.entry);
        if cat != group {
            println!("\n{cat}");
            group = cat;
        }
        let have = match &r.installed {
            Some(i) if i.ours => apps::short(i.version.as_ref()),
            Some(i) => format!(
                "{} ({})",
                apps::short(i.version.as_ref()),
                if i.running == rivet_install::local::Running::No {
                    apps::source(i.source())
                } else {
                    "running"
                }
            ),
            None => "-".into(),
        };
        let [s, a, e] = w.offered(&r.entry);
        let mut mark = match (r.update(), r.pinned.is_some()) {
            _ if r.needs_client().is_some() => format!("  {}", r.needs_client().unwrap_or_default()),
            (Some((_, v)), _) => format!("  update: {}{}", v.short(), r.withdrawn_note().map(|n| format!(" ({n})")).unwrap_or_default()),
            (None, true) => r
                .available()
                .map(|(_, v)| format!("  update waiting: {} (kept)", v.short()))
                .unwrap_or_default(),
            (None, false) => r
                .newer_elsewhere()
                .zip(r.installed.as_ref())
                .map(|((_, v), i)| {
                    let how = match i.source() {
                        rivet_install::local::Source::Package => "update it with your system's packages".to_string(),
                        rivet_install::local::Source::Flatpak => "update it with Flatpak".to_string(),
                        rivet_install::local::Source::Elsewhere => format!("yours is {}", i.origin()),
                    };
                    format!("  {} is out: {how}", v.short())
                })
                .unwrap_or_default(),
        };
        if r.shadows_package() {
            mark = format!("  your system's packages have it too: rivetctl remove {} uses theirs", r.entry.id);
        } else if let (Some((_, v)), Some(_)) = (r.install_copy(), &r.packaged) {
            mark = format!("  {} is out on {}: rivetctl install {} puts it in front of the package", v.short(), r.channel.name(), r.entry.id);
        }
        if let Some(note) = r.interrupted_note() {
            mark = format!("  {note}");
        }
        if r.installed.is_some() && r.session.is_some_and(|s| !s.shown()) {
            mark.push_str("  not on the login screen yet");
        }
        if r.installed.is_some() && r.session == Some(rivet_install::session::Status::Bypassed) {
            mark.push_str("  the login screen starts another copy");
        }
        let channel = if r.own_channel {
            format!("{} (per-app channel)", r.channel.name())
        } else {
            r.channel.name().to_string()
        };
        println!(
            "{:<10} {:<16} {:<15} {:<5} {:<10} {:<10} {:<15} {channel}{mark}",
            r.entry.id,
            r.entry.title,
            have,
            if r.pinned.is_some() { "yes" } else { "-" },
            apps::short(s.as_ref()),
            apps::short(a.as_ref()),
            apps::short(e.as_ref()),
        );
    }
    ExitCode::SUCCESS
}

/// Install or update each app named, or every update when `names` is empty and `all`.
fn cli_install(o: &Opts, update_only: bool) -> ExitCode {
    // An app built from source puts back what was there when the terminal stops rivetctl.
    build::cancel_on_signals(&apps::stop());
    if !update_only && o.words.is_empty() {
        return fail("install which app? (see rivetctl list)");
    }
    let mut w = World::load(o.held);
    if let Some(e) = &w.offline {
        eprintln!("rivetctl: {e} (using the releases from the last check)");
    }
    if let Some(c) = &o.channel {
        if rivet_install::channel::Channel::parse(c).is_none() {
            return fail(format!("{c} isn't a channel: use stable, alpha or edge"));
        }
        for n in &o.words {
            let n = n.split('@').next().unwrap_or(n);
            match w.find(n, o.held).and_then(|r| apps::set_channel(r, c)) {
                Ok(_) => {}
                Err(e) => return fail(e),
            }
        }
        w = World::from(w.releases, w.offline, o.held);
    }
    let todo: Vec<(&rivet_install::state::Row, Option<&str>)> = if o.words.is_empty() {
        rivet_install::state::updates(&w.rows)
            .into_iter()
            .map(|r| (r, None))
            .collect()
    } else {
        let mut out = Vec::new();
        for spec in &o.words {
            let (n, version) = match spec.split_once('@') {
                Some((n, v)) if !update_only && !v.is_empty() => (n, Some(v)),
                _ => (spec.as_str(), None),
            };
            match w.find(n, o.held) {
                Ok(r) if update_only && r.installed.is_none() => {
                    return fail(format!(
                        "{} isn't installed; rivetctl install {} installs it",
                        r.entry.title, r.entry.id
                    ));
                }
                Ok(r) => out.push((r, version)),
                Err(e) => return fail(e),
            }
        }
        out
    };
    if todo.is_empty() && !o.json {
        println!("{}", apps::up_to_date(&w.rows));
        return ExitCode::SUCCESS;
    }
    let mut failed = false;
    let mut report = Vec::new();
    for (r, version) in todo {
        let result = match version {
            Some(v) => apps::install_version(&w, r, v, &progress(&r.entry.title)),
            None => apps::install(r, &progress(&r.entry.title)),
        };
        clear_progress();
        match &result {
            Ok(Done::Installed(v)) if !o.json && version.is_some() && r.pinned.is_none() => {
                println!(
                    "Installed {} {}. The next update replaces it; rivetctl pin {} keeps this version.",
                    r.entry.title,
                    v.label(),
                    r.entry.id
                )
            }
            Ok(Done::Installed(v)) if !o.json => {
                println!("Installed {} {}.", r.entry.title, v.label())
            }
            Ok(Done::Already(v)) if !o.json => {
                println!("{} {} is already installed.", r.entry.title, v.label())
            }
            Ok(Done::Kept(v)) if !o.json => {
                println!(
                    "{} is kept at {}; rivetctl unpin {} lets it update.",
                    r.entry.title,
                    v.label(),
                    r.entry.id
                )
            }
            Err(e) if !o.json && e.contains("won't show at login") => {
                eprintln!(
                    "rivetctl: {e}. rivetctl install {} tries again.",
                    r.entry.id
                )
            }
            Err(e) if !o.json => eprintln!("{}: {e}", r.entry.title),
            _ => {}
        }
        failed |= result.is_err();
        report.push(match result {
            Ok(Done::Installed(v)) => {
                json!({ "app": r.entry.id, "ok": true, "installed": v.to_string() })
            }
            Ok(Done::Already(v)) => {
                json!({ "app": r.entry.id, "ok": true, "already": v.to_string() })
            }
            Ok(Done::Kept(v)) => {
                json!({ "app": r.entry.id, "ok": true, "kept": v.to_string() })
            }
            Err(e) => json!({ "app": r.entry.id, "ok": false, "error": e }),
        });
    }
    if o.json {
        print_json(&Value::Array(report));
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn cli_remove(o: &Opts) -> ExitCode {
    if o.words.is_empty() {
        return fail("remove which app? (see rivetctl list)");
    }
    let w = World::cached(o.held);
    let mut failed = false;
    let mut report = Vec::new();
    for n in &o.words {
        let result = w
            .find(n, o.held)
            .and_then(|r| apps::remove(r).map(|()| r.entry.title.clone()));
        match &result {
            Ok(t) if !o.json => println!("Removed {t}."),
            Err(e) if !o.json => eprintln!("rivetctl: {e}"),
            _ => {}
        }
        failed |= result.is_err();
        report.push(match result {
            Ok(_) => json!({ "app": n, "ok": true }),
            Err(e) => json!({ "app": n, "ok": false, "error": e }),
        });
    }
    if o.json {
        print_json(&Value::Array(report));
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn cli_channel(o: &Opts) -> ExitCode {
    let default = rivet_install::channel::default();
    match o.words.as_slice() {
        [] => {
            let own = rivet_install::channel::own();
            if o.json {
                print_json(
                    &json!({ "default": default.name(), "apps": own.iter().map(|(k, v)| (k.clone(), json!(v.name()))).collect::<serde_json::Map<_, _>>() }),
                );
                return ExitCode::SUCCESS;
            }
            println!(
                "Every app follows {} (Rivet Manager's channel).",
                default.name()
            );
            let mut own: Vec<_> = own.into_iter().collect();
            own.sort_by(|a, b| a.0.cmp(&b.0));
            let known = rivet_install::catalog::known();
            for (id, c) in own {
                let title = known
                    .iter()
                    .find(|e| e.id == id)
                    .map_or(id.as_str(), |e| e.title.as_str());
                println!("{title} follows {} instead.", c.name());
            }
            ExitCode::SUCCESS
        }
        [app] => {
            let w = World::cached(o.held);
            match w.find(app, o.held) {
                Ok(r) if o.json => {
                    print_json(
                        &json!({ "app": r.entry.id, "channel": r.channel.name(), "own_channel": r.own_channel }),
                    );
                    ExitCode::SUCCESS
                }
                Ok(r) => {
                    let whose = if r.own_channel {
                        "per-app channel"
                    } else {
                        "Rivet Manager's"
                    };
                    println!("{} follows {} ({whose}).", r.entry.title, r.channel.name());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        [app, c] => {
            let w = World::cached(o.held);
            let r = match w.find(app, o.held) {
                Ok(r) => r,
                Err(e) => return fail(e),
            };
            let set = match apps::set_channel(r, c) {
                Ok(s) => s,
                Err(e) => return fail(e),
            };
            let w = World::from(w.releases, None, o.held);
            let Ok(r) = w.find(app, o.held) else {
                return ExitCode::SUCCESS;
            };
            let update = r.update().map(|(_, v)| v.label());
            if o.json {
                print_json(
                    &json!({ "app": r.entry.id, "channel": r.channel.name(), "own_channel": set.is_some(), "update": update }),
                );
                return ExitCode::SUCCESS;
            }
            match set {
                Some(c) => println!("{} follows {} now.", r.entry.title, c.name()),
                None => println!(
                    "{} follows Rivet Manager's channel ({}) again.",
                    r.entry.title,
                    r.channel.name()
                ),
            }
            if let Some(v) = update {
                println!("Run rivetctl update {} to install {v}.", r.entry.id);
            } else if r.installed.is_none() && r.latest.is_some() {
                println!("Run rivetctl install {} to install it.", r.entry.id);
            }
            ExitCode::SUCCESS
        }
        _ => {
            fail("which app, and which channel? rivetctl channel [APP [stable|alpha|edge|default]]")
        }
    }
}

fn cli_pin(o: &Opts) -> ExitCode {
    // An app built from source puts back what was there when the terminal stops rivetctl.
    build::cancel_on_signals(&apps::stop());
    let (name, version) = match o.words.as_slice() {
        [app] => (app, None),
        [app, v] => (app, Some(v.as_str())),
        _ => return fail("keep which app? rivetctl pin APP [VERSION]"),
    };
    let w = if version.is_some() {
        World::load(o.held)
    } else {
        World::cached(o.held)
    };
    let r = match w.find(name, o.held) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let result = apps::pin_app(&w, r, version, &progress(&r.entry.title));
    clear_progress();
    let v = match result {
        Ok(v) => v,
        Err(e) if o.json => {
            print_json(&json!({ "app": r.entry.id, "ok": false, "error": e }));
            return ExitCode::FAILURE;
        }
        Err(e) => return fail(e),
    };
    let waiting = catalog_offer(&w, r).filter(|l| *l > v);
    if o.json {
        print_json(
            &json!({ "app": r.entry.id, "ok": true, "pinned": v.to_string(), "update_waiting": waiting.map(|l| l.to_string()) }),
        );
        return ExitCode::SUCCESS;
    }
    match waiting {
        Some(l) => println!(
            "{} stays at {}; {} waits until rivetctl unpin {}.",
            r.entry.title,
            v.label(),
            l.label(),
            r.entry.id
        ),
        None => println!(
            "{} stays at {} until rivetctl unpin {}.",
            r.entry.title,
            v.label(),
            r.entry.id
        ),
    }
    ExitCode::SUCCESS
}

/// What the app's channel offers now.
fn catalog_offer(
    w: &World,
    r: &rivet_install::state::Row,
) -> Option<rivet_install::releases::Version> {
    rivet_install::catalog::latest(&r.entry, &w.releases, r.channel).map(|(_, v)| v)
}

fn cli_unpin(o: &Opts) -> ExitCode {
    let [name] = o.words.as_slice() else {
        return fail("let which app update? rivetctl unpin APP");
    };
    let w = World::cached(o.held);
    let r = match w.find(name, o.held) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    if let Err(e) = apps::unpin_app(r) {
        if o.json {
            print_json(&json!({ "app": r.entry.id, "ok": false, "error": e }));
            return ExitCode::FAILURE;
        }
        return fail(e);
    }
    let update = r.available().map(|(_, v)| v.clone());
    if o.json {
        print_json(
            &json!({ "app": r.entry.id, "ok": true, "update": update.map(|v| v.to_string()) }),
        );
        return ExitCode::SUCCESS;
    }
    match update {
        Some(v) => println!(
            "{} updates again. Run rivetctl update {} to install {}.",
            r.entry.title,
            r.entry.id,
            v.label()
        ),
        None => println!("{} updates again.", r.entry.title),
    }
    ExitCode::SUCCESS
}

fn cli_build(o: &Opts) -> ExitCode {
    let [spec] = o.words.as_slice() else {
        return fail("build which app? rivetctl build APP[@BRANCH, TAG or COMMIT]");
    };
    let (name, reference) = build::split(spec);
    let w = World::cached(o.held);
    let r = match w.find(name, o.held) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    match build::build(&r.entry, reference, None, None) {
        Ok((v, commit)) => {
            println!(
                "Installed {} {v}, built from {reference} ({}).",
                r.entry.title,
                commit.get(..7).unwrap_or(&commit)
            );
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}

fn cli_doctor(o: &Opts) -> ExitCode {
    let w = World::cached(true);
    let report = doctor::run(&w.rows);
    let origin = rivet_install::feed::origin();
    if o.json {
        let mut v = doctor::json(&report);
        v["catalog"] = catalog_json(&origin);
        print_json(&v);
    } else {
        print!("{}", doctor::text(&report));
        print!("{}", catalog_text(&origin));
    }
    if doctor::failed(&report) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn catalog_json(o: &rivet_install::feed::Origin) -> Value {
    json!({
        "source": if o.fetched { "fetched" } else { "built-in" },
        "url": o.url,
        "generated": o.generated,
        "commit": o.commit,
        "fetched_at": o.fetched_at,
        "checked_at": o.checked_at,
        "signed": o.signed,
        "apps": o.apps,
        "error": o.error,
        "update_needed": o.needs.is_some(),
    })
}

/// Where the catalog came from, for the terminal.
fn catalog_text(o: &rivet_install::feed::Origin) -> String {
    let mut s = format!("Catalog: {}
", o.summary());
    if let Some(e) = &o.error {
        s += &format!("  The last check didn't bring a new one: {e}
");
    }
    if o.needs.is_some() {
        s += "  Update rivetctl to see the latest apps: rivetctl update rivetctl\n";
    }
    s
}

/// `rivetctl catalog`: where the catalog came from; `refresh` fetches it now.
fn cli_catalog(o: &Opts) -> ExitCode {
    let outcome = match o.words.as_slice() {
        [] => None,
        [w] if w == "refresh" => Some(rivet_install::feed::refresh(true)),
        _ => return fail("rivetctl catalog [refresh]"),
    };
    let origin = rivet_install::feed::origin();
    let said = outcome.as_ref().map(|r| match r {
        Ok(rivet_install::feed::Outcome::Updated) => "Fetched a new catalog.".to_string(),
        Ok(rivet_install::feed::Outcome::Unchanged | rivet_install::feed::Outcome::Recent) => "The catalog hasn't changed.".to_string(),
        Ok(rivet_install::feed::Outcome::NeedsClient(_)) => "A newer catalog is out. Update rivetctl to see the latest apps: rivetctl update rivetctl".to_string(),
        Err(e) => format!("Couldn't fetch the catalog: {e}"),
    });
    if o.json {
        let mut v = catalog_json(&origin);
        if let Some(s) = &said {
            v["result"] = json!(s);
        }
        print_json(&v);
    } else {
        if let Some(s) = &said {
            println!("{s}");
        }
        print!("{}", catalog_text(&origin));
    }
    if matches!(outcome, Some(Err(_))) { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

fn main() -> ExitCode {
    rivet_install::set_host(rivet_install::Host {
        title: "rivetctl",
        version: env!("CARGO_PKG_VERSION"),
        app: "rivetctl",
    });
    // Rivet Welcome's folders, from before it was Rivet Manager, move once (checks leave them).
    if std::env::var_os("RIVET_WELCOME_INSTALLED").is_none() {
        rivet_install::paths::migrate();
    }
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().filter(|a| !a.starts_with("--")).cloned();
    if command.is_some() {
        args.remove(0);
    }
    let o = match parse(args) {
        Ok(o) => o,
        Err(e) => return fail(e),
    };
    match command.as_deref() {
        Some("-h" | "help") => println!("{HELP}"),
        Some("-V" | "version") => println!("rivetctl {}", env!("CARGO_PKG_VERSION")),
        Some("list" | "ls") => return cli_list(&o),
        Some("install") => return cli_install(&o, false),
        Some("update" | "upgrade") => {
            let o = if o.all {
                Opts {
                    words: Vec::new(),
                    ..o
                }
            } else {
                o
            };
            return cli_install(&o, true);
        }
        Some("remove" | "uninstall") => return cli_remove(&o),
        Some("channel") => return cli_channel(&o),
        Some("pin" | "keep") => return cli_pin(&o),
        Some("unpin" | "unkeep") => return cli_unpin(&o),
        Some("build") => return cli_build(&o),
        Some("doctor") => return cli_doctor(&o),
        Some("catalog") => return cli_catalog(&o),
        Some("system-update" | "system-upgrade") => return system::cli(&o),
        Some("mcp") => return mcp::serve(),
        Some("plugin" | "plugins") => return plugins::cli(&o),
        Some(other) => return fail(format!("unknown command {other} (see rivetctl --help)")),
        None if std::env::args().any(|a| a == "--help") => println!("{HELP}"),
        None if std::env::args().any(|a| a == "--version") => {
            println!("rivetctl {}", env!("CARGO_PKG_VERSION"))
        }
        None => return tui::run(o.held),
    }
    ExitCode::SUCCESS
}
