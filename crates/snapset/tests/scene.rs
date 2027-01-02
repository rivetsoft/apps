use egui::{Color32, Key, Modifiers, Pos2};
use snapset::{Check, Outcome, Scene};

fn form(ui: &mut egui::Ui) {
    ui.heading("Screenshot tests");
    ui.label("Drawn on the CPU, no display.");
    let _ = ui.button("A button");
    let mut on = true;
    ui.checkbox(&mut on, "A checkbox");
}

#[test]
fn a_form_matches_its_reference() {
    let mut scene = Scene::new([260.0, 130.0], form);
    scene.settle();
    snapset::check!("form", scene.picture());
}

#[test]
fn twice_drawn_is_the_same_bytes() {
    let mut a = Scene::new([260.0, 130.0], form);
    let mut b = Scene::new([260.0, 130.0], form);
    a.settle();
    b.settle();
    assert!(a.picture().image.pixels == b.picture().image.pixels);
}

#[test]
fn light_at_twice_the_scale() {
    let mut scene = Scene::new([260.0, 130.0], form).scale(2.0).setup(|ctx| ctx.set_visuals(egui::Visuals::light()));
    scene.settle();
    let p = scene.picture();
    assert_eq!(p.size(), [520, 260]);
    snapset::check!("form-light-2x", p);
}

#[test]
fn clicks_and_typing_reach_the_ui() {
    let mut count = 0;
    let mut text = String::new();
    let mut scene = Scene::new([240.0, 80.0], |ui: &mut egui::Ui| {
        if ui.button(format!("Pressed {count} times")).clicked() {
            count += 1;
        }
        let r = ui.text_edit_singleline(&mut text);
        if ui.input(|i| i.key_pressed(Key::Tab)) {
            r.request_focus();
        }
    });
    scene.settle();
    scene.click(Pos2::new(40.0, 18.0)).click(Pos2::new(40.0, 18.0));
    scene.click(Pos2::new(60.0, 45.0)).type_text("hello").key(Key::Enter, Modifiers::NONE);
    scene.settle();
    snapset::check!("clicks", scene.picture());
}

#[test]
fn an_animation_in_frames() {
    let mut scene = Scene::new([120.0, 40.0], |ui: &mut egui::Ui| {
        // Off on the first frame, then on: the bar grows over half a second.
        let on = ui.input(|i| i.time) > 0.0;
        let t = ui.ctx().animate_bool_with_time(egui::Id::unique("grow"), on, 0.5);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(100.0, 20.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 4.0, Color32::from_gray(60));
        let mut bar = rect;
        bar.set_width(rect.width() * t);
        ui.painter().rect_filled(bar, 4.0, Color32::from_rgb(230, 80, 140));
    });
    let frames = scene.frames_at(&[0.0, 0.1, 0.25, 0.4, 0.6]);
    snapset::check!("grow", snapset::filmstrip(&frames, 5, 4));
}

#[test]
fn a_different_picture_fails_with_new_and_diff_files() {
    let dir = std::env::temp_dir().join(format!("snapset-check-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut scene = Scene::new([120.0, 40.0], |ui: &mut egui::Ui| {
        ui.label("before");
    });
    scene.settle();
    let before = scene.picture();
    before.save(&dir.join("label.png")).unwrap();
    let check = Check::new("label").dir(&dir);
    assert_eq!(check.run(&before).unwrap(), Outcome::Same);

    let mut scene = Scene::new([120.0, 40.0], |ui: &mut egui::Ui| {
        ui.label("after");
    });
    scene.settle();
    let after = scene.picture();
    let Outcome::Differs(d) = check.run(&after).unwrap() else { panic!("expected a difference") };
    assert!(d.pixels > 0 && d.area.is_some(), "{d:?}");
    assert!(dir.join("label.new.png").is_file() && dir.join("label.diff.png").is_file());
    // A loose enough check passes, and clears the files a failure left.
    assert_eq!(check.clone().tolerance(255).run(&after).unwrap(), Outcome::Same);
    assert!(!dir.join("label.new.png").exists() && !dir.join("label.diff.png").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn other_fonts_are_named() {
    let dir = std::env::temp_dir().join(format!("snapset-fonts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut scene = Scene::new([120.0, 40.0], |ui: &mut egui::Ui| {
        ui.label("Aa");
    });
    scene.settle();
    let mut p = scene.picture();
    p.save(&dir.join("aa.png")).unwrap();
    p.fonts = Some("0000000000000000".into());
    p.image.pixels[0] = Color32::RED;
    let Outcome::Differs(d) = Check::new("aa").dir(&dir).run(&p).unwrap() else { panic!() };
    assert!(d.note.unwrap().contains("fonts"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_of_its_own() {
    let real = std::env::var_os("HOME");
    {
        let home = snapset::Home::new().unwrap();
        assert_eq!(std::env::var_os("HOME").unwrap(), home.path());
        assert_eq!(std::env::var_os("XDG_CONFIG_HOME").unwrap(), home.config());
        let f = home.write(".config/app/settings", "theme=dark\n").unwrap();
        assert!(f.starts_with(home.path()));
        assert!(home.write("../escape", "x").is_err());
    }
    assert_eq!(std::env::var_os("HOME"), real);
}
