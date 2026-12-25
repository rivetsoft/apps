//! CardDAV (RFC 6352): finding an account's address books, and one address book's side of a
//! sync ([`crate::sync`]). Requests go through curl (`rivet_accounts::http`), the password on
//! curl's input.

use rivet_accounts::http::{Login, Resp, request};
use rivet_accounts::xml::{self, Node};

use crate::sync::{Remote, Sent};

const ETAGS: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:resourcetype/></d:prop></d:propfind>"#;

const FIND: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:carddav"><d:prop><d:resourcetype/><d:displayname/><d:current-user-principal/><c:addressbook-home-set/></d:prop></d:propfind>"#;

/// The server's answer to a PROPFIND, or why there isn't one.
fn multistatus(r: &Resp) -> Result<Node, String> {
    match r.status {
        207 => Ok(xml::parse(&r.body)),
        401 | 403 => Err(rivet_i18n::t!("login-refused").into()),
        404 => Err(rivet_i18n::t!("no-book-there").into()),
        s => Err(rivet_i18n::t!("server-answered-books", status = s.to_string())),
    }
}

/// The scheme and host of an address: `https://dav.example`.
fn origin(url: &str) -> &str {
    let start = url.find("://").map(|i| i + 3).unwrap_or(0);
    match url[start..].find('/') {
        Some(i) => &url[..start + i],
        None => url,
    }
}

/// `href` (a path on the server, or a whole address) made whole against `base`.
pub(crate) fn absolute(base: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        href.to_string()
    } else if href.starts_with('/') {
        format!("{}{href}", origin(base))
    } else {
        format!("{}/{href}", base.trim_end_matches('/'))
    }
}

/// An href from an address book's own listing, made whole on the book's own site. Contacts are
/// only ever fetched, changed and deleted where their address book is: an href that names
/// another site is read as its path there, so the account's password or token never goes to an
/// address a listing made up, and a server that names itself another way still syncs.
fn own_href(book: &str, href: &str) -> String {
    let url = absolute(book, href);
    let same = match (rivet_accounts::net::origin(&url), rivet_accounts::net::origin(book)) {
        (Some(a), Some(b)) => a == b,
        // A name this can't read (one not written in ASCII) is the same site only as written.
        _ => origin(&url).eq_ignore_ascii_case(origin(book)),
    };
    if same { url } else { format!("{}{}", origin(book), &url[origin(&url).len()..]) }
}

/// An address as compared: its path, decoded, without a trailing slash.
fn key(url: &str) -> String {
    let path = &url[origin(url).len()..];
    rivet_xdg::places::percent_decode(path.trim_end_matches('/'))
}

/// Address books as `(address, name)`, and the principal and home a server names.
type Found = (Vec<(String, String)>, Option<String>, Option<String>);

/// The address books at `url` (itself, or the ones in it), and where the server says the
/// account's principal and its address books' home are.
fn look(url: &str, login: &Login) -> Result<Found, String> {
    let r = request("PROPFIND", url, login, &[("Depth", "1"), ("Content-Type", "application/xml; charset=utf-8")], Some(FIND))?;
    let list = multistatus(&r)?;
    let mut books = Vec::new();
    let (mut principal, mut home) = (None, None);
    for r in list.all("response") {
        let Some(href) = r.text_of("href") else { continue };
        let whole = absolute(url, &href);
        if r.all("resourcetype").iter().any(|t| t.child("addressbook").is_some()) {
            let name = r.text_of("displayname").filter(|n| !n.is_empty()).unwrap_or_else(|| key(&whole).rsplit('/').next().unwrap_or("Contacts").to_string());
            books.push((if whole.ends_with('/') { whole } else { format!("{whole}/") }, name));
        }
        principal = principal.or_else(|| r.all("current-user-principal").first().and_then(|n| n.text_of("href")).map(|h| absolute(url, &h)));
        home = home.or_else(|| r.all("addressbook-home-set").first().and_then(|n| n.text_of("href")).map(|h| absolute(url, &h)));
    }
    Ok((books, principal, home))
}

/// An account's address books, as `(address, name)`: at the address given, else at the home
/// its principal names, else through `/.well-known/carddav`.
pub fn discover(url: &str, login: &Login) -> Result<Vec<(String, String)>, String> {
    let (mut books, mut principal, mut home) = look(url, login)?;
    if books.is_empty() && principal.is_none() && home.is_none() {
        let well = format!("{}/.well-known/carddav", origin(url));
        if let Ok(found) = look(&well, login) {
            (books, principal, home) = found;
        }
    }
    if books.is_empty()
        && home.is_none()
        && let Some(p) = &principal
    {
        home = look(p, login)?.2;
    }
    if books.is_empty()
        && let Some(h) = &home
    {
        books = look(h, login)?.0;
    }
    if books.is_empty() {
        return Err(rivet_i18n::t!("server-no-books").into());
    }
    Ok(books)
}

/// One address book on a CardDAV server. A contact's id is its address; its version, its ETag.
pub(crate) struct Dav<'a> {
    pub url: String,
    pub login: &'a Login,
}

impl Dav<'_> {
    fn etag_of(&self, href: &str) -> String {
        request("PROPFIND", href, self.login, &[("Depth", "0"), ("Content-Type", "application/xml; charset=utf-8")], Some(ETAGS)).ok().and_then(|r| xml::parse(&r.body).text_of("getetag")).unwrap_or_default()
    }
}

impl Remote for Dav<'_> {
    fn list(&mut self) -> Result<Vec<(String, String)>, String> {
        let r = request("PROPFIND", &self.url, self.login, &[("Depth", "1"), ("Content-Type", "application/xml; charset=utf-8")], Some(ETAGS))?;
        let list = multistatus(&r)?;
        let me = key(&self.url);
        let mut out = Vec::new();
        for r in list.all("response") {
            let Some(href) = r.text_of("href") else { continue };
            let whole = own_href(&self.url, &href);
            if key(&whole) == me || r.all("resourcetype").iter().any(|t| t.child("collection").is_some()) {
                continue;
            }
            out.push((whole, r.text_of("getetag").unwrap_or_default()));
        }
        Ok(out)
    }

    fn get(&mut self, id: &str) -> Result<Option<(String, String)>, String> {
        let r = request("GET", id, self.login, &[("Accept", "text/vcard")], None)?;
        if r.status == 404 || r.status == 410 {
            return Ok(None);
        }
        if !r.ok() {
            return Err(rivet_i18n::t!("server-answered-contact", status = r.status.to_string()));
        }
        let etag = r.header("ETag").map(str::to_string).unwrap_or_else(|| self.etag_of(id));
        Ok(Some((r.body, etag)))
    }

    fn put(&mut self, id: Option<&str>, file: &str, text: &str, version: &str) -> Result<Sent, String> {
        let href = match id {
            Some(h) => h.to_string(),
            None => format!("{}/{}", self.url.trim_end_matches('/'), rivet_xdg::places::percent_encode_path(std::path::Path::new(file))),
        };
        let cond = if id.is_some() && !version.is_empty() { ("If-Match", version) } else { ("If-None-Match", "*") };
        let r = request("PUT", &href, self.login, &[("Content-Type", "text/vcard; charset=utf-8"), cond], Some(text))?;
        if r.status == 412 {
            return Ok(Sent::Changed(href));
        }
        if id.is_some() && (r.status == 404 || r.status == 410) {
            return Ok(Sent::Gone);
        }
        if !r.ok() {
            return Err(rivet_i18n::t!("server-refused-change", status = r.status.to_string()));
        }
        let etag = r.header("ETag").map(str::to_string).unwrap_or_else(|| self.etag_of(&href));
        Ok(Sent::Done(href, etag))
    }

    fn delete(&mut self, id: &str, version: &str) -> Result<bool, String> {
        let cond: &[(&str, &str)] = if version.is_empty() { &[] } else { &[("If-Match", version)] };
        let r = request("DELETE", id, self.login, cond, None)?;
        if r.ok() || r.status == 404 || r.status == 410 {
            return Ok(true);
        }
        if r.status == 412 {
            return Ok(false);
        }
        Err(rivet_i18n::t!("server-refused-delete", status = r.status.to_string()))
    }

    fn file_for(&self, id: &str) -> String {
        let k = key(id);
        let last = k.rsplit('/').next().unwrap_or("contact");
        let safe: String = last.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.@".contains(c) { c } else { '_' }).collect();
        if safe.to_ascii_lowercase().ends_with(".vcf") { safe } else { format!("{safe}.vcf") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_made_whole_and_compared_by_path() {
        assert_eq!(absolute("https://dav.example/books/me/", "/books/me/a.vcf"), "https://dav.example/books/me/a.vcf");
        assert_eq!(absolute("https://dav.example/books/me/", "https://other.example/x"), "https://other.example/x");
        assert_eq!(key("https://dav.example/books/me/"), key("https://dav.example/books/me"));
        assert_eq!(key("https://dav.example/a%20b.vcf"), "/a b.vcf");
        let d = Dav { url: "https://dav.example/books/me/".into(), login: &Login::default() };
        assert_eq!(d.file_for("https://dav.example/books/me/Ada%20L.vcf"), "Ada_L.vcf");
        assert_eq!(d.file_for("https://dav.example/books/me/abc"), "abc.vcf");
    }

    #[test]
    fn a_listing_never_sends_the_sign_in_to_another_site() {
        let book = "https://dav.example/books/me/";
        assert_eq!(own_href(book, "/books/me/a.vcf"), "https://dav.example/books/me/a.vcf");
        assert_eq!(own_href(book, "https://DAV.example:443/books/me/a.vcf"), "https://DAV.example:443/books/me/a.vcf");
        for elsewhere in ["https://other.example/books/me/a.vcf", "http://dav.example/books/me/a.vcf", "https://dav.example:8443/books/me/a.vcf", "https://dav.example.other.example/books/me/a.vcf"] {
            assert_eq!(own_href(book, elsewhere), "https://dav.example/books/me/a.vcf", "{elsewhere}");
        }
        assert_eq!(own_href("https://bücher.example/me/", "https://bücher.example/me/a.vcf"), "https://bücher.example/me/a.vcf");
        assert_eq!(own_href("https://bücher.example/me/", "https://other.example/me/a.vcf"), "https://bücher.example/me/a.vcf");
        assert_eq!(own_href(book, "//other.example/a.vcf"), "https://dav.example//other.example/a.vcf", "a path, on the book's own site");
    }
}
