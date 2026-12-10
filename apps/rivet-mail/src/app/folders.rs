//! The sidebar's shape: an account's standard folders first, one entry per role with folders
//! that share it merged in, then the person's own folders as a tree; and the combined views
//! that merge the same role across accounts.

use rivet_mailbox::cache::Kept;
use rivet_mailbox::imap::Role;
use rivet_mailbox::sort::Kind;

use super::sorting::View;

/// The standard folders, in the order the sidebar lists them.
pub(crate) const ORDER: [Role; 6] = [Role::Inbox, Role::Drafts, Role::Sent, Role::Archive, Role::Junk, Role::Trash];

/// Own folders past this many start with the Folders group shut.
pub(super) const MANY: usize = 8;

/// One standard folder: the folder it opens, and every folder merged into it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Standard {
    pub role: Role,
    pub main: usize,
    pub all: Vec<usize>,
}

/// A folder in the tree of the person's own folders. A part of a path the server has no
/// folder for (or one that holds no mail) has no index and only folds its children.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Node {
    pub index: Option<usize>,
    /// The path from the top, by the server's names, for remembering whether it's open.
    pub path: String,
    pub label: String,
    pub children: Vec<Node>,
}

impl Node {
    /// How many folders are in it, itself included.
    pub fn count(&self) -> usize {
        usize::from(self.index.is_some()) + self.children.iter().map(Node::count).sum::<usize>()
    }

    /// Unread mail in it and every folder under it, by `unread` of a folder's index.
    pub fn unread(&self, unread: &dyn Fn(usize) -> usize) -> usize {
        self.index.map_or(0, unread) + self.children.iter().map(|c| c.unread(unread)).sum::<usize>()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Side {
    pub standard: Vec<Standard>,
    pub own: Vec<Node>,
}

impl Side {
    /// The folders a standard folder's entry stands for, by the index of any of them.
    pub fn merged(&self, index: usize) -> Option<&Standard> {
        self.standard.iter().find(|s| s.all.contains(&index))
    }
}

/// An account's sidebar: one entry per standard role, the folder the server marks for it
/// (special-use) first and any other folder of that role merged in; Gmail's All Mail, Starred
/// and Important are left out; the rest are the person's own, as a tree.
pub(crate) fn side(folders: &[Kept]) -> Side {
    let mut standard: Vec<Standard> = Vec::new();
    for role in ORDER {
        let all: Vec<usize> = (0..folders.len()).filter(|&i| folders[i].folder.role == role && folders[i].folder.selectable()).collect();
        let Some(&first) = all.first() else { continue };
        let main = all.iter().copied().find(|&i| folders[i].folder.special_use()).unwrap_or(first);
        let mut all = all;
        all.retain(|&i| i != main);
        all.insert(0, main);
        standard.push(Standard { role, main, all });
    }
    let mut own: Vec<Node> = Vec::new();
    for (i, k) in folders.iter().enumerate() {
        let f = &k.folder;
        if f.role != Role::Other {
            continue;
        }
        let parts: Vec<&str> = match f.delim {
            Some(d) => f.name.split(d).collect(),
            None => vec![f.name.as_str()],
        };
        let delim = f.delim.map(String::from).unwrap_or_default();
        let mut level = &mut own;
        for (n, part) in parts.iter().enumerate() {
            let path = parts[..=n].join(&delim);
            let at = match level.iter().position(|x| x.path == path) {
                Some(at) => at,
                None => {
                    level.push(Node { index: None, path: path.clone(), label: shown(part), children: Vec::new() });
                    level.len() - 1
                }
            };
            if n + 1 == parts.len() && f.selectable() {
                level[at].index = Some(i);
                level[at].label = f.shown();
            }
            level = &mut level[at].children;
        }
    }
    tidy(&mut own);
    Side { standard, own }
}

/// A part of a path as a person reads it.
fn shown(part: &str) -> String {
    let s = rivet_mailbox::codec::utf7_decode(part);
    match s.trim() {
        "" => s,
        t => t.to_string(),
    }
}

/// Parts with nothing in them go (Gmail's [Gmail] once its folders are standard); the rest
/// are in name order.
fn tidy(level: &mut Vec<Node>) {
    for n in level.iter_mut() {
        tidy(&mut n.children);
    }
    level.retain(|n| n.index.is_some() || !n.children.is_empty());
    level.sort_by_key(|n| n.label.to_lowercase());
}

/// A view across every account: the same role from each, merged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Combined {
    Inboxes,
    Newsletters,
    Promotions,
    Drafts,
    Sent,
    Spam,
}

impl Combined {
    pub const ALL: [Combined; 6] = [Combined::Inboxes, Combined::Newsletters, Combined::Promotions, Combined::Drafts, Combined::Sent, Combined::Spam];

    pub fn role(self) -> Role {
        match self {
            Combined::Inboxes | Combined::Newsletters | Combined::Promotions => Role::Inbox,
            Combined::Drafts => Role::Drafts,
            Combined::Sent => Role::Sent,
            Combined::Spam => Role::Junk,
        }
    }

    pub fn view(self) -> View {
        match self {
            Combined::Newsletters => View::Kind(Kind::Newsletter),
            Combined::Promotions => View::Kind(Kind::Promotion),
            _ => View::Folder,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Combined::Inboxes => "All Inboxes",
            Combined::Newsletters => "Newsletters",
            Combined::Promotions => "Promotions",
            Combined::Drafts => "Drafts",
            Combined::Sent => "Sent",
            Combined::Spam => "Spam",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Combined::Inboxes => "mail-inbox-symbolic",
            Combined::Newsletters => "mail-unread-symbolic",
            Combined::Promotions => "tag-symbolic",
            Combined::Drafts => "mail-drafts-symbolic",
            Combined::Sent => "mail-send-symbolic",
            Combined::Spam => "mail-mark-junk-symbolic",
        }
    }
}

/// Lists from several accounts as one, newest first; at the same time, the earlier account's
/// first, each list keeping its own order.
pub(super) fn newest_first<T>(lists: Vec<Vec<T>>, latest: impl Fn(&T) -> i64) -> Vec<T> {
    let mut all: Vec<(usize, usize, T)> = lists.into_iter().enumerate().flat_map(|(a, l)| l.into_iter().enumerate().map(move |(n, t)| (a, n, t))).collect();
    all.sort_by_key(|(a, n, t)| (std::cmp::Reverse(latest(t)), *a, *n));
    all.into_iter().map(|(_, _, t)| t).collect()
}

/// A conversation's key in a list of several accounts': the same message in two accounts is two
/// rows. The first account's keys are as they always were.
pub(super) fn key_in(key: u64, account: usize) -> u64 {
    key ^ (account as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_mailbox::imap::{Folder, role_of};

    fn kept(name: &str, attrs: &[&str]) -> Kept {
        let attrs: Vec<String> = attrs.iter().map(|a| a.to_string()).collect();
        Kept { folder: Folder { name: name.into(), delim: Some('/'), role: role_of(name, &attrs), attrs }, ..Default::default() }
    }

    fn gmail() -> Vec<Kept> {
        vec![
            kept("INBOX", &[]),
            kept("Drafts", &[]),
            kept("Sent", &[]),
            kept("[Gmail]", &["\\noselect"]),
            kept("[Gmail]/All Mail", &["\\all"]),
            kept("[Gmail]/Drafts", &["\\drafts"]),
            kept("[Gmail]/Sent Mail", &["\\sent"]),
            kept("[Gmail]/Spam", &["\\junk"]),
            kept("[Gmail]/Starred", &["\\flagged"]),
            kept("[Gmail]/Trash", &["\\trash"]),
            kept(" Outcast", &[]),
            kept("Receipts", &[]),
        ]
    }

    #[test]
    fn folders_sharing_a_role_are_one_entry_with_the_flagged_one_first() {
        let s = side(&gmail());
        let roles: Vec<Role> = s.standard.iter().map(|x| x.role).collect();
        assert_eq!(roles, vec![Role::Inbox, Role::Drafts, Role::Sent, Role::Junk, Role::Trash]);
        let drafts = &s.standard[1];
        assert_eq!((drafts.main, drafts.all.clone()), (5, vec![5, 1]));
        let sent = &s.standard[2];
        assert_eq!((sent.main, sent.all.clone()), (6, vec![6, 2]));
        assert_eq!(s.merged(2).map(|x| x.role), Some(Role::Sent));
        assert_eq!(s.merged(10), None);
    }

    #[test]
    fn without_flags_the_first_of_a_role_opens() {
        let s = side(&[kept("INBOX", &[]), kept("Sent Items", &[]), kept("Sent", &[])]);
        assert_eq!((s.standard[1].main, s.standard[1].all.clone()), (1, vec![1, 2]));
    }

    #[test]
    fn own_folders_are_a_tree_in_name_order_with_names_trimmed() {
        let s = side(&gmail());
        let labels: Vec<&str> = s.own.iter().map(|n| n.label.as_str()).collect();
        assert_eq!(labels, vec!["Outcast", "Receipts"]);
        assert_eq!(s.own[0].path, " Outcast");
        let mut folders = vec![kept("INBOX", &[]), kept("Clients", &["\\noselect"]), kept("Clients/Acme", &[]), kept("Clients/Harbor Labs", &[]), kept("Clients/Harbor Labs/2026", &[]), kept("Archive/2025", &[])];
        folders[0].folder.role = Role::Inbox;
        let s = side(&folders);
        let top: Vec<(&str, Option<usize>)> = s.own.iter().map(|n| (n.label.as_str(), n.index)).collect();
        assert_eq!(top, vec![("Archive", None), ("Clients", None)]);
        let clients = &s.own[1];
        assert_eq!(clients.children.iter().map(|n| n.label.as_str()).collect::<Vec<_>>(), vec!["Acme", "Harbor Labs"]);
        assert_eq!(clients.children[1].children[0].index, Some(4));
        assert_eq!(clients.count(), 3);
        assert_eq!(clients.unread(&|i| i), 2 + 3 + 4);
    }

    #[test]
    fn combined_lists_are_newest_first_across_accounts() {
        let a = vec![("a1", 50), ("a2", 30), ("a3", 10)];
        let b = vec![("b1", 40), ("b2", 30), ("b3", 5)];
        let all = newest_first(vec![a, b], |x| x.1);
        assert_eq!(all.iter().map(|x| x.0).collect::<Vec<_>>(), vec!["a1", "b1", "a2", "b2", "a3", "b3"]);
        assert!(newest_first::<(&str, i64)>(vec![vec![], vec![]], |x| x.1).is_empty());
    }

    #[test]
    fn the_same_message_in_two_accounts_is_two_keys() {
        assert_eq!(key_in(42, 0), 42);
        assert_ne!(key_in(42, 1), key_in(42, 0));
        assert_ne!(key_in(42, 1), key_in(42, 2));
    }
}
