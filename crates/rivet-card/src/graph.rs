//! Microsoft contacts through Microsoft Graph, one address book's side of a sync
//! ([`crate::sync`]). A contact's id is Microsoft's; its version, the change key. Microsoft holds
//! a contact as JSON with a field for each kind of phone and address, made into a vCard here
//! and back; what it has no field for stays on this computer's card.

use rivet_accounts::http::{Login, request};
use rivet_accounts::oauth::encode;
use serde_json::{Value, json};

use crate::contact::{Address, Contact, Day, Labeled, Name};
use crate::sync::{Remote, Sent, hash, keep_unheld};

/// The signed-in person at Microsoft Graph; their contacts are under `/contacts`.
pub const GRAPH: &str = "https://graph.microsoft.com/v1.0/me";

/// Microsoft's contacts for one sign-in. `base` is where its contacts folder is.
pub(crate) struct Contacts<'a> {
    pub base: String,
    pub login: &'a Login,
}

impl Contacts<'_> {
    fn call(&self, method: &str, url: &str, body: Option<&Value>) -> Result<(u16, Value), String> {
        let body = body.map(Value::to_string);
        let r = request(method, url, self.login, &[("Accept", "application/json"), ("Content-Type", "application/json")], body.as_deref())?;
        if r.status == 401 {
            return Err(rivet_i18n::t!("microsoft-sign-in-refused").into());
        }
        Ok((r.status, serde_json::from_str(&r.body).unwrap_or(Value::Null)))
    }
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

/// The three addresses Microsoft keeps, and the kind each is.
const ADDRESSES: [(&str, &str); 3] = [("homeAddress", "home"), ("businessAddress", "work"), ("otherAddress", "")];

/// A Microsoft contact as a vCard, its UID made from its id.
pub(crate) fn to_vcard(m: &Value) -> String {
    let mut c = Contact::new();
    c.uid = uid_for(&s(m, "id"));
    c.name = Name { family: s(m, "surname"), given: s(m, "givenName"), additional: s(m, "middleName"), prefix: s(m, "title"), suffix: s(m, "generation") };
    c.formatted = s(m, "displayName");
    c.nickname = s(m, "nickName");
    c.emails = m["emailAddresses"].as_array().into_iter().flatten().map(|e| Labeled { value: s(e, "address"), ..Default::default() }).filter(|e| !e.value.is_empty()).collect();
    let phone = |v: &str, kind: &str| Labeled { value: v.to_string(), kinds: vec![kind.to_string()], ..Default::default() };
    if !s(m, "mobilePhone").is_empty() {
        c.phones.push(phone(&s(m, "mobilePhone"), "mobile"));
    }
    for (k, kind) in [("homePhones", "home"), ("businessPhones", "work")] {
        c.phones.extend(m[k].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v| !v.is_empty()).map(|v| phone(v, kind)));
    }
    for (k, kind) in ADDRESSES {
        let a = &m[k];
        let address = Address { street: s(a, "street"), locality: s(a, "city"), region: s(a, "state"), code: s(a, "postalCode"), country: s(a, "countryOrRegion"), kinds: if kind.is_empty() { Vec::new() } else { vec![kind.to_string()] }, ..Default::default() };
        if !address.is_empty() {
            c.addresses.push(address);
        }
    }
    (c.org, c.unit, c.title) = (s(m, "companyName"), s(m, "department"), s(m, "jobTitle"));
    let b = s(m, "birthday");
    if b.len() >= 10 {
        // 1604 is the year Outlook gives a birthday whose year isn't known.
        c.birthday = Day::parse(&b[..10]).map(|d| Day { year: d.year.filter(|y| *y != 1604), ..d });
    }
    c.notes = s(m, "personalNotes");
    c.write()
}

/// A vCard as a contact for Microsoft. Every field is named, empty when the card has none, so
/// a field taken out here is taken out there.
pub(crate) fn contact_of(text: &str) -> Option<Value> {
    let card = crate::vcard::parse(text).into_iter().find(|c| c.name == "VCARD")?;
    let c = Contact::from_card(card);
    let n = &c.name;
    let kind = |l: &Labeled, k: &str| l.kinds.iter().any(|x| x == k);
    let mobile = c.phones.iter().find(|p| kind(p, "mobile"));
    let home: Vec<&str> = c.phones.iter().filter(|p| kind(p, "home") && !kind(p, "mobile")).map(|p| p.value.as_str()).collect();
    let work: Vec<&str> = c.phones.iter().filter(|p| !kind(p, "home") && !mobile.is_some_and(|m| std::ptr::eq(m, *p))).map(|p| p.value.as_str()).collect();
    let mut v = json!({
        "givenName": n.given, "surname": n.family, "middleName": n.additional, "title": n.prefix, "generation": n.suffix,
        "displayName": c.formatted, "nickName": c.nickname,
        "emailAddresses": c.emails.iter().map(|e| json!({ "address": e.value, "name": c.formatted })).collect::<Vec<_>>(),
        "mobilePhone": mobile.map(|p| p.value.as_str()).unwrap_or(""),
        "homePhones": home, "businessPhones": work,
        "companyName": c.org, "department": c.unit, "jobTitle": c.title,
        "personalNotes": c.notes,
        "birthday": c.birthday.map(|d| format!("{:04}-{:02}-{:02}T00:00:00Z", d.year.unwrap_or(1604), d.month, d.day)),
    });
    let mut used = Vec::new();
    for (k, want) in ADDRESSES {
        let a = c.addresses.iter().enumerate().find(|(i, a)| !used.contains(i) && (want.is_empty() || a.kinds.iter().any(|x| x == want)));
        v[k] = match a {
            Some((i, a)) => {
                used.push(i);
                let street = [a.street.as_str(), a.extended.as_str(), a.po_box.as_str()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("\n");
                json!({ "street": street, "city": a.locality, "state": a.region, "postalCode": a.code, "countryOrRegion": a.country })
            }
            None => json!({}),
        };
    }
    Some(v)
}

/// The UID, and so the file name, of a contact that came from Microsoft.
fn uid_for(id: &str) -> String {
    format!("ms-{}", hash(id))
}

impl Remote for Contacts<'_> {
    fn list(&mut self) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        let mut url = format!("{}/contacts?$select=id,changeKey&$top=500", self.base);
        loop {
            let (status, v) = self.call("GET", &url, None)?;
            if status != 200 {
                return Err(rivet_i18n::t!("microsoft-answered-contacts", status = status.to_string()));
            }
            for c in v["value"].as_array().into_iter().flatten() {
                out.push((s(c, "id"), s(c, "changeKey")));
            }
            url = s(&v, "@odata.nextLink");
            if url.is_empty() {
                return Ok(out);
            }
        }
    }

    fn get(&mut self, id: &str) -> Result<Option<(String, String)>, String> {
        let (status, v) = self.call("GET", &format!("{}/contacts/{}", self.base, encode(id)), None)?;
        match status {
            200 => Ok(Some((to_vcard(&v), s(&v, "changeKey")))),
            404 => Ok(None),
            s => Err(rivet_i18n::t!("microsoft-answered-contact", status = s.to_string())),
        }
    }

    fn put(&mut self, id: Option<&str>, _file: &str, text: &str, _version: &str) -> Result<Sent, String> {
        let Some(c) = contact_of(text) else { return Ok(Sent::Gone) };
        let (status, v) = match id {
            None => self.call("POST", &format!("{}/contacts", self.base), Some(&c))?,
            Some(id) => self.call("PATCH", &format!("{}/contacts/{}", self.base, encode(id)), Some(&c))?,
        };
        match status {
            200 | 201 => Ok(Sent::Done(s(&v, "id"), s(&v, "changeKey"))),
            404 if id.is_some() => Ok(Sent::Gone),
            s => Err(rivet_i18n::t!("microsoft-refused-change", status = s.to_string())),
        }
    }

    fn delete(&mut self, id: &str, _version: &str) -> Result<bool, String> {
        let (status, _) = self.call("DELETE", &format!("{}/contacts/{}", self.base, encode(id)), None)?;
        if (200..300).contains(&status) || status == 404 { Ok(true) } else { Err(rivet_i18n::t!("microsoft-refused-delete", status = status.to_string())) }
    }

    fn file_for(&self, id: &str) -> String {
        crate::store::file_name(&uid_for(id))
    }

    fn fold(&self, here: Option<&str>, there: String) -> String {
        keep_unheld(here, there)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_round_trips_through_a_vcard() {
        let m = json!({
            "id": "AAMk1=", "changeKey": "k1",
            "givenName": "Ada", "surname": "Lovelace", "displayName": "Ada Lovelace",
            "emailAddresses": [{ "address": "ada@example.com", "name": "Ada Lovelace" }],
            "mobilePhone": "+1 555 0100", "homePhones": ["+1 555 0101"], "businessPhones": [],
            "homeAddress": { "street": "12 Mill Lane", "city": "London" }, "businessAddress": {}, "otherAddress": {},
            "companyName": "Analytical Engines", "jobTitle": "Analyst",
            "birthday": "1815-12-10T00:00:00Z", "personalNotes": "Met at the conference",
        });
        let card = to_vcard(&m);
        for l in ["FN:Ada Lovelace", "EMAIL:ada@example.com", "TEL;TYPE=CELL:+1 555 0100", "TEL;TYPE=HOME:+1 555 0101", "TITLE:Analyst", "BDAY:1815-12-10", "NOTE:Met at the conference"] {
            assert!(card.contains(l), "{l} isn't in {card}");
        }
        let mut back = contact_of(&card).unwrap();
        assert_eq!(back["mobilePhone"], "+1 555 0100");
        assert_eq!(back["homePhones"], json!(["+1 555 0101"]));
        assert_eq!(back["homeAddress"]["city"], "London");
        assert_eq!(back["businessAddress"], json!({}));
        back["id"] = json!("AAMk1=");
        assert_eq!(to_vcard(&back), card);
    }
}
