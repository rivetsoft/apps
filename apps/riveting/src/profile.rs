//! You: the name the window shows on your lines, what the Rivets call you, and the letter on a
//! color that stands for you, the way each Rivet has a face. Until you set a name, it is your
//! name on this computer: the real name of your account, else your login name.

use crate::desk::FACE_COLORS;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Your name as you wrote it. Empty: your name on this computer.
    pub name: String,
    /// What the Rivets call you. Empty: the first word of your name.
    pub call_me: String,
    pub color: [u8; 3],
}

impl Default for Profile {
    fn default() -> Self {
        Profile { name: String::new(), call_me: String::new(), color: FACE_COLORS[1] }
    }
}

impl Profile {
    /// The name shown on your lines.
    pub fn name(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() { system_name() } else { name.to_string() }
    }

    /// What the Rivets call you.
    pub fn address(&self) -> String {
        let call = self.call_me.trim();
        if !call.is_empty() {
            return call.to_string();
        }
        self.name().split_whitespace().next().unwrap_or_default().to_string()
    }

    /// The letter on your color.
    pub fn initial(&self) -> String {
        self.name().chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_default()
    }
}

/// Your name on this computer: the real name of your account, else your login name.
pub fn system_name() -> String {
    let login = std::env::var("USER").or_else(|_| std::env::var("LOGNAME")).unwrap_or_default();
    let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
    real_name(&passwd, &login).unwrap_or(login)
}

/// The real name in an account's passwd line: the comment field up to its first comma.
fn real_name(passwd: &str, login: &str) -> Option<String> {
    if login.is_empty() {
        return None;
    }
    let line = passwd.lines().find(|l| l.split(':').next() == Some(login))?;
    let name = line.split(':').nth(4)?.split(',').next()?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn your_name_comes_from_your_account_until_you_write_one() {
        let passwd = "root:x:0:0:root:/root:/bin/bash\njordan:x:1000:1000:Jordan Lee,,,:/home/jordan:/bin/bash\nkim:x:1001:1001::/home/kim:/bin/sh\n";
        assert_eq!(real_name(passwd, "jordan").as_deref(), Some("Jordan Lee"));
        assert_eq!(real_name(passwd, "kim"), None, "no real name: the login name is used");
        assert_eq!(real_name(passwd, "nobody"), None);
        let p = Profile { name: "Jordan Lee".into(), ..Profile::default() };
        assert_eq!((p.name(), p.address(), p.initial()), ("Jordan Lee".into(), "Jordan".into(), "J".into()));
        let p = Profile { name: "Jordan Lee".into(), call_me: "Jo".into(), ..Profile::default() };
        assert_eq!(p.address(), "Jo");
    }

    #[test]
    fn the_window_never_calls_you_rivet() {
        let p = Profile::default();
        assert_ne!(p.name(), crate::desk::PERSON, "an empty profile is your name on this computer");
    }
}
