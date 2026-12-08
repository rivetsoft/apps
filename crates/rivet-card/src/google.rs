//! Google contacts through the People API, one address book's side of a sync
//! ([`crate::sync`]). A contact's id is its resource name (`people/c123`); its version, its ETag.
//! Google holds a person as JSON, made into a vCard here and back; what it has no field for
//! stays on this computer's card.

use rivet_accounts::http::{Login, request};
use serde_json::{Value, json};

use crate::contact::{Address, Contact, Day, Labeled, Name};
use crate::sync::{Remote, Sent, hash, keep_unheld};

/// The People API.
pub const PEOPLE: &str = "https://people.googleapis.com/v1";

/// The fields read and written.
const FIELDS: &str = "names,nicknames,emailAddresses,phoneNumbers,addresses,organizations,birthdays,biographies";

/// Google's contacts for one sign-in. `base` is the API's address.
pub(crate) struct People<'a> {
    pub base: String,
    pub login: &'a Login,
}

impl People<'_> {
    fn call(&self, method: &str, url: &str, body: Option<&Value>) -> Result<(u16, Value), String> {
        let body = body.map(Value::to_string);
        let r = request(method, url, self.login, &[("Accept", "application/json"), ("Content-Type", "application/json")], body.as_deref())?;
        if r.status == 401 {
            return Err("Google didn't take the sign-in.".into());
        }
        if r.status == 403 {
            return Err("Google turned the contacts down: the client's project needs the People API turned on.".into());
        }
        Ok((r.status, serde_json::from_str(&r.body).unwrap_or(Value::Null)))
    }
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

fn first<'a>(v: &'a Value, k: &str) -> &'a Value {
    v[k].as_array().and_then(|a| a.first()).unwrap_or(&Value::Null)
}

fn kinds(t: &str) -> Vec<String> {
    match t.to_ascii_lowercase().as_str() {
        "" => Vec::new(),
        "mobile" => vec!["mobile".into()],
        other => vec![other.to_string()],
    }
}

/// A person from Google as a vCard, its UID made from its resource name.
pub(crate) fn to_vcard(p: &Value) -> String {
    let mut c = Contact::new();
    c.uid = uid_for(&s(p, "resourceName"));
    let n = first(p, "names");
    c.name = Name { family: s(n, "familyName"), given: s(n, "givenName"), additional: s(n, "middleName"), prefix: s(n, "honorificPrefix"), suffix: s(n, "honorificSuffix") };
    c.formatted = if n["unstructuredName"].is_string() { s(n, "unstructuredName") } else { s(n, "displayName") };
    c.nickname = s(first(p, "nicknames"), "value");
    let list = |k: &str| p[k].as_array().cloned().unwrap_or_default();
    c.emails = list("emailAddresses").iter().map(|e| Labeled { value: s(e, "value"), kinds: kinds(&s(e, "type")), ..Default::default() }).filter(|e| !e.value.is_empty()).collect();
    c.phones = list("phoneNumbers").iter().map(|e| Labeled { value: s(e, "value"), kinds: kinds(&s(e, "type")), ..Default::default() }).filter(|e| !e.value.is_empty()).collect();
    c.addresses = list("addresses")
        .iter()
        .map(|a| Address { po_box: s(a, "poBox"), extended: s(a, "extendedAddress"), street: s(a, "streetAddress"), locality: s(a, "city"), region: s(a, "region"), code: s(a, "postalCode"), country: s(a, "country"), kinds: kinds(&s(a, "type")), ..Default::default() })
        .filter(|a| !a.is_empty())
        .collect();
    let o = first(p, "organizations");
    (c.org, c.unit, c.title) = (s(o, "name"), s(o, "department"), s(o, "title"));
    let d = &first(p, "birthdays")["date"];
    if let (Some(m), Some(day)) = (d["month"].as_u64(), d["day"].as_u64()) {
        c.birthday = Some(Day { year: d["year"].as_i64().map(|y| y as i32), month: m as u32, day: day as u32 });
    }
    c.notes = s(first(p, "biographies"), "value");
    c.write()
}

fn type_of(l: &[String], label: &str) -> String {
    if !label.is_empty() { label.to_string() } else { l.first().cloned().unwrap_or_default() }
}

/// A vCard as a person for Google.
pub(crate) fn person_of(text: &str) -> Option<Value> {
    let card = crate::vcard::parse(text).into_iter().find(|c| c.name == "VCARD")?;
    let c = Contact::from_card(card);
    let n = &c.name;
    // The name as shown goes too, so one that isn't the parts in order (a nickname-like "Ada L.")
    // isn't lost.
    let name = json!({ "unstructuredName": c.formatted, "givenName": n.given, "familyName": n.family, "middleName": n.additional, "honorificPrefix": n.prefix, "honorificSuffix": n.suffix });
    let mut p = json!({
        "names": [name],
        "nicknames": if c.nickname.is_empty() { json!([]) } else { json!([{ "value": c.nickname }]) },
        "emailAddresses": c.emails.iter().map(|e| json!({ "value": e.value, "type": type_of(&e.kinds, &e.label) })).collect::<Vec<_>>(),
        "phoneNumbers": c.phones.iter().map(|e| json!({ "value": e.value, "type": type_of(&e.kinds, &e.label) })).collect::<Vec<_>>(),
        "addresses": c.addresses.iter().map(|a| json!({ "poBox": a.po_box, "extendedAddress": a.extended, "streetAddress": a.street, "city": a.locality, "region": a.region, "postalCode": a.code, "country": a.country, "type": type_of(&a.kinds, &a.label) })).collect::<Vec<_>>(),
        "organizations": if c.org.is_empty() && c.unit.is_empty() && c.title.is_empty() { json!([]) } else { json!([{ "name": c.org, "department": c.unit, "title": c.title }]) },
        "biographies": if c.notes.is_empty() { json!([]) } else { json!([{ "value": c.notes, "contentType": "TEXT_PLAIN" }]) },
        "birthdays": [],
    });
    if let Some(d) = c.birthday {
        let mut date = json!({ "month": d.month, "day": d.day });
        if let Some(y) = d.year {
            date["year"] = json!(y);
        }
        p["birthdays"] = json!([{ "date": date }]);
    }
    Some(p)
}

/// The UID, and so the file name, of a contact that came from Google.
fn uid_for(resource: &str) -> String {
    format!("google-{}", hash(resource))
}

impl Remote for People<'_> {
    fn list(&mut self) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        let mut page = String::new();
        loop {
            let more = if page.is_empty() { String::new() } else { format!("&pageToken={}", rivet_accounts::oauth::encode(&page)) };
            let (status, v) = self.call("GET", &format!("{}/people/me/connections?personFields=metadata&pageSize=1000{more}", self.base), None)?;
            if status != 200 {
                return Err(format!("Google answered {status} when asked for the contacts."));
            }
            for p in v["connections"].as_array().into_iter().flatten() {
                out.push((s(p, "resourceName"), s(p, "etag")));
            }
            page = s(&v, "nextPageToken");
            if page.is_empty() {
                return Ok(out);
            }
        }
    }

    fn get(&mut self, id: &str) -> Result<Option<(String, String)>, String> {
        let (status, v) = self.call("GET", &format!("{}/{id}?personFields={FIELDS}", self.base), None)?;
        match status {
            200 => Ok(Some((to_vcard(&v), s(&v, "etag")))),
            404 => Ok(None),
            s => Err(format!("Google answered {s} when asked for a contact.")),
        }
    }

    fn put(&mut self, id: Option<&str>, _file: &str, text: &str, version: &str) -> Result<Sent, String> {
        let Some(mut p) = person_of(text) else { return Ok(Sent::Gone) };
        let (status, v) = match id {
            None => self.call("POST", &format!("{}/people:createContact?personFields=metadata", self.base), Some(&p))?,
            Some(id) => {
                p["etag"] = json!(version);
                self.call("PATCH", &format!("{}/{id}:updateContact?updatePersonFields={FIELDS}&personFields=metadata", self.base), Some(&p))?
            }
        };
        match status {
            200 => Ok(Sent::Done(s(&v, "resourceName"), s(&v, "etag"))),
            404 if id.is_some() => Ok(Sent::Gone),
            // Its ETag is out of date: changed at Google since.
            400 | 409 if id.is_some() && v.to_string().contains("FAILED_PRECONDITION") => Ok(Sent::Changed(id.unwrap_or_default().to_string())),
            s => Err(format!("Google wouldn't take a change ({s}).")),
        }
    }

    fn delete(&mut self, id: &str, _version: &str) -> Result<bool, String> {
        let (status, _) = self.call("DELETE", &format!("{}/{id}:deleteContact", self.base), None)?;
        if status == 200 || status == 404 { Ok(true) } else { Err(format!("Google wouldn't delete a contact ({status}).")) }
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
    fn a_person_round_trips_through_a_vcard() {
        let p = json!({
            "resourceName": "people/c1", "etag": "e1",
            "names": [{ "givenName": "Ada", "familyName": "Lovelace", "displayName": "Ada Lovelace" }],
            "emailAddresses": [{ "value": "ada@example.com", "type": "work" }],
            "phoneNumbers": [{ "value": "+1 555 0100", "type": "mobile" }],
            "addresses": [{ "streetAddress": "12 Mill Lane", "city": "London", "type": "home" }],
            "organizations": [{ "name": "Analytical Engines", "title": "Analyst" }],
            "birthdays": [{ "date": { "month": 12, "day": 10 } }],
            "biographies": [{ "value": "Met at the conference" }],
        });
        let card = to_vcard(&p);
        for l in ["FN:Ada Lovelace", "N:Lovelace;Ada;;;", "EMAIL;TYPE=WORK:ada@example.com", "TITLE:Analyst", "ORG:Analytical Engines", "BDAY:--1210", "NOTE:Met at the conference"] {
            assert!(card.contains(l), "{l} isn't in {card}");
        }
        let back = person_of(&card).unwrap();
        assert_eq!(back["names"][0]["givenName"], "Ada");
        assert_eq!(back["emailAddresses"][0]["type"], "work");
        assert_eq!(back["phoneNumbers"][0]["type"], "mobile");
        assert_eq!(back["addresses"][0]["city"], "London");
        assert_eq!(back["birthdays"][0]["date"], json!({ "month": 12, "day": 10 }));
        assert_eq!(
            to_vcard(
                &json!({ "resourceName": "people/c1", "names": back["names"], "emailAddresses": back["emailAddresses"], "phoneNumbers": back["phoneNumbers"], "addresses": back["addresses"], "organizations": back["organizations"], "birthdays": back["birthdays"], "biographies": back["biographies"] })
            ),
            card
        );
    }
}
