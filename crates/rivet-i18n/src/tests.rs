use super::*;

static TEST: Catalog = Catalog::new(
    "test",
    &[
        ("en", "hello = Hello\nbye = Goodbye\nfiles = { $count ->\n    [one] { $count } file\n   *[other] { $count } files\n}\n"),
        ("es", "hello = Hola\n"),
        ("de", "hello = Hallo\nfiles = { $count ->\n    [one] { $count } Datei\n   *[other] { $count } Dateien\n}\n"),
        ("fr", ""),
        ("pt-BR", ""),
        ("ja", ""),
        ("zh-CN", ""),
    ],
);

fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |k| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string())
}

#[test]
fn the_language_comes_from_the_locale() {
    assert_eq!(pick(&wanted_of(&[("LANG", "de_DE.UTF-8")])), "de");
    assert_eq!(pick(&wanted_of(&[("LC_ALL", "fr_CA.UTF-8"), ("LANG", "de_DE.UTF-8")])), "fr");
    assert_eq!(pick(&wanted_of(&[("LC_MESSAGES", "pt_BR.UTF-8"), ("LANG", "en_US.UTF-8")])), "pt-BR");
    assert_eq!(pick(&wanted_of(&[("LANG", "pt_PT.UTF-8")])), "pt-BR");
    assert_eq!(pick(&wanted_of(&[("LANG", "es_MX.UTF-8@euro")])), "es");
    assert_eq!(pick(&wanted_of(&[("LANG", "C.UTF-8"), ("LANGUAGE", "de")])), "en");
    assert_eq!(pick(&wanted_of(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "ko:fr")])), "fr");
    assert_eq!(pick(&wanted_of(&[("LANG", "ja_JP.UTF-8")])), "ja");
    assert_eq!(pick(&wanted_of(&[("LANG", "zh_CN.UTF-8")])), "zh-CN");
    assert_eq!(pick(&wanted_of(&[("LANG", "zh_SG.UTF-8")])), "zh-CN");
    assert_eq!(pick(&wanted_of(&[("LANG", "zh_TW.UTF-8")])), "en");
    assert_eq!(pick(&wanted_of(&[("LANG", "zh_HK.UTF-8"), ("LANGUAGE", "zh_TW:ja")])), "ja");
    assert_eq!(pick(&wanted_of(&[("LANG", "ko_KR.UTF-8")])), "en");
    assert_eq!(pick(&wanted_of(&[])), "en");
}

#[test]
fn the_cjk_fonts_follow_any_locale_in_chinese_japanese_or_korean() {
    let cjk = |pairs: &'static [(&'static str, &'static str)]| lang::cjk_in(&env(pairs));
    assert_eq!(cjk(&[("LANG", "en_US.UTF-8")]), None);
    assert_eq!(cjk(&[("LANG", "ja_JP.UTF-8")]), Some("ja"));
    assert_eq!(cjk(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "en:zh_TW")]), Some("zh-tw"));
    assert_eq!(cjk(&[("LC_CTYPE", "zh_HK.UTF-8"), ("LANG", "en_GB.UTF-8")]), Some("zh-hk"));
    assert_eq!(cjk(&[("LANG", "zh_CN.UTF-8")]), Some("zh-cn"));
    assert_eq!(cjk(&[("LANG", "ko_KR.UTF-8")]), Some("ko"));
}

fn wanted_of(pairs: &'static [(&'static str, &'static str)]) -> Vec<String> {
    lang::wanted(&env(pairs))
}

#[test]
fn each_message_falls_back_to_english_on_its_own() {
    let de = TEST.build("de");
    assert_eq!(format(&de, "hello", None).as_deref(), Some("Hallo"));
    assert_eq!(format(&de, "bye", None).as_deref(), Some("Goodbye"));
    assert_eq!(format(&de, "nothing", None), None);
}

#[test]
fn plurals_follow_the_language() {
    let de = TEST.build("de");
    let en = TEST.build("en");
    let mut one = FluentArgs::new();
    one.set("count", arg(1));
    let mut many = FluentArgs::new();
    many.set("count", arg(3));
    assert_eq!(format(&de, "files", Some(&one)).as_deref(), Some("1 Datei"));
    assert_eq!(format(&de, "files", Some(&many)).as_deref(), Some("3 Dateien"));
    assert_eq!(format(&en, "files", Some(&many)).as_deref(), Some("3 files"));
    // A language without the message borrows English's, plural and all.
    let es = TEST.build("es");
    assert_eq!(format(&es, "files", Some(&one)).as_deref(), Some("1 file"));
}

#[test]
fn the_checks_find_what_a_translation_lacks() {
    let p = TEST.problems();
    assert!(p.contains(&"locales/es/test.ftl: bye isn't translated".to_string()), "{p:?}");
    assert!(p.contains(&"locales/fr/test.ftl: hello isn't translated".to_string()), "{p:?}");
    let bad: &'static [(&str, &str)] = &[("en", "a = A { $x }\n"), ("de", "a = A { $y }\nb = B\n"), ("es", "a = { \n"), ("fr", "a = A\n"), ("pt-BR", "a = A\n"), ("ja", "a = A\n"), ("zh-CN", "a = A\n")];
    let p = check::problems("bad", bad);
    assert!(p.contains(&"locales/de/bad.ftl: a uses $y, which English doesn't pass".to_string()), "{p:?}");
    assert!(p.contains(&"locales/de/bad.ftl: b isn't in English".to_string()), "{p:?}");
    assert!(p.iter().any(|l| l.starts_with("locales/es/bad.ftl: doesn't read")), "{p:?}");
}

#[test]
fn rivets_own_words_are_whole_in_every_language() {
    assert_eq!(I18N.problems(), Vec::<String>::new());
}

#[test]
fn dates_and_sizes_read_in_each_language() {
    let with = |l: &'static str, id: &str, pairs: &[(&'static str, FluentValue<'static>)]| {
        let mut a = FluentArgs::new();
        for (k, v) in pairs {
            a.set(*k, v.clone());
        }
        format(&I18N.build(l), id, Some(&a)).unwrap()
    };
    let s = |v: &str| FluentValue::from(v.to_string());
    assert_eq!(with("en", "date", &[("day", s("5")), ("month", s("Mar")), ("year", s("2026")), ("us", arg(1))]), "Mar 5, 2026");
    assert_eq!(with("en", "date", &[("day", s("5")), ("month", s("Mar")), ("year", s("2026")), ("us", arg(0))]), "5 Mar 2026");
    assert_eq!(with("de", "date", &[("day", s("5")), ("month", s("März")), ("year", s("2026")), ("us", arg(1))]), "5. März 2026");
    assert_eq!(with("de", "date", &[("day", s("5")), ("month", s("März")), ("year", s("2026"))]), "5. März 2026");
    assert_eq!(with("de", "month-long", &[("month", arg(3))]), "März");
    assert_eq!(with("fr", "month-short", &[("month", arg(12))]), "déc.");
    assert_eq!(with("en", "size-bytes", &[("count", arg(1))]), "1 byte");
    assert_eq!(with("fr", "size-mb", &[("n", s("1,5"))]), "1,5 Mo");
    let clock = |us: u32| [("hour", s("14")), ("hour12", s("2")), ("minute", s("05")), ("pm", arg(1)), ("us", arg(us))];
    assert_eq!(with("en", "time", &clock(1)), "2:05 PM");
    assert_eq!(with("en", "time", &clock(0)), "14:05");
    assert_eq!(with("de", "time", &clock(1)), "14:05");
    assert_eq!(with("ja", "time", &clock(1)), "14:05");
    for l in ["ja", "zh-CN"] {
        let march = with(l, "month-short", &[("month", arg(3))]);
        assert_eq!(march, "3月");
        assert_eq!(with(l, "date", &[("day", s("5")), ("month", s(&march)), ("year", s("2026"))]), "2026年3月5日");
    }
    assert_eq!(with("ja", "date-long", &[("weekday", s("木曜日")), ("day", s("5")), ("month", s("3月")), ("year", s("2026"))]), "2026年3月5日木曜日");
    assert_eq!(with("zh-CN", "size-bytes", &[("count", arg(1))]), "1 字节");
}

#[test]
fn the_macro_embeds_a_file_per_language() {
    assert_eq!(I18N.sources.iter().map(|(l, _)| *l).collect::<Vec<_>>(), LANGS);
}
