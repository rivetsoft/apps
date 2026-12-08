//! Sample address books for screenshot runs. Checks never show the person's own contacts.

use std::path::PathBuf;

use rivet_card::{Contact, Labeled, Name, Photo, Store};

pub fn root(empty: bool) -> PathBuf {
    let p = std::env::temp_dir().join(format!("rivet-contacts-shot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    if !empty {
        fill(&p);
    }
    p
}

fn fill(root: &std::path::Path) {
    let mut store = Store::open(root);
    let personal = store.create_book("Personal", Some([0x72, 0x87, 0xfd])).unwrap();
    let work = store.create_book("Work", Some([0x40, 0xa0, 0x2b])).unwrap();
    let mut ada = person("Ada", "Okonkwo", "ada@okonkwo.example", "+1 503 555 0142");
    ada.emails[0].kinds = vec!["home".into()];
    ada.phones[0].kinds = vec!["mobile".into()];
    ada.addresses.push(rivet_card::Address { street: "18 Marshall Street".into(), locality: "Portland".into(), region: "Oregon".into(), code: "97205".into(), country: "USA".into(), kinds: vec!["home".into()], ..Default::default() });
    ada.birthday = Some(rivet_card::Day { year: Some(1990), month: 5, day: 12 });
    ada.notes = "Met at the Saturday market. Brings the good peaches.".into();
    ada.categories = vec!["Friends".into()];
    ada.org = "Harbor Books".into();
    ada.title = "Buyer".into();
    if let Some(photo) = portrait() {
        ada.photo = Some(photo);
    }
    store.save(&personal, &ada).unwrap();
    let mut jonah = person("Jonah", "Hale", "jonah@hale.example", "+1 503 555 0194");
    jonah.categories = vec!["Friends".into()];
    jonah.notes = "Thursday lunch, when he's in town.".into();
    store.save(&personal, &jonah).unwrap();
    let mut luis = person("Luis", "Ortega", "luis@ortega.example", "");
    luis.notes = "Asked about the reading series in June.".into();
    luis.org = "South Store".into();
    store.save(&personal, &luis).unwrap();
    let mut sam = person("Sam", "Ibarra", "", "+1 971 555 0160");
    sam.phones[0].kinds = vec!["mobile".into()];
    store.save(&personal, &sam).unwrap();
    let mut maya = person("Maya", "Chen", "maya.chen@acme.example", "+1 415 555 0177");
    maya.emails[0].kinds = vec!["work".into()];
    maya.phones[0].kinds = vec!["work".into()];
    maya.org = "Acme".into();
    maya.title = "Designer".into();
    maya.categories = vec!["Team".into()];
    maya.addresses.push(rivet_card::Address { street: "400 Market Street".into(), locality: "San Francisco".into(), region: "California".into(), code: "94105".into(), country: "USA".into(), kinds: vec!["work".into()], ..Default::default() });
    store.save(&work, &maya).unwrap();
    let mut priya = person("Priya", "Shah", "priya.shah@acme.example", "+1 415 555 0188");
    priya.emails[0].kinds = vec!["work".into()];
    priya.org = "Acme".into();
    priya.title = "Editor".into();
    priya.categories = vec!["Team".into()];
    store.save(&work, &priya).unwrap();
}

fn person(given: &str, family: &str, email: &str, phone: &str) -> Contact {
    let mut c = Contact::new();
    c.name = Name { given: given.into(), family: family.into(), ..Name::default() };
    c.formatted = format!("{given} {family}");
    if !email.is_empty() {
        c.emails.push(Labeled { value: email.into(), ..Labeled::default() });
    }
    if !phone.is_empty() {
        c.phones.push(Labeled { value: phone.into(), ..Labeled::default() });
    }
    c
}

/// A small picture so the detail pane shows a photo, not only initials.
fn portrait() -> Option<Photo> {
    let img = image::RgbImage::from_fn(128, 128, |x, y| {
        let dx = x as i32 - 64;
        let dy = y as i32 - 52;
        if dx * dx + dy * dy < 22 * 22 {
            image::Rgb([0xf6, 0xe7, 0xc1])
        } else if y > 88 {
            image::Rgb([0x3d, 0x8e, 0xa6])
        } else {
            image::Rgb([0x72, 0x87, 0xfd])
        }
    });
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(img).write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).ok()?;
    Photo::from_bytes(bytes)
}
