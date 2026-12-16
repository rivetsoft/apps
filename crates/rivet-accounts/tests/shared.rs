//! Accounts set up once and used by every app: the shared files and a stand-in keyring in a
//! folder of their own. One test, so the environment is set before anything reads it.

use rivet_accounts::hosts::{GOOGLE, ICLOUD, YAHOO};
use rivet_accounts::passwords::{self, PasswordAccount};
use rivet_accounts::store::{self, Kind};
use rivet_accounts::{Audience, Client, Provider, Service, Tokens, clients, signins};

#[test]
fn set_up_once_used_everywhere() {
    let dir = std::env::temp_dir().join(format!("rivet-accounts-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: the only test in this binary, before any thread reads the environment.
    unsafe {
        std::env::set_var("RIVET_ACCOUNTS_DIR", dir.join("config"));
        std::env::set_var("RIVET_TEST_KEYRING", dir.join("keyring"));
    }
    let before = store::stamp();

    // A person's own Google app, set once.
    let own = Client { id: "123-own.apps.googleusercontent.com".into(), secret: "GOCSPX-own".into(), audience: Audience::Any };
    clients::set(Provider::Google, &own).unwrap();
    assert_eq!(clients::get(Provider::Google), Some(own.clone()));
    assert!(!std::fs::read_to_string(dir.join("config/clients")).unwrap().contains("GOCSPX"), "the secret is in the keyring only");
    let ms = Client { id: "ms-own".into(), secret: String::new(), audience: Audience::Personal };
    clients::set(Provider::Microsoft, &ms).unwrap();
    assert_eq!(clients::get(Provider::Microsoft).map(|c| c.audience), Some(Audience::Personal));

    // Calendar signs in with it; Mail and Contacts find that sign-in and its app.
    let tokens = Tokens { access: "a".into(), refresh: "r".into(), expires: 3600, email: "rivet@gmail.com".into() };
    let s = signins::keep(Provider::Google, "rivet@gmail.com", &own, true, Service::Calendar, &tokens).unwrap();
    for app in [Service::Mail, Service::Contacts] {
        let usable = store::usable(app);
        let e = usable.iter().find(|e| e.id == s.id).expect("an account added in Calendar shows in the other apps");
        assert!(e.own_app());
        assert!(!e.reaches(app), "it grows to reach them, with one consent");
    }
    let client = signins::client_of(&s, Provider::Google).unwrap();
    assert_eq!(client, own, "a sign-in it grows into asks the same app, secret and all");
    // The Microsoft app's accounts choice comes with it too.
    let msi = signins::keep(Provider::Microsoft, "rivet@outlook.com", &ms, true, Service::Mail, &tokens).unwrap();
    assert_eq!(signins::client_of(&msi, Provider::Microsoft).unwrap().audience, Audience::Personal);

    // An app password added in Calendar is there for Mail and Contacts.
    let icloud = passwords::keep(&PasswordAccount::at(&ICLOUD, "rivet@icloud.com"), "abcd-efgh-ijkl-mnop", Some(Service::Calendar)).unwrap();
    assert_eq!(passwords::password(&icloud.id).as_deref(), Some("abcd-efgh-ijkl-mnop"));
    assert!(store::usable(Service::Mail).iter().any(|e| e.id == icloud.id));
    assert!(store::usable(Service::Contacts).iter().any(|e| e.id == icloud.id));
    let mail = passwords::adopt(&icloud.id, Service::Mail).unwrap();
    assert_eq!(mail.apps, vec![Service::Calendar, Service::Mail]);
    // Yahoo's app password reaches mail and calendars, not contacts; Gmail's reaches mail only.
    let yahoo = passwords::keep(&PasswordAccount::at(&YAHOO, "rivet@yahoo.com"), "pw", None).unwrap();
    assert!(!store::usable(Service::Contacts).iter().any(|e| e.id == yahoo.id));
    let gmail = PasswordAccount::at(&GOOGLE, "rivet@gmail.com");
    assert!(gmail.reaches(Service::Mail) && !gmail.reaches(Service::Calendar));
    assert_ne!(store::stamp(), before, "running apps see the change");

    // An app letting go leaves it for the others; removing it on the Online Accounts page removes it
    // for all of them, after listing who uses it.
    passwords::release(&icloud.id, Service::Calendar);
    let e = store::find(&icloud.id).unwrap();
    assert_eq!(e.apps(), &[Service::Mail]);
    assert!(matches!(e.kind, Kind::Password(_)));
    store::remove(&icloud.id).unwrap();
    assert!(store::find(&icloud.id).is_none());
    assert!(store::is_removed(&icloud.id), "apps still holding it let go");
    assert_eq!(passwords::password(&icloud.id), None, "its password is gone from the keyring");
    store::remove(&s.id).unwrap();
    assert!(signins::list().iter().all(|x| x.id != s.id));
    assert_eq!(signins::refresh_token(&s), None);
    assert!(store::is_removed(&s.id));
    assert!(clients::get(Provider::Google).is_some(), "the person's own app stays for the next sign-in");

    // Added again, it's no longer removed.
    passwords::keep(&PasswordAccount::at(&ICLOUD, "rivet@icloud.com"), "new", Some(Service::Mail)).unwrap();
    assert!(!store::is_removed(&icloud.id));

    clients::clear(Provider::Google).unwrap();
    assert_eq!(clients::get(Provider::Google), None);
    let _ = std::fs::remove_dir_all(&dir);
}
