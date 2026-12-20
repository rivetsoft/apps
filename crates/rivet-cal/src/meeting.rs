//! Where an event is held online: its meeting's link and service, the numbers to dial in, and
//! the block of joining instructions a service writes into the notes, so a window can show a
//! Join button and fold the block away. Nothing here changes the event.
//!
//! The link comes from the event's conference data first: Google's `X-GOOGLE-CONFERENCE`,
//! `CONFERENCE` (RFC 7986, which Rivet writes for Microsoft's online meetings) and Outlook's
//! `X-MICROSOFT-SKYPETEAMSMEETINGURL`. Without it, a known service's link in the place or the
//! notes, or a place that is only a web address.

use crate::event::Event;

/// A meeting service Rivet knows by its links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    GoogleMeet,
    Zoom,
    Teams,
    Webex,
    Jitsi,
    Whereby,
    GoTo,
    Chime,
    /// A web address that isn't one of the above.
    Other,
}

impl Service {
    /// Its name, as a Join button says it.
    pub fn name(self) -> &'static str {
        match self {
            Service::GoogleMeet => "Google Meet",
            Service::Zoom => "Zoom",
            Service::Teams => "Microsoft Teams",
            Service::Webex => "Webex",
            Service::Jitsi => "Jitsi Meet",
            Service::Whereby => "Whereby",
            Service::GoTo => "GoTo Meeting",
            Service::Chime => "Amazon Chime",
            Service::Other => "Meeting",
        }
    }

    /// The service a link joins a meeting on, or None for a link that isn't a meeting's (a
    /// service's help page, Zoom's list of local numbers).
    pub fn of(url: &str) -> Option<Service> {
        let rest = url.trim().strip_prefix("https://").or_else(|| url.trim().strip_prefix("http://"))?;
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        let host = host.rsplit('@').next().unwrap_or(host).split(':').next().unwrap_or(host).to_ascii_lowercase();
        let path = path.to_ascii_lowercase();
        let has_path = !path.trim_matches('/').is_empty();
        let under = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
        if host == "meet.google.com" {
            return (has_path && !path.starts_with("_meet")).then_some(Service::GoogleMeet);
        }
        if under("zoom.us") || under("zoomgov.com") {
            return ["j/", "w/", "my/", "s/", "wc/join", "wc/"].iter().any(|p| path.starts_with(p)).then_some(Service::Zoom);
        }
        if host == "teams.microsoft.com" || host == "teams.live.com" || host == "teams.microsoft.us" {
            return (path.contains("meetup-join") || path.starts_with("meet/") || path.contains("/meet/")).then_some(Service::Teams);
        }
        if under("webex.com") {
            return (path.contains("j.php") || path.starts_with("meet/") || path.contains("join") || path.contains("/meet/")).then_some(Service::Webex);
        }
        if host == "meet.jit.si" || host == "8x8.vc" || host.starts_with("jitsi.") {
            return has_path.then_some(Service::Jitsi);
        }
        if under("whereby.com") {
            return (has_path && !path.starts_with("information")).then_some(Service::Whereby);
        }
        if host == "meet.goto.com" || under("gotomeeting.com") || host == "gotomeet.me" {
            return has_path.then_some(Service::GoTo);
        }
        if host == "chime.aws" {
            return has_path.then_some(Service::Chime);
        }
        None
    }
}

/// A number to dial in on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dial {
    /// As written: `+1 234-567-8901`.
    pub number: String,
    /// Where it's for, as written beside it (`US`, `United States, Los Angeles`); may be empty.
    pub region: String,
    /// The PIN or meeting ID to enter, as written (`123 456 789#`); may be empty.
    pub pin: String,
    /// What to open to call it: `tel:` with the PIN after pauses, so a phone dials it too.
    pub uri: String,
}

/// An event's online meeting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meeting {
    pub url: String,
    pub service: Service,
    pub dial: Vec<Dial>,
}

/// Dial-in numbers kept at most (Zoom lists dozens).
const DIALS: usize = 3;

/// The web addresses in some text, in order: `https://…` up to a space, a quote or a bracket.
pub fn links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("http") {
        let tail = &rest[i..];
        let scheme = if tail.starts_with("https://") {
            8
        } else if tail.starts_with("http://") {
            7
        } else {
            0
        };
        if scheme == 0 {
            rest = &tail[4..];
            continue;
        }
        let end = tail.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '\\' | '^' | '`')).unwrap_or(tail.len());
        let url = tail[..end].trim_end_matches(['.', ',', ';', ':', '!', '?']).replace("&amp;", "&");
        if url.len() > scheme && !out.contains(&url) {
            out.push(url);
        }
        rest = &tail[end.max(scheme)..];
    }
    out
}

/// The event's meeting, if it has one.
pub fn of(ev: &Event) -> Option<Meeting> {
    let c = &ev.comp;
    let mut dial: Vec<Dial> = Vec::new();
    let mut url: Option<(String, Service)> = None;
    // Conference data: the link with video first, then any web link; phone numbers to dial.
    let mut found: Vec<(String, bool)> = Vec::new();
    for p in c.all("CONFERENCE") {
        let v = p.value.trim();
        let feature = p.param("FEATURE").unwrap_or("").to_ascii_uppercase();
        if let Some(tel) = v.strip_prefix("tel:") {
            if dial.len() < DIALS {
                dial.push(dial_of_uri(tel, p.param("LABEL").unwrap_or("")));
            }
        } else if v.starts_with("https://") || v.starts_with("http://") {
            found.push((v.to_string(), feature.contains("VIDEO")));
        }
    }
    found.sort_by_key(|(_, video)| !*video);
    for name in ["X-GOOGLE-CONFERENCE", "X-MICROSOFT-SKYPETEAMSMEETINGURL", "X-MICROSOFT-ONLINEMEETINGEXTERNALLINK"] {
        if let Some(p) = c.prop(name) {
            let v = p.value.trim();
            if v.starts_with("https://") {
                found.insert(0, (v.to_string(), true));
            }
        }
    }
    if let Some((u, _)) = found.first() {
        url = Some((u.clone(), Service::of(u).unwrap_or(Service::Other)));
    }
    // Else a known service's link in the place, then the notes; or a place that is a link.
    if url.is_none() {
        let known = |text: &str| links(text).into_iter().find_map(|u| Service::of(&u).map(|s| (u, s)));
        url = known(&ev.location).or_else(|| known(&ev.description));
        if url.is_none() {
            let place = ev.location.trim();
            if (place.starts_with("https://") || place.starts_with("http://")) && !place.contains(char::is_whitespace) {
                url = Some((place.to_string(), Service::Other));
            }
        }
    }
    let (url, service) = url?;
    // Numbers to dial from the joining instructions, when the conference data had none.
    if dial.is_empty() {
        let text = match fold(&ev.description) {
            Some((_, block, _)) => block,
            None => ev.description.clone(),
        };
        dial = dials_in(&text);
    }
    Some(Meeting { url, service, dial })
}

/// The digits of a phone number, with its `+`.
fn digits(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect()
}

/// A `tel:` URI's number and what follows it (`+12345678901,,123456789#`).
fn dial_of_uri(tel: &str, label: &str) -> Dial {
    let tel = tel.replace("%23", "#");
    let (number, pin) = match tel.find([',', ';']) {
        Some(i) => (&tel[..i], tel[i..].trim_start_matches([',', ';']).trim_start_matches("postd=").trim_start_matches("p=")),
        None => (tel.as_str(), ""),
    };
    let number = number.trim().to_string();
    Dial { uri: tel_uri(&number, pin), number, region: label.trim().to_string(), pin: pin.to_string() }
}

/// `tel:` for a number and a PIN dialed after it: `tel:+12345678901,,123456789%23`.
fn tel_uri(number: &str, pin: &str) -> String {
    let mut uri = format!("tel:{}", digits(number));
    let pin: String = pin.chars().filter(|c| c.is_ascii_digit() || matches!(c, '#' | '*' | ',')).collect();
    if !pin.is_empty() {
        if !pin.starts_with(',') {
            uri.push_str(",,");
        }
        uri.push_str(&pin);
    }
    uri.replace('#', "%23")
}

/// Where a phone number starts in a line (`+1 234-567-8901`) and its length in bytes: a `+`,
/// then digits, spaces, dashes, dots and brackets, with 8 to 15 digits.
fn phone_in(line: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(i) = line[from..].find('+').map(|i| i + from) {
        let mut end = i + 1;
        let mut count = 0;
        for (k, ch) in line[i + 1..].char_indices() {
            if ch.is_ascii_digit() {
                count += 1;
                end = i + 1 + k + 1;
            } else if !matches!(ch, ' ' | '-' | '.' | '(' | ')') {
                break;
            }
        }
        if (8..=15).contains(&count) {
            return Some((i, end - i));
        }
        from = i + 1;
    }
    None
}

/// The PIN a line or its instructions give: after `PIN:`, `Conference ID:` or `Meeting ID:`.
fn pin_after(text: &str, labels: &[&str]) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for l in labels {
        if let Some(i) = lower.find(l) {
            let rest = text[i + l.len()..].trim_start_matches([':', ' ']);
            let pin: String = rest.chars().take_while(|c| c.is_ascii_digit() || matches!(c, ' ' | '#')).collect();
            let pin = pin.trim().to_string();
            if pin.chars().filter(char::is_ascii_digit).count() >= 4 {
                return Some(pin);
            }
        }
    }
    None
}

/// Numbers to dial in on, from joining instructions: Google's `Or dial: (US) +1 … PIN: …#`,
/// Teams' `+1 …,,123#<tel:…>   United States` with its `Phone conference ID`, Zoom's
/// one-tap lines. Each number once, three at most.
pub fn dials_in(text: &str) -> Vec<Dial> {
    let shared = pin_after(text, &["phone conference id", "conference id", "pin"]);
    let mut out: Vec<Dial> = Vec::new();
    for line in text.lines() {
        let Some((at, len)) = phone_in(line) else { continue };
        let number = line[at..at + len].trim().to_string();
        if out.iter().any(|d| digits(&d.number) == digits(&number)) {
            continue;
        }
        let after = &line[at + len..];
        // Pauses and the PIN straight after the number, as one-tap lines have it.
        let tap: String = after.chars().take_while(|c| c.is_ascii_digit() || matches!(c, ',' | '#' | '*')).collect();
        let tap = if tap.starts_with(',') && tap.chars().any(|c| c.is_ascii_digit()) { tap } else { String::new() };
        let rest = after[tap.len()..].split_once('>').map(|(_, r)| r).filter(|_| after[tap.len()..].trim_start().starts_with("<tel:")).unwrap_or(&after[tap.len()..]);
        let pin = pin_after(line, &["pin"]).or_else(|| tap.split(',').find(|p| !p.is_empty()).map(str::to_string)).or_else(|| shared.clone()).unwrap_or_default();
        // Where it's for: in brackets before it (`(US)`), else the words after it.
        let before = line[..at].trim_end();
        let region = match before.strip_suffix(')').and_then(|b| b.rsplit_once('(')) {
            Some((_, r)) => r.trim().to_string(),
            None => rest.split(" PIN").next().unwrap_or("").trim().trim_start_matches(['-', ':', ' ']).trim().to_string(),
        };
        let region = if region.len() > 40 { String::new() } else { region };
        let uri = if tap.is_empty() { tel_uri(&number, &pin) } else { tel_uri(&number, &tap) };
        out.push(Dial { number, region, pin, uri });
        if out.len() >= DIALS {
            break;
        }
    }
    out
}

/// A line that fences a service's instructions: Google's `-::~:~::~:~…::-`, Teams' row of
/// underscores, Zoom's `──────────`. HTML tags on it are ignored.
fn is_fence(line: &str) -> bool {
    let mut text = String::new();
    let mut tag = false;
    for ch in line.chars() {
        match ch {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => text.push(c),
            _ => {}
        }
    }
    let t = text.replace("&nbsp;", "");
    let t = t.trim();
    t.chars().count() >= 10 && t.chars().all(|c| matches!(c, '-' | ':' | '~' | '_' | '─' | '━' | '=' | '—' | '*' | '.'))
}

/// Words a block of joining instructions has, one of which marks it as one.
const JOINING: &[&str] = &["meet.google.com", "zoom.us", "teams.microsoft.com", "teams.live.com", "webex.com", "meet.jit.si", "whereby.com", "gotomeeting", "meet.goto.com", "chime.aws", "join with", "join zoom", "join the meeting", "microsoft teams", "dial", "meeting id"];

/// The notes split around a service's joining instructions: what comes before the block, the
/// block itself (fences left out), and what comes after. None when there's no fenced block
/// with a meeting in it. The text is only read: `before + block + after` is not the notes.
pub fn fold(notes: &str) -> Option<(String, String, String)> {
    let text = notes.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut i = 0;
    while i < lines.len() {
        if is_fence(lines[i]) {
            let close = (i + 1..lines.len()).find(|&k| is_fence(lines[k]));
            let end = close.unwrap_or(lines.len());
            let block = lines[i + 1..end].join("\n");
            let lower = block.to_ascii_lowercase();
            if JOINING.iter().any(|w| lower.contains(w)) {
                let before = lines[..i].join("\n").trim_end().to_string();
                let after = if end < lines.len() { lines[end + 1..].join("\n").trim().to_string() } else { String::new() };
                return Some((before, block.trim().to_string(), after));
            }
            if let Some(c) = close {
                i = c + 1;
                continue;
            }
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(text: &str) -> Event {
        Event::from_component(&crate::ics::parse(text).remove(0)).unwrap()
    }

    pub(crate) const GOOGLE: &str = "BEGIN:VEVENT\r\nUID:prod@google.com\r\nSUMMARY:Production Meeting\r\nDTSTART:20261218T134500Z\r\nDTEND:20261218T140000Z\r\nRRULE:FREQ=WEEKLY;BYDAY=TH\r\nX-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij\r\nDESCRIPTION:Agenda in the doc.\\n\\n-::~:~::~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~::~:~::-\\nJoin with Google Meet: https://meet.google.com/abc-defg-hij\\nOr dial: (US) +1 234-567-8901 PIN: 123456789#\\nMore phone numbers: https://tel.meet/abc-defg-hij?pin=123456789\\n\\nLearn more about Meet at: https://support.google.com/a/users/answer/9282720\\n\\nPlease do not edit this section.\\n-::~:~::~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~::~:~::-\r\nEND:VEVENT\r\n";

    #[test]
    fn google_meet_from_its_conference_data() {
        let ev = event(GOOGLE);
        let m = of(&ev).unwrap();
        assert_eq!(m.url, "https://meet.google.com/abc-defg-hij");
        assert_eq!(m.service, Service::GoogleMeet);
        assert_eq!(m.dial.len(), 1);
        assert_eq!(m.dial[0].number, "+1 234-567-8901");
        assert_eq!(m.dial[0].region, "US");
        assert_eq!(m.dial[0].pin, "123456789#");
        assert_eq!(m.dial[0].uri, "tel:+12345678901,,123456789%23");
        let (before, block, after) = fold(&ev.description).unwrap();
        assert_eq!(before, "Agenda in the doc.");
        assert!(block.starts_with("Join with Google Meet"));
        assert!(block.ends_with("Please do not edit this section."));
        assert_eq!(after, "");
    }

    #[test]
    fn google_meet_without_conference_data_is_found_in_the_notes() {
        let ev = event(&GOOGLE.replace("X-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij\r\n", ""));
        let m = of(&ev).unwrap();
        assert_eq!((m.url.as_str(), m.service), ("https://meet.google.com/abc-defg-hij", Service::GoogleMeet));
        assert_eq!(m.dial[0].pin, "123456789#");
    }

    pub(crate) const TEAMS: &str = "BEGIN:VEVENT\r\nUID:teams@example.com\r\nSUMMARY:Quarterly review\r\nDTSTART:20261218T150000Z\r\nDTEND:20261218T160000Z\r\nLOCATION:Microsoft Teams Meeting\r\nDESCRIPTION:Numbers first.\\n________________________________________________________________________________\\nMicrosoft Teams meeting\\nJoin on your computer, mobile app or room device\\nClick here to join the meeting<https://teams.microsoft.com/l/meetup-join/19%3ameeting_NjA2%40thread.v2/0?context=%7b%22Tid%22%3a%22x%22%7d>\\nMeeting ID: 123 456 789 012\\nPasscode: abc123\\nDownload Teams<https://www.microsoft.com/en-us/microsoft-teams/download-app> | Join on the web<https://www.microsoft.com/microsoft-teams/join-a-meeting>\\nOr call in (audio only)\\n+1 323-555-0100\\,\\,123456789#<tel:+13235550100\\,\\,123456789#>   United States\\, Los Angeles\\nPhone Conference ID: 123 456 789#\\nFind a local number<https://dialin.teams.microsoft.com/abc> | Reset PIN<https://dialin.teams.microsoft.com/usp/pstnconferencing>\\nLearn More<https://aka.ms/JoinTeamsMeeting> | Meeting options<https://teams.microsoft.com/meetingOptions/?organizerId=x>\\n________________________________________________________________________________\r\nEND:VEVENT\r\n";

    #[test]
    fn teams_from_its_notes() {
        let ev = event(TEAMS);
        let m = of(&ev).unwrap();
        assert_eq!(m.service, Service::Teams);
        assert!(m.url.starts_with("https://teams.microsoft.com/l/meetup-join/19%3ameeting_NjA2%40thread.v2/0?context="), "{}", m.url);
        assert_eq!(m.dial.len(), 1);
        assert_eq!(m.dial[0].number, "+1 323-555-0100");
        assert_eq!(m.dial[0].pin, "123456789#");
        assert_eq!(m.dial[0].region, "United States, Los Angeles");
        assert_eq!(m.dial[0].uri, "tel:+13235550100,,123456789%23");
        let (before, _, _) = fold(&ev.description).unwrap();
        assert_eq!(before, "Numbers first.");
    }

    #[test]
    fn teams_from_conference_data_rivet_wrote_for_microsoft() {
        let text = "BEGIN:VEVENT\r\nUID:t\r\nDTSTART:20261218T150000Z\r\nCONFERENCE;VALUE=URI;FEATURE=AUDIO,VIDEO;LABEL=Microsoft Teams:https://teams.microsoft.com/l/meetup-join/abc\r\nCONFERENCE;VALUE=URI;FEATURE=PHONE;LABEL=United States:tel:+13235550100,,123456789#\r\nEND:VEVENT\r\n";
        let m = of(&event(text)).unwrap();
        assert_eq!((m.url.as_str(), m.service), ("https://teams.microsoft.com/l/meetup-join/abc", Service::Teams));
        assert_eq!(m.dial, vec![Dial { number: "+13235550100".into(), region: "United States".into(), pin: "123456789#".into(), uri: "tel:+13235550100,,123456789%23".into() }]);
    }

    pub(crate) const ZOOM: &str = "BEGIN:VEVENT\r\nUID:zoom@example.com\r\nSUMMARY:Design crit\r\nDTSTART:20261219T170000Z\r\nDTEND:20261219T173000Z\r\nLOCATION:https://us02web.zoom.us/j/81234567890?pwd=abc\r\nDESCRIPTION:──────────\\nSam is inviting you to a scheduled Zoom meeting.\\n\\nJoin Zoom Meeting\\nhttps://us02web.zoom.us/j/81234567890?pwd=abc\\n\\nMeeting ID: 812 3456 7890\\nPasscode: 123456\\n\\n---\\n\\nOne tap mobile\\n+16465588656\\,\\,81234567890#\\,\\,\\,\\,*123456# US (New York)\\n+16469313860\\,\\,81234567890#\\,\\,\\,\\,*123456# US\\n\\n---\\n\\nFind your local number: https://us02web.zoom.us/u/kabc\\n──────────\r\nEND:VEVENT\r\n";

    #[test]
    fn zoom_from_its_place() {
        let ev = event(ZOOM);
        let m = of(&ev).unwrap();
        assert_eq!((m.url.as_str(), m.service), ("https://us02web.zoom.us/j/81234567890?pwd=abc", Service::Zoom));
        assert_eq!(m.dial.len(), 2);
        assert_eq!(m.dial[0].number, "+16465588656");
        assert_eq!(m.dial[0].region, "US (New York)");
        assert_eq!(m.dial[0].uri, "tel:+16465588656,,81234567890%23,,,,*123456%23");
        assert_eq!(m.dial[0].pin, "81234567890#");
        let (before, block, _) = fold(&ev.description).unwrap();
        assert_eq!(before, "");
        assert!(block.contains("Join Zoom Meeting"));
    }

    #[test]
    fn services_by_their_links() {
        let cases = [
            ("https://meet.google.com/abc-defg-hij", Some(Service::GoogleMeet)),
            ("https://support.google.com/a/users/answer/9282720", None),
            ("https://company.zoom.us/my/sam", Some(Service::Zoom)),
            ("https://us02web.zoom.us/u/kabc", None),
            ("https://teams.live.com/meet/9876", Some(Service::Teams)),
            ("https://teams.microsoft.com/meetingOptions/?x", None),
            ("https://acme.webex.com/acme/j.php?MTID=m1", Some(Service::Webex)),
            ("https://meet.jit.si/RivetStandup", Some(Service::Jitsi)),
            ("https://whereby.com/rivet", Some(Service::Whereby)),
            ("https://meet.goto.com/123456789", Some(Service::GoTo)),
            ("https://example.org/agenda", None),
        ];
        for (url, want) in cases {
            assert_eq!(Service::of(url), want, "{url}");
        }
    }

    #[test]
    fn a_place_that_is_a_link_is_a_meeting_and_an_event_without_one_has_none() {
        let m = of(&event("BEGIN:VEVENT\r\nUID:x\r\nDTSTART:20261218T150000Z\r\nLOCATION:https://meet.example.org/rivet\r\nEND:VEVENT\r\n")).unwrap();
        assert_eq!((m.url.as_str(), m.service), ("https://meet.example.org/rivet", Service::Other));
        let none = event("BEGIN:VEVENT\r\nUID:y\r\nDTSTART:20261218T150000Z\r\nLOCATION:Room 4\r\nDESCRIPTION:Slides: https://example.org/deck\r\nEND:VEVENT\r\n");
        assert_eq!(of(&none), None);
        assert_eq!(fold(&none.description), None);
    }

    #[test]
    fn links_in_text_and_html() {
        assert_eq!(links("See <a href=\"https://a.example/x?y=1&amp;z=2\">this</a>, and https://b.example/p."), vec!["https://a.example/x?y=1&z=2".to_string(), "https://b.example/p".to_string()]);
    }
}
