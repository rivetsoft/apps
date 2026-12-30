use super::*;

const FILE: &str = "# Mine.\n[terminal]\n# the first\nvt = 1\n\n[default_session]\ncommand = \"agreety --cmd /bin/sh\"\nuser = \"greeter\"\nextra = true\n\n# About the next one.\n[general]\nsource_profile = true\n";

fn ok(text: &str) -> Result<(), String> {
    check(text, |u| ["greeter", "sam"].contains(&u), |p| ["cage", "agreety", "softcore-session"].contains(&p), |s| ["greetd", "login"].contains(&s))
}

#[test]
fn changes_keep_the_rest_of_the_file() {
    let text = apply(FILE, &Change::Greeter("cage -s -- rivet-greeter".into())).unwrap();
    assert_eq!(text, FILE.replace("\"agreety --cmd /bin/sh\"", "\"cage -s -- rivet-greeter\""));
    assert!(read(&text).unwrap().uses_rivet_greeter());
    ok(&text).unwrap();
    let run = Run { command: "env XDG_SESSION_TYPE=wayland 'softcore-session' \"a b\" c\\d".into(), user: "sam".into() };
    let auto = apply(&text, &Change::Automatic(run.clone())).unwrap();
    assert_eq!(read(&auto).unwrap().automatic, Some(run));
    ok(&auto).unwrap();
    assert_eq!(apply(&auto, &Change::NoAutomatic).unwrap(), text);
}

#[test]
fn what_greetd_would_not_start_with_is_refused() {
    ok(FILE).unwrap();
    for (from, to) in [
        // Good TOML that greetd can't read.
        ("vt = 1", "vt = 1 # the first"),
        ("[terminal]", "[terminal] # tty"),
        ("user = \"greeter\"", "user = \"greeter\" # the account"),
        ("source_profile = true", "source_profile = true # yes"),
        // Nobody could sign in.
        ("[terminal]\n# the first\nvt = 1\n", ""),
        ("\"greeter\"", "\"nobody-here\""),
        ("agreety", "not-installed"),
        ("agreety --cmd /bin/sh", " "),
        // greetd stops at a PAM service it can't find.
        ("source_profile = true", "service = \"not-here\""),
        ("source_profile = true", "service = login # the usual"),
    ] {
        assert!(ok(&FILE.replace(from, to)).is_err(), "{to}");
    }
    assert!(ok(&apply(FILE, &Change::Automatic(Run { command: "cage".into(), user: "gone".into() })).unwrap()).is_err());
    assert!(apply("[terminal\n", &Change::NoAutomatic).is_err(), "a broken file is left alone");
    ok(&FILE.replace("source_profile = true", "service = \"login\"")).unwrap();
}

#[test]
fn writing_keeps_the_file_before_and_its_mode() {
    let dir = std::env::temp_dir().join(format!("rivet-greetd-config-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("config.toml");
    std::fs::write(&config, FILE).unwrap();
    std::fs::set_permissions(&config, std::fs::Permissions::from_mode(0o640)).unwrap();
    write(&config, "new\n").unwrap();
    assert_eq!(std::fs::read_to_string(&config).unwrap(), "new\n");
    assert_eq!(std::fs::read_to_string(backup_path(&config)).unwrap(), FILE);
    assert_eq!(std::fs::metadata(&config).unwrap().permissions().mode() & 0o777, 0o640);
    std::fs::remove_dir_all(&dir).unwrap();
}
