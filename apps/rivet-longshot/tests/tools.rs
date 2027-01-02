//! Rivet Long Shot's tools through the built program, in a throwaway home: listed and called as
//! a controller does (`rivet_tools::client`), and a turn asked about as an AI app has it.

use rivet_tools::check::{Home, call, reply, text};
use serde_json::json;

const LONGSHOT: &str = env!("CARGO_BIN_EXE_rivet-longshot");

/// A picture four pixels wide and two high, its left edge red.
fn picture(home: &Home, name: &str) -> std::path::PathBuf {
    let path = home.path().join("Pictures").join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image::RgbImage::from_fn(4, 2, |x, _| image::Rgb([if x == 0 { 255 } else { 0 }, 0, 0])).save(&path).unwrap();
    path
}

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("longshot");
    let (ten, two) = (picture(&home, "page 10.png"), picture(&home, "page 2.png"));
    assert_eq!(home.list("longshot", LONGSHOT), ["longshot_list_pictures", "longshot_read_details", "longshot_turn_picture", "longshot_open_picture"]);
    let listed = home.call("longshot", LONGSHOT, "list_pictures", json!({ "folder": home.path().join("Pictures") }), false);
    assert_eq!(listed["structuredContent"]["pictures"].as_array().unwrap().iter().map(|p| p["path"].as_str().unwrap()).collect::<Vec<_>>(), [two.to_str().unwrap(), ten.to_str().unwrap()]);
    let details = home.call("longshot", LONGSHOT, "read_details", json!({ "path": two }), false);
    assert_eq!((details["structuredContent"]["width"].as_u64(), details["structuredContent"]["height"].as_u64()), (Some(4), Some(2)));
    // A turn changes the file, so it waits for the person: a controller that can't ask is refused.
    let turn = json!({ "path": two, "turn": "left" });
    assert_eq!(home.call("longshot", LONGSHOT, "turn_picture", turn.clone(), false)["isError"], true);
    assert_eq!(image::image_dimensions(&two).unwrap(), (4, 2));
    let turned = home.call("longshot", LONGSHOT, "turn_picture", turn, true);
    assert_eq!(turned["isError"], false, "{turned}");
    assert_eq!(image::image_dimensions(&two).unwrap(), (2, 4));
    // A quarter turn left: the red left edge is now along the bottom.
    let now = image::open(&two).unwrap().to_rgb8();
    assert!(now.get_pixel(0, 3).0 == [255, 0, 0] && now.get_pixel(1, 3).0 == [255, 0, 0] && now.get_pixel(0, 0).0 == [0, 0, 0]);
    assert_eq!(image::image_dimensions(&ten).unwrap(), (4, 2));
}

#[test]
fn an_ai_app_is_asked_before_a_picture_is_turned() {
    let home = Home::new("longshot-ask");
    let cat = picture(&home, "cat.png");
    let turn = json!({ "path": cat, "turn": "upside_down" });
    let r = home.talk(LONGSHOT, &["mcp"], true, &[call(1, "longshot_turn_picture", turn.clone()), reply(1, false), call(2, "longshot_turn_picture", turn), reply(2, true)]);
    assert!(r[1]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant turn or flip a picture in Rivet Long Shot?"), "{}", r[1]);
    assert_eq!(text(&r[2]["result"]), "The person said no, so nothing changed in Rivet Long Shot.");
    assert_eq!(r[4]["result"]["isError"], false, "{}", r[4]);
    let now = image::open(&cat).unwrap().to_rgb8();
    assert_eq!((now.width(), now.height()), (4, 2));
    assert_eq!(now.get_pixel(3, 0).0, [255, 0, 0], "upside down, the red edge is on the right");
}
