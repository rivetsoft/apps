//! Sign-ins shared between the Rivet apps. When Rivet Calendar or Rivet Mail signs in to a Google
//! or Microsoft account, the sign-in is kept here under the provider and the address, with every
//! scope it was given; the other app finds it, and uses it when it covers what that app needs.
//! Signing in again from the second app adds that app's scopes to the same grant (see `oauth`),
//! so the person has one sign-in per account for both.
//!
//! The list is in `~/.config/rivet-accounts/sign-ins` (`[id]` then `key=value` lines); the
//! refresh token is in the keyring (`service=rivet-accounts sign-in=ID kind=token`), with a client
//! secret of the person's own beside it (`kind=client-secret`). `apps=` lists the apps using
//! it; when the last one lets go, it's removed and its secrets cleared.

use std::path::PathBuf;

use crate::error::{Error, ErrorKind};
use crate::oauth::{self, Client, Provider, Service, Tokens};

/// A sign-in to an account at Google or Microsoft.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignIn {
    /// `google:rivet@example.org`: the provider and the address, lower case.
    pub id: String,
    pub provider: Option<Provider>,
    /// The address signed in to.
    pub user: String,
    /// The client ID it signs in with when it's someone's own; empty for Rivet's.
    pub client: String,
    /// Every scope granted, as the provider names them.
    pub scopes: Vec<String>,
    /// The apps using it (`calendar`, `mail`).
    pub apps: Vec<Service>,
}

impl SignIn {
    /// Whether its grant covers what `service` asks for.
    pub fn covers(&self, service: Service) -> bool {
        let Some(p) = self.provider else { return false };
        if service == Service::Rivets {
            // Reading calendars is all Riveting asks, and Rivet Calendar's grant already reads
            // them, so either sign-in serves a Rivet.
            let reads = ["https://www.googleapis.com/auth/calendar.readonly", "https://www.googleapis.com/auth/calendar", "Calendars.Read", "Calendars.ReadWrite"];
            return self.scopes.iter().any(|g| reads.contains(&g.as_str()));
        }
        service.scope(p).split_whitespace().all(|s| self.scopes.iter().any(|g| g == s))
    }
}

/// The id for an account at a provider.
pub fn id_for(p: Provider, user: &str) -> String {
    format!("{}:{}", p.key(), user.trim().to_lowercase())
}

/// Where the list is.
fn path() -> PathBuf {
    crate::dir().join("sign-ins")
}

/// The sign-ins in a file's text.
pub fn parse(text: &str) -> Vec<SignIn> {
    let mut out: Vec<SignIn> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push(SignIn { id: id.to_string(), ..Default::default() });
        } else if let (Some(s), Some((k, v))) = (out.last_mut(), line.split_once('=')) {
            let v = v.trim();
            match k.trim() {
                "provider" => s.provider = Provider::from_key(v),
                "user" => s.user = v.to_string(),
                "client" => s.client = v.to_string(),
                "scopes" => s.scopes = v.split_whitespace().map(String::from).collect(),
                "apps" => s.apps = v.split(',').filter_map(|a| Service::from_key(a.trim())).collect(),
                _ => {}
            }
        }
    }
    out.retain(|s| s.provider.is_some() && !s.user.is_empty());
    out
}

/// The file's text for these sign-ins.
pub fn text(list: &[SignIn]) -> String {
    list.iter()
        .map(|s| {
            let client = if s.client.is_empty() { String::new() } else { format!("client={}\n", s.client) };
            let apps: Vec<&str> = s.apps.iter().map(|a| a.key()).collect();
            format!("[{}]\nprovider={}\nuser={}\n{client}scopes={}\napps={}\n\n", s.id, s.provider.map(Provider::key).unwrap_or(""), s.user, s.scopes.join(" "), apps.join(","))
        })
        .collect()
}

pub fn list() -> Vec<SignIn> {
    parse(&std::fs::read_to_string(path()).unwrap_or_default())
}

fn save(list: &[SignIn]) -> Result<(), String> {
    crate::write_atomic(&path(), &text(list)).map_err(|e| format!("Couldn't save the sign-in: {e}"))?;
    crate::store::touch();
    Ok(())
}

/// The sign-in for an account, if any app has one.
pub fn find(p: Provider, user: &str) -> Option<SignIn> {
    let id = id_for(p, user);
    list().into_iter().find(|s| s.id == id)
}

fn token_attrs(id: &str) -> [(&str, &str); 3] {
    [("service", "rivet-accounts"), ("sign-in", id), ("kind", "token")]
}

fn secret_attrs(id: &str) -> [(&str, &str); 3] {
    [("service", "rivet-accounts"), ("sign-in", id), ("kind", "client-secret")]
}

/// What a new sign-in makes of the one already kept for the account: the scopes add up when it
/// signed in as the same app (a grant only grows), and start again for another client.
pub fn merged(old: Option<&SignIn>, p: Provider, user: &str, client: &str, service: Service) -> SignIn {
    merged_for(old, p, user, client, &[service], Some(service))
}

/// As [`merged`], for a sign-in that asked for every service in `services` at once (the Accounts
/// page's), used by `app` when an app made it.
pub fn merged_for(old: Option<&SignIn>, p: Provider, user: &str, client: &str, services: &[Service], app: Option<Service>) -> SignIn {
    let mut s = SignIn { id: id_for(p, user), provider: Some(p), user: user.trim().to_string(), client: client.to_string(), scopes: Vec::new(), apps: Vec::new() };
    if let Some(o) = old.filter(|o| o.client == client) {
        s.scopes = o.scopes.clone();
        s.apps = o.apps.clone();
    }
    for sc in services.iter().flat_map(|sv| sv.scope(p).split_whitespace()) {
        if !s.scopes.iter().any(|g| g == sc) {
            s.scopes.push(sc.to_string());
        }
    }
    if let Some(a) = app
        && !s.apps.contains(&a)
    {
        s.apps.push(a);
    }
    s
}

/// Keep a sign-in `service`'s app just made: its refresh token in the keyring, replacing an older
/// one for the account (the newer grant holds everything the older did).
pub fn keep(p: Provider, user: &str, client: &Client, own: bool, service: Service, tokens: &Tokens) -> Result<SignIn, String> {
    keep_for(p, user, client, own, &[service], Some(service), tokens)
}

/// Keep a sign-in that asked for every service in `services`, used by `app` when an app made it
/// (none when the Online Accounts page did). A sign-in with the person's own app keeps that app as theirs
/// for the provider too, so the next sign-in, in any Rivet app, uses it.
pub fn keep_for(p: Provider, user: &str, client: &Client, own: bool, services: &[Service], app: Option<Service>, tokens: &Tokens) -> Result<SignIn, String> {
    let mut all = list();
    let id = id_for(p, user);
    let pos = all.iter().position(|s| s.id == id);
    let s = merged_for(pos.map(|i| &all[i]), p, user, if own { &client.id } else { "" }, services, app);
    if own && crate::clients::get(p).is_none_or(|c| c.id != client.id) {
        crate::clients::set(p, client)?;
    }
    crate::store::unremove(&id);
    rivet_xdg::keyring::store(&format!("Rivet sign-in for {}", s.user), &token_attrs(&id), &tokens.refresh)?;
    if own && !client.secret.is_empty() {
        rivet_xdg::keyring::store(&format!("Rivet client secret for {}", s.user), &secret_attrs(&id), &client.secret)?;
    }
    for sv in services {
        oauth::remember(&cache_key(&id, *sv), tokens);
    }
    match pos {
        Some(i) => all[i] = s.clone(),
        None => all.push(s.clone()),
    }
    save(&all)?;
    Ok(s)
}

fn cache_key(id: &str, service: Service) -> String {
    format!("sign-in:{id}:{}", service.key())
}

/// The app a sign-in signs in as: the person's own, or Rivet's.
pub fn client_of(s: &SignIn, p: Provider) -> Result<Client, String> {
    if s.client.is_empty() {
        return p.builtin().ok_or_else(|| format!("This build has no {} client ID: remove the account and add it again with your own.", p.name()));
    }
    Ok(crate::clients::resolve(p, &s.client, rivet_xdg::keyring::lookup(&secret_attrs(&s.id))))
}

/// The refresh token kept for a sign-in, for handing it to a server the person opted in to.
pub fn refresh_token(s: &SignIn) -> Option<String> {
    rivet_xdg::keyring::lookup(&token_attrs(&s.id))
}

/// A person's own client secret kept beside a sign-in.
pub fn client_secret(s: &SignIn) -> Option<String> {
    rivet_xdg::keyring::lookup(&secret_attrs(&s.id)).filter(|s| !s.is_empty())
}

/// A current access token from a sign-in, for `service`.
pub fn access(s: &SignIn, service: Service) -> Result<String, Error> {
    let p = s.provider.ok_or("This sign-in has no provider.")?;
    let client = client_of(s, p)?;
    let refresh = rivet_xdg::keyring::lookup(&token_attrs(&s.id)).ok_or_else(|| Error::new(ErrorKind::NotSignedIn, "It isn't signed in: remove the account and add it again."))?;
    let id = s.id.clone();
    let user = s.user.clone();
    oauth::access_token(&cache_key(&s.id, service), p, &client, service, &refresh, |new| {
        let _ = rivet_xdg::keyring::store(&format!("Rivet sign-in for {user}"), &token_attrs(&id), new);
    })
}

/// `service`'s app starts using a sign-in another app made, so it stays until both let go.
pub fn adopt(id: &str, service: Service) -> Result<(), String> {
    let mut all = list();
    let s = all.iter_mut().find(|s| s.id == id).ok_or("That sign-in is gone.")?;
    if !s.apps.contains(&service) {
        s.apps.push(service);
    }
    save(&all)
}

/// `service`'s app takes up a sign-in another app made. When its grant doesn't reach what
/// `service` needs yet, the browser opens to add `service`'s scopes to it
/// ([`oauth::sign_in_adding`]): the same sign-in, grown, never a second one for the account.
pub fn grow(s: &SignIn, service: Service, cancel: &std::sync::atomic::AtomicBool) -> Result<SignIn, String> {
    if s.covers(service) {
        adopt(&s.id, service)?;
        return list().into_iter().find(|x| x.id == s.id).ok_or_else(|| "That sign-in is gone.".to_string());
    }
    let p = s.provider.ok_or("This sign-in has no provider.")?;
    let client = client_of(s, p)?;
    let tokens = oauth::sign_in_adding(p, &client, service, &s.scopes, cancel)?;
    if !tokens.email.is_empty() && !tokens.email.eq_ignore_ascii_case(&s.user) {
        return Err(format!("That was {}, not {}. Sign in as {} to add it.", tokens.email, s.user, s.user));
    }
    keep(p, &s.user, &client, !s.client.is_empty(), service, &tokens)
}

/// Sign in to an account again in the browser, as the same app and asking for everything it was
/// granted, after the provider signed it out. Every app using it carries on.
pub fn reconnect(s: &SignIn, cancel: &std::sync::atomic::AtomicBool) -> Result<SignIn, String> {
    let p = s.provider.ok_or("This sign-in has no provider.")?;
    let client = client_of(s, p)?;
    let service = s.apps.first().copied().unwrap_or(Service::Calendar);
    for sv in crate::store::SERVICES {
        forget(s, sv);
    }
    let tokens = oauth::sign_in_adding(p, &client, service, &s.scopes, cancel)?;
    if !tokens.email.is_empty() && !tokens.email.eq_ignore_ascii_case(&s.user) {
        return Err(format!("That was {}, not {}. Sign in as {} to reconnect it.", tokens.email, s.user, s.user));
    }
    let granted: Vec<Service> = crate::store::SERVICES.into_iter().filter(|sv| s.covers(*sv)).collect();
    keep_for(p, &s.user, &client, !s.client.is_empty(), &granted, None, &tokens)
}

/// Remove a sign-in for every app, with its secrets.
pub(crate) fn remove(id: &str) -> Result<(), String> {
    let mut all = list();
    if let Some(s) = all.iter().find(|s| s.id == id) {
        for sv in crate::store::SERVICES {
            forget(s, sv);
        }
    }
    rivet_xdg::keyring::clear(&token_attrs(id));
    rivet_xdg::keyring::clear(&secret_attrs(id));
    all.retain(|s| s.id != id);
    save(&all)
}

/// Forget a sign-in's access token for `service` (the server turned it down).
pub fn forget(s: &SignIn, service: Service) {
    oauth::forget(&cache_key(&s.id, service));
}

/// `service`'s app stops using a sign-in; the last one to let go removes it.
pub fn release(p: Provider, user: &str, service: Service) {
    let mut all = list();
    let id = id_for(p, user);
    let Some(i) = all.iter().position(|s| s.id == id) else { return };
    all[i].apps.retain(|a| *a != service);
    if all[i].apps.is_empty() {
        rivet_xdg::keyring::clear(&token_attrs(&id));
        rivet_xdg::keyring::clear(&secret_attrs(&id));
        all.remove(i);
    }
    let _ = save(&all);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_round_trips_and_skips_what_it_doesnt_know() {
        let s = SignIn { id: "google:rivet@example.org".into(), provider: Some(Provider::Google), user: "rivet@example.org".into(), client: String::new(), scopes: vec!["openid".into(), "https://mail.google.com/".into()], apps: vec![Service::Mail] };
        let t = text(std::slice::from_ref(&s));
        assert_eq!(parse(&t), vec![s]);
        assert_eq!(parse("[x]\nprovider=nowhere\nuser=a\n\n[y]\nprovider=google\n"), Vec::new());
        assert_eq!(parse("[google:a@b]\nprovider=google\nuser=a@b\nfuture=1\napps=mail,later\n")[0].apps, vec![Service::Mail]);
    }

    #[test]
    fn a_second_app_adds_to_the_grant() {
        let mail = merged(None, Provider::Google, "Rivet@Example.org", "", Service::Mail);
        assert_eq!(mail.id, "google:rivet@example.org");
        assert!(mail.covers(Service::Mail) && !mail.covers(Service::Calendar));
        let both = merged(Some(&mail), Provider::Google, "rivet@example.org", "", Service::Calendar);
        assert!(both.covers(Service::Mail) && both.covers(Service::Calendar));
        assert_eq!(both.apps, vec![Service::Mail, Service::Calendar]);
        // Another client's grant is a different grant: only what it asked for.
        let own = merged(Some(&both), Provider::Google, "rivet@example.org", "mine.apps.googleusercontent.com", Service::Calendar);
        assert!(own.covers(Service::Calendar) && !own.covers(Service::Mail));
        let rivets = merged(None, Provider::Google, "rivet@example.org", "", Service::Rivets);
        assert!(rivets.covers(Service::Rivets) && !rivets.covers(Service::Calendar), "reading calendars isn't Rivet Calendar's grant");
        assert!(both.covers(Service::Rivets), "but Rivet Calendar's grant serves a Rivet");
        let ms = merged(None, Provider::Microsoft, "rivet@outlook.example", "", Service::Calendar);
        assert!(!ms.covers(Service::Mail));
        assert!(merged(Some(&ms), Provider::Microsoft, "rivet@outlook.example", "", Service::Mail).covers(Service::Calendar));
    }
}
