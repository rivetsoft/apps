use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::forward;
use crate::project::{AppKind, Channel, Mode, Platform, Project, Workspace};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn workspace() -> Workspace {
    Workspace::load(&root()).expect("rivet.toml and every app's metadata load")
}

fn sh(script: &str) -> String {
    let out = Command::new("sh").arg("-c").arg(script).current_dir(root()).output().expect("sh runs");
    assert!(out.status.success(), "{script}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// Every folder in apps/ is an app with [package.metadata.rivet], and none has a problem.
#[test]
fn every_app_has_a_manifest() {
    let ws = workspace();
    assert_eq!(ws.mode, Mode::Workspace);
    let dirs: Vec<String> = std::fs::read_dir(root().join("apps")).unwrap().flatten().filter(|e| e.path().join("Cargo.toml").is_file()).map(|e| format!("apps/{}", e.file_name().to_string_lossy())).collect();
    for d in &dirs {
        assert!(ws.projects.iter().any(|p| &p.rel == d), "{d}/Cargo.toml has no [package.metadata.rivet] (docs/cli.md)");
    }
    // Rivet Icons and Rivet Cursors are released from their crates' folders.
    let crates = ["crates/rivet-icons", "crates/rivet-cursor"];
    for d in crates {
        assert!(ws.projects.iter().any(|p| p.rel == d), "{d} has no [package.metadata.rivet]");
    }
    assert_eq!(ws.projects.len(), dirs.len() + crates.len());
    let problems = ws.problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The release scripts' table (utilities/lib/apps.sh) says what each app's metadata says, until the
/// scripts read the metadata themselves.
#[test]
fn manifests_match_the_release_scripts() {
    let ws = workspace();
    let all: Vec<String> = sh(". utilities/lib/apps.sh; echo $ALL_APPS").split_whitespace().map(String::from).collect();
    let released: Vec<&Project> = ws.projects.iter().filter(|p| p.meta.release.channel != Channel::Unreleased).collect();
    for p in &released {
        assert!(all.contains(&p.meta.id), "{} is in no release list: add it to ALL_APPS in utilities/lib/apps.sh, or make its channel unreleased", p.meta.id);
    }
    for id in &all {
        let p = ws.app(Some(id)).unwrap_or_else(|e| panic!("{id} from ALL_APPS: {e}"));
        let prints: Vec<String> = p.shell_vars().iter().map(|(k, _)| format!("printf '%s=%s\\n' {k} \"${k}\"")).collect();
        let script = format!(". utilities/lib/apps.sh; app_select {id}; {}", prints.join("; "));
        let theirs: BTreeMap<String, String> = sh(&script).lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
        for (k, ours) in p.shell_vars() {
            // Softcore's archive carries its session file, not the softcore.desktop apps.sh names.
            if k == "DESKTOP" && p.meta.kind == AppKind::Compositor {
                continue;
            }
            assert_eq!(theirs.get(k).map(String::as_str), Some(ours.as_str()), "{id}: {k} in apps.sh and in {}/Cargo.toml", p.rel);
        }
        for a in &p.meta.aliases {
            assert_eq!(sh(&format!(". utilities/lib/apps.sh; app_select {a}; echo $APP_ID")).trim(), id, "alias {a}");
        }
    }
}

/// Every command utilities/rivet-dev has is a rivet-build command, and rivet-build passes on no other.
#[test]
fn every_rivet_dev_command_is_a_rivet_command() {
    let text = std::fs::read_to_string(root().join("utilities/rivet-dev")).unwrap();
    let mut theirs = Vec::new();
    for l in text.lines() {
        let Some(rest) = l.strip_prefix("    ") else { continue };
        let Some((label, _)) = rest.split_once(')') else { continue };
        if label.is_empty() || !label.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '|') {
            continue;
        }
        theirs.extend(label.split('|').filter(|c| !c.starts_with('-')).map(String::from));
    }
    assert!(theirs.len() > 30, "read rivet-dev's commands: {theirs:?}");
    for c in &theirs {
        // rivet-build release is its own command, with rivet-dev's release as its build step.
        assert!(c == "help" || c == "release" || forward::known(c), "rivet-dev {c} has no rivet-build command: add it to forward::COMMANDS");
    }
    for (c, _) in forward::COMMANDS {
        assert!(theirs.iter().any(|t| t == c), "rivet-build passes {c} on, but rivet-dev has no such command");
    }
}

/// An app from rivet-build new has metadata that loads and passes.
#[test]
fn the_new_app_template_has_metadata() {
    let text = std::fs::read_to_string(root().join("utilities/lib/new-app/Cargo.toml.in")).unwrap();
    assert!(text.contains("[package.metadata.rivet]"));
    let filled = text.replace("{{program}}", "rivet-stopwatch").replace("{{id}}", "stopwatch").replace("{{title}}", "Rivet Stopwatch").replace("{{line_bare}}", "Times things");
    let dir = std::env::temp_dir().join(format!("rivet-build-template-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), filled).unwrap();
    let p = Project::load(&dir).unwrap().expect("metadata");
    assert_eq!(p.meta.id, "stopwatch");
    assert!(p.meta.release.held, "a new app starts held back");
    assert_eq!(p.meta.kind, AppKind::Gui);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A repository of one app: found from inside it, and no name needed.
#[test]
fn a_project_on_its_own() {
    let dir = std::env::temp_dir().join(format!("rivet-build-single-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src/deep")).unwrap();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"clock\"\nversion = \"0.3.0\"\n\n[dependencies]\neframe = \"0.37\"\n\n[package.metadata.rivet]\nid = \"clock\"\nname = \"Clock\"\nprogram = \"clock\"\nicon = \"clock\"\ndesktop = \"clock.desktop\"\nlauncher = true\nkind = \"gui\"\n\n[package.metadata.rivet.release]\nchannel = \"alpha\"\ntag = \"clock-v\"\ndist = \"clock\"\n",
    )
    .unwrap();
    for f in ["data/clock.svg", "data/clock.desktop", "README.md", "CHANGELOG.md"] {
        std::fs::write(dir.join(f), "").unwrap();
    }
    let ws = Workspace::find_from(&dir.join("src/deep")).unwrap();
    assert_eq!(ws.mode, Mode::Single);
    let p = ws.app(None).unwrap();
    assert_eq!(p.tag(), "clock-v0.3.0");
    assert_eq!(p.downloads()[1], format!("Clock-0.3.0-{}.AppImage", std::env::consts::ARCH));
    assert!(ws.problems().is_empty(), "{:?}", ws.problems());
    assert!(ws.config.is_none(), "no rivet.toml, so no release targets");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Mistakes in the metadata are found, each with its field.
#[test]
fn bad_metadata_is_found() {
    let ws = workspace();
    let mut p = ws.app(Some("notes")).unwrap().clone();
    p.meta.program = "notes".into();
    p.meta.release.tag = "notes".into();
    p.meta.system_deps.push("libfoo".into());
    p.meta.keys_exceptions.push("no_such_action".into());
    p.meta.kind = AppKind::Cli;
    p.meta.scene.push(crate::project::Scene { out: "docs/screenshots/x.png".into(), env: Default::default(), args: vec![], styles: Some(crate::project::Styles::All("all".into())) });
    let found = p.problems().join("\n");
    for want in ["program \"notes\"", "release tag", "libfoo", "kind = \"cli\" but it uses eframe", "no launcher entry", "{style}", "no_such_action"] {
        assert!(found.contains(want), "{want} in:\n{found}");
    }
}

/// The internal targets go to the apps they're for.
#[test]
fn release_targets_pick_their_apps() {
    let ws = workspace();
    let targets = &ws.config.as_ref().unwrap().target;
    let names = |id: &str| -> Vec<&str> {
        let p = ws.app(Some(id)).unwrap();
        targets.iter().filter(|t| t.applies(p)).map(|t| t.name.as_str()).collect()
    };
    assert!(names("files").contains(&"aur"));
    assert!(!names("notes").contains(&"aur"));
    assert!(names("notes").contains(&"arch") && names("notes").contains(&"website"));
    assert!(names("softcore").contains(&"arch") && names("greeter").contains(&"arch"), "Softcore and Rivet Greeter have Arch packages");
    assert!(!names("softcore").contains(&"edge"), "Softcore gets no edge builds");
    assert_eq!(names("mail"), Vec::<&str>::new(), "a held app gets nothing");
    for id in ["reader", "longshot", "cinema"] {
        assert_eq!(names(id), vec!["website", "manager", "arch", "fedora", "obs", "edge"], "{id}: released, with Arch, Fedora and OBS packages");
    }
}

/// Styles come from rivet-look's list, which its own test holds to its Style::ALL.
#[test]
fn styles_come_from_rivet_look() {
    let styles = workspace().styles().unwrap();
    assert!(styles.len() >= 2, "{styles:?}");
    let src = std::fs::read_to_string(root().join("crates/rivet-look/src/style.rs")).unwrap();
    for s in &styles {
        assert!(src.contains(&format!("\"{s}\"")), "rivet-look's style.rs names {s}");
    }
}

/// Every app is made for Linux, and the kinds are the ones the commands expect.
#[test]
fn kinds_and_platforms() {
    let ws = workspace();
    let kind = |id: &str| ws.app(Some(id)).unwrap().meta.kind;
    assert_eq!(kind("tui"), AppKind::Tui);
    assert_eq!(kind("fetch"), AppKind::Cli);
    assert_eq!(kind("build"), AppKind::Cli);
    assert_eq!(kind("softcore"), AppKind::Compositor);
    assert_eq!(kind("notes"), AppKind::Gui);
    assert!(ws.projects.iter().all(|p| p.meta.platforms == [Platform::Linux]));
    let p = ws.app(Some("notes")).unwrap();
    let err = crate::platform::bundle(&ws, p, Platform::Macos, None, true).unwrap_err();
    assert!(err.contains("isn't made for macos"), "{err}");
    let mut mac = p.clone();
    mac.meta.platforms.push(Platform::Macos);
    let err = crate::platform::bundle(&ws, &mac, Platform::Macos, Some("dmg"), true).unwrap_err();
    assert!(err.contains("aren't built yet"), "{err}");
    let mut server = p.clone();
    server.meta.kind = AppKind::Server;
    let err = crate::platform::bundle(&ws, &server, Platform::Linux, Some("appimage"), true).unwrap_err();
    assert!(err.contains("server"), "{err}");
}

/// A script written for a check, ready to run: written under another name, synced, closed and
/// made executable, then renamed into place. A process another test starts at the same moment
/// can still hold the file open for writing until it runs its own program, and running the
/// script then fails as busy ("Text file busy"), so this waits until it runs.
fn script(path: &Path, text: &str) {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp).unwrap();
        f.write_all(text.as_bytes()).unwrap();
        f.sync_all().unwrap();
    }
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::rename(&tmp, path).unwrap();
    for _ in 0..200 {
        match Command::new(path).output() {
            Err(e) if e.raw_os_error() == Some(26) => std::thread::sleep(std::time::Duration::from_millis(10)),
            _ => return,
        }
    }
    panic!("{} stayed busy", path.display());
}

/// A `rivet` that is still Rivet Files' old command is told apart from this one.
#[test]
fn files_old_rivet_is_recognized() {
    let dir = std::env::temp_dir().join(format!("rivet-build-old-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = dir.join("rivet-files");
    let files_text = "#!/bin/sh\necho 'Rivet Files 0.12.0'\n";
    script(&files, files_text);
    let other = dir.join("other");
    script(&other, "#!/bin/sh\necho 'rivet 0.1.0'\n");
    let link = dir.join("rivet");
    std::os::unix::fs::symlink(&files, &link).unwrap();
    assert!(crate::doctor::is_files(&link, &link.canonicalize().unwrap()), "a link to rivet-files");
    let old = dir.join("old");
    std::fs::create_dir_all(&old).unwrap();
    script(&old.join("rivet"), files_text);
    assert!(crate::doctor::is_files(&old.join("rivet"), &old.join("rivet")), "Files' old program, by its --version");
    assert!(!crate::doctor::is_files(&other, &other), "anything else");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The catalog rivet-install carries is what the apps' metadata says (rivet-build catalog writes it),
/// and the published one is the same with its time and commit.
#[test]
fn the_built_in_catalog_matches_the_workspace() {
    let ws = workspace();
    let (json, icons) = crate::catalog::build(&ws, None).unwrap();
    let builtin = std::fs::read_to_string(root().join("crates/rivet-install/catalog.json")).unwrap();
    assert!(json == builtin, "crates/rivet-install/catalog.json is out of date: run rivet-build catalog");
    assert!(crate::catalog::problems(&ws).is_empty(), "{:?}", crate::catalog::problems(&ws));
    // An installer that needs a newer copy of itself could never update to it; one that needs
    // a newer copy of the other can.
    for (id, client, stuck) in [("manager", "manager", true), ("tui", "tui", true), ("manager", "tui", false), ("notes", "manager", false)] {
        let mut ws = workspace();
        ws.projects.iter_mut().find(|p| p.meta.id == id).unwrap().meta.release.min_client.insert(client.into(), "99.0.0".into());
        let found = crate::catalog::problems(&ws).join("\n");
        assert_eq!(found.contains("itself"), stuck, "{id} needs {client}: {found}");
        if stuck {
            assert!(crate::catalog::run(&ws, &["--check".into()]).unwrap_err().contains("itself"), "rivet-build catalog fails on it");
        }
    }
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    let apps = v["apps"].as_array().unwrap();
    assert_eq!(apps.len(), ws.projects.iter().filter(|p| p.meta.release.channel != Channel::Unreleased).count());
    assert_eq!(icons.len(), apps.len() * 2);
    let get = |id: &str| apps.iter().find(|a| a["id"] == id).unwrap().clone();
    assert_eq!((get("shell")["kind"].as_str(), get("manager")["kind"].as_str(), get("softcore")["kind"].as_str(), get("fetch")["kind"].as_str(), get("greeter")["kind"].as_str()), (Some("shell"), Some("manager"), Some("compositor"), Some("command"), Some("command")));
    for id in ["fetch", "icons", "cursors", "build"] {
        assert_eq!((get(id)["category"].as_str(), get(id)["kind"].as_str()), (Some("utility"), Some("command")), "{id}");
    }
    assert!(get("notes").get("category").is_none());
    assert_eq!(get("softcore")["os"], serde_json::json!(["linux", "freebsd"]));
    assert_eq!(get("notes")["os"], serde_json::json!(["linux", "freebsd"]));
    assert_eq!(get("files")["bin_was"], "rivet");
    assert_eq!(get("manager")["was"], "rivet-welcome");
    // The two renamed: found under their old names, and listed where they belong.
    assert_eq!((get("tui")["was"].as_str(), get("tui")["bin_was"].as_str(), get("tui")["bin"].as_str()), (Some("rivetctl"), Some("rivetctl"), Some("rivet-tui")));
    assert_eq!((get("build")["was"].as_str(), get("build")["bin_was"].as_str(), get("build")["bin"].as_str()), (Some("rivet-cli"), Some("rivet"), Some("rivet-build")));
    let at = |id: &str| apps.iter().position(|a| a["id"] == id).unwrap();
    assert_eq!(at("tui"), at("manager") + 1, "Rivet Manager TUI is listed right after Rivet Manager");
    // A minimum for Rivet Manager TUI is one for rivetctl too, which reads its own name.
    let mut old = workspace();
    old.projects.iter_mut().find(|p| p.meta.id == "notes").unwrap().meta.release.min_client.insert("tui".into(), "0.12.0".into());
    let (with_min, _) = crate::catalog::build(&old, None).unwrap();
    let with_min: serde_json::Value = serde_json::from_str(&with_min).unwrap();
    let notes = with_min["apps"].as_array().unwrap().iter().find(|a| a["id"] == "notes").unwrap().clone();
    assert_eq!(notes["min_client"], serde_json::json!({"rivetctl": "0.12.0", "tui": "0.12.0"}));
    assert!(get("mail")["held"].as_bool().unwrap() && get("greeter")["system"].as_bool().unwrap());

    let dir = std::env::temp_dir().join(format!("rivet-catalog-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = crate::catalog::run(&ws, &["--publish".into(), dir.to_string_lossy().into_owned()]).unwrap();
    let published: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("catalog.json")).unwrap()).unwrap();
    assert!(published["generated"].is_string() && published["commit"].is_string());
    assert_eq!(published["apps"], v["apps"]);
    for a in apps {
        for style in ["retro", "modern"] {
            let name = a["icons"][style]["url"].as_str().unwrap().rsplit('/').next().unwrap();
            assert!(dir.join(name).is_file(), "{name}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| s.to_string()).collect()
}

/// rivet-build check's options: which steps run, and the apps.
#[test]
fn check_options() {
    use crate::check::Options;
    let (o, names) = Options::parse(&words(&["vice", "--fast", "--skip", "changelog,format", "--json"])).unwrap();
    assert_eq!(names, ["vice"]);
    assert!(o.fast && o.json && !o.shots);
    assert_eq!(o.skip.iter().map(String::as_str).collect::<Vec<_>>(), ["changelog", "format"]);
    assert!(Options::parse(&words(&["--skip", "lint"])).unwrap_err().contains("no step lint"));
    assert!(Options::parse(&words(&["--frob"])).is_err());
}

/// A change to an app's src/ with no fragment is a finding; with one, or in a crate, it isn't.
#[test]
fn check_wants_a_fragment_when_src_changed() {
    let ws = workspace();
    let vice = ws.app(Some("vice")).unwrap();
    let run = |changed: &[&str]| crate::check::run_changelog(&ws, &[vice], &words(changed));
    let found = run(&["apps/rivet-vice/src/gui.rs"]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].step, "changelog");
    assert!(run(&["apps/rivet-vice/src/gui.rs", "apps/rivet-vice/changes/faster.md"]).is_empty());
    assert!(run(&["apps/rivet-vice/README.md", "crates/rivet-look/src/lib.rs"]).is_empty());
    // A new app: its CHANGELOG.md is new too.
    assert!(run(&["apps/rivet-vice/src/main.rs", "apps/rivet-vice/CHANGELOG.md"]).is_empty());
}

/// Pictures: a few pixels off still pass; a changed picture or size doesn't.
#[test]
fn check_compares_pictures() {
    use crate::check::differs;
    let was = vec![100u8; 100 * 100 * 4];
    let mut now = was.clone();
    now[0] = 255;
    assert_eq!(differs((100, 100), &was, (100, 100), &now), None);
    let other = vec![200u8; 100 * 100 * 4];
    assert!(differs((100, 100), &was, (100, 100), &other).unwrap().contains("10000 of 10000"));
    assert!(differs((100, 100), &was, (100, 50), &was[..100 * 50 * 4]).unwrap().contains("is 100x50"));
}

/// Clippy's JSON lines become findings with their file and line.
#[test]
fn check_reads_clippy() {
    let ws = workspace();
    let vice = ws.app(Some("vice")).unwrap();
    let line = r#"{"reason":"compiler-message","message":{"level":"warning","message":"this `if` has identical blocks","code":{"code":"clippy::if_same_then_else"},"spans":[{"file_name":"apps/rivet-vice/src/gui.rs","line_start":42,"is_primary":true}],"children":[{"message":"for further information visit https://rust-lang.github.io/rust-clippy"}]}}"#;
    let f = crate::check::clippy_finding(line, vice).unwrap();
    assert_eq!((f.file.as_deref(), f.line, f.rule.as_str()), (Some("apps/rivet-vice/src/gui.rs"), 42, "if_same_then_else"));
    assert!(crate::check::clippy_finding(r#"{"reason":"build-finished","success":true}"#, vice).is_none());
    let list = crate::check::list(&[f]);
    assert!(list.starts_with("apps/rivet-vice/src/gui.rs:42: clippy/if_same_then_else: this `if`"), "{list}");
}

/// rustfmt's lines, as they are now and as older rustfmt wrote them.
#[test]
fn check_reads_rustfmt() {
    use crate::check::rustfmt_diff;
    assert_eq!(rustfmt_diff("Diff in /w/apps/rivet-vice/src/gui.rs:12:"), Some(("/w/apps/rivet-vice/src/gui.rs".into(), 12)));
    assert_eq!(rustfmt_diff("Diff in /w/src/a.rs at line 3:"), Some(("/w/src/a.rs".into(), 3)));
    assert_eq!(rustfmt_diff(" fn main() {"), None);
}
