//! Each integration's token, in the desktop's keyring (`service=riveting integration=ID
//! kind=token`) and nowhere else: not the integrations file, not a provider's settings, not a
//! log. Screenshot runs and tests keep them in memory instead.

use std::collections::HashMap;
use std::sync::Mutex;

pub trait Secrets: Send + Sync {
    fn get(&self, id: &str) -> Option<String>;
    fn set(&self, id: &str, token: &str) -> Result<(), String>;
    fn clear(&self, id: &str);
}

/// The system keyring.
pub struct Keyring;

fn attrs(id: &str) -> [(&str, &str); 3] {
    [("service", "riveting"), ("integration", id), ("kind", "token")]
}

impl Secrets for Keyring {
    fn get(&self, id: &str) -> Option<String> {
        rivet_xdg::keyring::lookup(&attrs(id)).filter(|t| !t.is_empty())
    }

    fn set(&self, id: &str, token: &str) -> Result<(), String> {
        rivet_xdg::keyring::store(&format!("Riveting: {id} integration"), &attrs(id), token).map_err(|_| "The token couldn't be saved, because there's no keyring here.".to_string())
    }

    fn clear(&self, id: &str) {
        rivet_xdg::keyring::clear(&attrs(id));
    }
}

/// Keys asked of the listening end over its socket ([crate::ask::key]): Rivet Cloud's tool
/// server, which has no keyring. Keys are saved on the server's page, never from here.
pub struct Socket(pub std::path::PathBuf);

impl Secrets for Socket {
    fn get(&self, id: &str) -> Option<String> {
        crate::ask::key(&self.0, id).filter(|t| !t.is_empty())
    }

    fn set(&self, _: &str, _: &str) -> Result<(), String> {
        Err("Keys are saved on your Rivet Cloud server's page.".into())
    }

    fn clear(&self, _: &str) {}
}

/// Tokens held in memory, for screenshot runs and tests.
#[derive(Default)]
pub struct Memory(Mutex<HashMap<String, String>>);

impl Secrets for Memory {
    fn get(&self, id: &str) -> Option<String> {
        self.0.lock().ok()?.get(id).cloned()
    }

    fn set(&self, id: &str, token: &str) -> Result<(), String> {
        self.0.lock().map_err(|e| e.to_string())?.insert(id.to_string(), token.to_string());
        Ok(())
    }

    fn clear(&self, id: &str) {
        if let Ok(mut m) = self.0.lock() {
            m.remove(id);
        }
    }
}
