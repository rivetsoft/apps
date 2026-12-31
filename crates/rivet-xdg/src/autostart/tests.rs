use super::*;

fn dirs(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("rivet-xdg-autostart-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (own, sys) = (dir.join("own"), dir.join("sys"));
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(&sys).unwrap();
    (dir, own, sys)
}

fn put(dir: &Path, file: &str, rest: &str) {
    std::fs::write(dir.join(file), format!("[Desktop Entry]\nType=Application\n{rest}")).unwrap();
}

#[test]
fn own_entries_cover_the_systems_and_turn_off_and_on() {
    let (dir, own, sys) = dirs("cover");
    put(&sys, "sync.desktop", "# kept\nName=Syncthing\nExec=syncthing serve\nX-GNOME-Autostart-enabled=false\nX-Mine=1\n[Desktop Action x]\nName=Other\n");
    put(&sys, "tray.desktop", "Name=Tray\nExec=tray\n");
    put(&own, "tray.desktop", "Name=Tray\nExec=tray\nHidden=true\n");
    let mut s = Startup::from(&own, std::slice::from_ref(&sys), "softcore");
    let names: Vec<(&str, bool, bool)> = s.entries.iter().map(|e| (e.name.as_str(), e.on, e.removable())).collect();
    assert_eq!(names, [("Syncthing", false, false), ("Tray", false, false)]);
    s.set(0, true, true).unwrap();
    let written = std::fs::read_to_string(own.join("sync.desktop")).unwrap();
    assert!(written.contains("# kept") && written.contains("X-Mine=1") && written.contains("Hidden=false") && !written.contains("X-GNOME-Autostart-enabled") && written.contains("[Desktop Action x]"), "{written}");
    assert!(s.entries[0].on);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bare_hidden_copy_keeps_the_systems_words_and_turns_back_on() {
    let (dir, own, sys) = dirs("bare");
    put(&sys, "a.desktop", "Name=Agent\nExec=agent --quiet\n");
    put(&own, "a.desktop", "Hidden=true\n");
    let mut s = Startup::from(&own, &[sys], "softcore");
    assert_eq!((s.entries[0].name.as_str(), s.entries[0].on), ("Agent", false));
    s.set(0, true, true).unwrap();
    assert_eq!(s.to_run().map(|e| e.exec.as_str()).collect::<Vec<_>>(), ["agent --quiet"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn other_desktops_session_parts_and_missing_programs_do_not_run() {
    let (dir, own, sys) = dirs("which");
    put(&sys, "gnome.desktop", "Name=G\nExec=g\nOnlyShowIn=GNOME;Unity;\n");
    put(&sys, "not.desktop", "Name=N\nExec=n\nNotShowIn=softcore;\n");
    put(&sys, "skip.desktop", "Name=S\nExec=s\nX-systemd-skip=true\n");
    put(&sys, "gone.desktop", "Name=Gone\nExec=gone\nTryExec=/no/such/program\n");
    put(&sys, "mine.desktop", "Name=Mine\nName[de]=Meins\nExec=mine\nOnlyShowIn=softcore;\nTryExec=sh\nNoDisplay=true\n");
    let s = Startup::from(&own, &[sys], "softcore");
    assert_eq!(s.entries.iter().map(|e| e.file.as_str()).collect::<Vec<_>>(), ["gone.desktop", "mine.desktop"]);
    assert_eq!(s.to_run().map(|e| e.file.as_str()).collect::<Vec<_>>(), ["mine.desktop"]);
    assert!(s.entries[1].background);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What systemd's generator and its condition decide (systemd 262): GNOME's session parts run
/// on other desktops, and desktop names are matched exactly.
#[test]
fn desktops_as_systemd_reads_them() {
    let (dir, own, sys) = dirs("systemd");
    put(&sys, "phase.desktop", "Name=P\nExec=p\nX-GNOME-Autostart-Phase=Initialization\n");
    put(&sys, "cased.desktop", "Name=C\nExec=c\nOnlyShowIn=Softcore;\n");
    put(&sys, "kde.desktop", "Name=K\nExec=k\nNotShowIn=GNOME;\n");
    let names = |desktops: &str| Startup::from(&own, std::slice::from_ref(&sys), desktops).entries.iter().map(|e| e.file.clone()).collect::<Vec<_>>();
    assert_eq!(names("softcore"), ["kde.desktop", "phase.desktop"]);
    assert_eq!(names("Softcore"), ["cased.desktop", "kde.desktop", "phase.desktop"]);
    assert!(names("ubuntu:GNOME").is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The Rivetsoft desktop is `Rivetsoft:softcore`: entries for either name run, entries kept
/// from either don't, and the names stay case-sensitive, as systemd matches them.
#[test]
fn the_rivetsoft_desktop_is_rivetsoft_and_softcore() {
    let (dir, own, sys) = dirs("rivetsoft");
    put(&sys, "desktop.desktop", "Name=D\nExec=d\nOnlyShowIn=Rivetsoft;\n");
    put(&sys, "compositor.desktop", "Name=C\nExec=c\nOnlyShowIn=softcore;\n");
    put(&sys, "lower.desktop", "Name=L\nExec=l\nOnlyShowIn=rivetsoft;\n");
    put(&sys, "not-desktop.desktop", "Name=N\nExec=n\nNotShowIn=Rivetsoft;\n");
    put(&sys, "not-compositor.desktop", "Name=M\nExec=m\nNotShowIn=softcore;\n");
    put(&sys, "gnome.desktop", "Name=G\nExec=g\nOnlyShowIn=GNOME;\n");
    let names = |desktops: &str| Startup::from(&own, std::slice::from_ref(&sys), desktops).entries.iter().map(|e| e.file.clone()).collect::<Vec<_>>();
    assert_eq!(names("Rivetsoft:softcore"), ["compositor.desktop", "desktop.desktop"]);
    assert_eq!(names("softcore"), ["compositor.desktop", "not-desktop.desktop"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn adding_and_removing_the_persons_own() {
    let (dir, own, sys) = dirs("add");
    put(&sys, "music.desktop", "Name=Music\nExec=music\n");
    let mut s = Startup::from(&own, &[sys], "softcore");
    assert_eq!(s.add("Music", "music --hidden", "", "").unwrap(), "music-2.desktop");
    let app = DesktopApp { id: "m.desktop".into(), name: "Mail".into(), exec: "mail %U".into(), icon: "mail".into(), mimes: vec![], categories: vec![], terminal: false };
    let before = s.stamp();
    s.add_app(&app).unwrap();
    assert_ne!(s.stamp(), before, "a new entry is noticed");
    assert!(std::fs::read_to_string(own.join("mail.desktop")).unwrap().contains("\nExec=mail\n"));
    assert!(s.add(" ", "x", "", "").is_err() && s.add("x", "\n", "", "").is_err());
    // A line break in a name can't add a key of its own.
    s.add("a\nExec=evil", "good", "", "").unwrap();
    assert!(!std::fs::read_to_string(own.join("a-exec-evil.desktop")).unwrap().contains("\nExec=evil"));
    let i = s.entries.iter().position(|e| e.name == "Mail").unwrap();
    assert!(s.entries[i].removable());
    s.remove(i).unwrap();
    assert!(!own.join("mail.desktop").exists());
    let system = s.entries.iter().position(|e| e.file == "music.desktop").unwrap();
    s.remove(system).unwrap();
    assert!(s.entries.iter().any(|e| e.file == "music.desktop"), "a system entry stays");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn only_gnomes_switch_is_held_back_from_systemd() {
    let (dir, own, sys) = dirs("hold");
    put(&sys, "a-b.desktop", "Name=A\nExec=a\nX-GNOME-Autostart-enabled=false\n");
    put(&sys, "c.desktop", "Name=C\nExec=c\nHidden=true\n");
    let mut s = Startup::from(&own, &[sys], "softcore");
    let drop_in = dir.join("systemd/user/app-a\\x2db@autostart.service.d/50-rivet-off.conf");
    hold_back_units(&s, &dir).unwrap();
    assert!(drop_in.exists() && !dir.join("systemd/user/app-c@autostart.service.d").exists());
    s.set(0, true, true).unwrap();
    hold_back_units(&s, &dir).unwrap();
    assert!(!drop_in.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn commands_become_exec_values() {
    assert_eq!(exec_value("syncthing serve --no-browser"), "syncthing serve --no-browser");
    assert_eq!(exec_value("date +%H"), "date +%%H");
    assert_eq!(exec_value("sleep 2 && notify-send \"hi $USER\""), "sh -c \"sleep 2 && notify-send \\\\\"hi \\\\$USER\\\\\"\"");
}

#[test]
fn a_typed_command_runs_as_it_was_typed() {
    for command in ["printf '%s' \"a  b\"", "x=1; printf '%s' \"$x \\\"y\\\" \\\\\"", "printf '%s' plain | cat"] {
        let e = Entry { exec: exec_value(command), ..Entry::default() };
        let run = |line: &str| std::process::Command::new("sh").args(["-c", line]).output().unwrap().stdout;
        assert_eq!(run(&e.shell_line()), run(command), "{command}");
    }
}

#[test]
fn a_shell_line_quotes_each_argument() {
    let e = Entry { exec: "say \"it's\" %U".into(), ..Entry::default() };
    assert_eq!(e.shell_line(), "'say' 'it'\\''s'");
}
