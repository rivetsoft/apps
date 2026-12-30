//! The Email portal's message as a `mailto:` link (RFC 6068), which the person's mail app opens
//! as a new message. Files to attach go as `attach` fields, which Thunderbird, Evolution and
//! other mail apps read; one that doesn't opens the message without them.

/// A message to start, as the app asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Message {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: Option<String>,
    pub body: Option<String>,
    /// Paths of files to attach.
    pub attachments: Vec<String>,
}

/// Every byte but the few a mailto field may hold as they are, written as %XX.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~!$'()*+;:@/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Whether an address can go in the link: one `@`, nothing that would start a new field.
fn address_ok(a: &str) -> bool {
    a.matches('@').count() == 1 && !a.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, ',' | '?' | '&' | '<' | '>'))
}

impl Message {
    pub fn mailto(&self) -> String {
        let list = |l: &[String]| l.iter().map(|a| a.trim()).filter(|a| address_ok(a)).map(encode).collect::<Vec<_>>().join(",");
        let mut fields = Vec::new();
        for (k, l) in [("cc", &self.cc), ("bcc", &self.bcc)] {
            let v = list(l);
            if !v.is_empty() {
                fields.push(format!("{k}={v}"));
            }
        }
        if let Some(s) = self.subject.as_deref().filter(|s| !s.is_empty()) {
            fields.push(format!("subject={}", encode(&s.replace(['\r', '\n'], " "))));
        }
        if let Some(b) = self.body.as_deref().filter(|b| !b.is_empty()) {
            // Lines end in CRLF in a mailto body.
            fields.push(format!("body={}", encode(&b.replace("\r\n", "\n").replace('\n', "\r\n"))));
        }
        for a in self.attachments.iter().filter(|a| a.starts_with('/')) {
            fields.push(format!("attach={}", encode(&super::ask::file_uri(std::path::Path::new(a)))));
        }
        let mut link = format!("mailto:{}", list(&self.to));
        if !fields.is_empty() {
            link.push('?');
            link.push_str(&fields.join("&"));
        }
        link
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_becomes_a_mailto_link() {
        let m = Message {
            to: vec!["sam@example.com".into(), "bad address@example.com".into(), "kim@example.com".into()],
            cc: vec!["lee@example.com".into()],
            bcc: vec![],
            subject: Some("Trip & photos".into()),
            body: Some("Hi,\nsee attached.".into()),
            attachments: vec!["/home/sam/Trip photo.jpg".into(), "relative.txt".into()],
        };
        assert_eq!(m.mailto(), "mailto:sam@example.com,kim@example.com?cc=lee@example.com&subject=Trip%20%26%20photos&body=Hi%2C%0D%0Asee%20attached.&attach=file:///home/sam/Trip%2520photo.jpg");
    }

    #[test]
    fn an_empty_message_is_a_bare_link() {
        assert_eq!(Message::default().mailto(), "mailto:");
        assert!(!address_ok("a@b.com?subject=x"));
    }
}
