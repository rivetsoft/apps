//! Integrations in the window: the library (every integration Riveting offers, from
//! `rivet_integrations::catalog`), an entry's page with the secure key field, an added
//! integration's page (who has it, whether a change asks first), the Integrations section of a
//! Rivet's details, and the cards that ask before a change. An entry whose server has its own
//! sign-in gets Sign In instead of a key field, and the sign-in happens in the browser. An MCP
//! server on this computer gets a command and its environment's values instead.
//!
//! A key goes from its masked field straight to the keyring and is never shown again. Each Rivet's
//! provider gets the tools through `riveting integration-mcp`, which asks this window before a
//! change over the socket [Integrations::listener] listens on.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};
use rivet_accounts::{Provider, Service, SignIn};
use rivet_integrations::ask::{Answer, Ask, Listener, Pending};
use rivet_integrations::catalog::{self, Auth, Entry, Ready};
use rivet_integrations::onepassword::{self, Op};
use rivet_integrations::secrets::{Keyring, Memory};
use rivet_integrations::signin::Grant;
use rivet_integrations::{Changes, Integration, Secrets, Who, record};
use rivet_integrations::{account, activepieces, api, composio, local};
use rivet_look::fonts::ui_font;
use rivet_look::theme::{self, r_md, r_sm};
use rivet_team::board::Proposal;
use rivet_team::desk::{Conv, Line};

use crate::gui::App;

#[path = "composio_view.rs"]
pub(crate) mod composio_view;
use composio_view::Composio;

const KEY_FIELD: &str = "riveting-integration-key";

/// What [rivet_integrations::serve::check] found, by integration id.
type Checks = Arc<Mutex<HashMap<String, Result<(usize, usize), String>>>>;
/// Something read from 1Password on a thread: None until it's back.
type FromOp<T> = Arc<Mutex<Option<Result<T, String>>>>;

/// The key field a From 1Password list is open under.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Pick {
    /// The library entry being added.
    Entry,
    /// An added integration, by id.
    Added(String),
    /// A Rivet's card asking to add one, by the Rivet and the name it asked for.
    Card(String, String),
}

/// Signing in to Google for an account integration, waiting on the browser on a thread. Done
/// with the sign-in's id.
struct AccountSigning {
    entry: String,
    cancel: Arc<AtomicBool>,
    done: FromOp<String>,
}

/// The items From 1Password lists, names and references only.
struct Picker {
    at: Pick,
    query: String,
    found: FromOp<Vec<onepassword::Item>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Library,
    /// A library entry, by id, before it's added.
    Entry(String),
    /// An added integration, by id.
    Added(String),
    /// An app in Composio's library, by slug, before it's connected.
    App(String),
}

/// A sign-in waiting on the browser, on a thread.
struct Signing {
    /// The library entry it's for, and the integration it signs in to again, once added.
    entry: String,
    again: Option<String>,
    name: String,
    address: String,
    cancel: Arc<AtomicBool>,
    done: Arc<Mutex<Option<Result<Grant, String>>>>,
}

/// A Rivet asking to add an integration, waiting as a card in the conversation it asked in.
pub(crate) struct Proposed {
    rivet: String,
    conv: Conv,
    p: Proposal,
    /// What's typed in the card's key field.
    key: String,
    /// The key's place in 1Password, when it's picked From 1Password instead.
    key_ref: String,
}

pub struct Integrations {
    pub(crate) list: Vec<Integration>,
    secrets: Box<dyn Secrets>,
    /// The file, or None in screenshot runs, which never save.
    path: Option<PathBuf>,
    /// Where the tool servers ask before a change, while the window is open.
    listener: Option<Listener>,
    pub(crate) socket: Option<PathBuf>,
    pub(crate) asks: Vec<Pending>,
    page: Page,
    query: String,
    /// The library shows this category only, or all of them.
    category: Option<String>,
    name: String,
    address: String,
    key: String,
    /// The header an API's key goes in, empty for a bearer token.
    header: String,
    /// The command that starts an MCP server on this computer.
    command: String,
    /// Its environment, by name and value, as typed. A value goes to the keyring when it's
    /// saved, and the field is emptied.
    env: Vec<(String, String)>,
    error: String,
    checks: Checks,
    removing: bool,
    /// Set when the page's Open Burrow Bubble is clicked: Preferences turns to Burrow Bubble.
    pub(crate) to_cloud: bool,
    signing: Option<Signing>,
    pub(crate) proposals: Vec<Proposed>,
    /// The conversation whose message looked like a key, by key, and whether the person chose
    /// Send Anyway for the next send.
    pub(crate) key_warn: Option<String>,
    pub(crate) key_ok: bool,
    /// The entry page's key, picked From 1Password instead of typed.
    key_ref: String,
    picker: Option<Picker>,
    /// Whether the 1Password CLI is installed.
    op_installed: bool,
    /// The vaults the 1Password integration's token reaches.
    vaults: FromOp<Vec<String>>,
    account_signing: Option<AccountSigning>,
    /// The Google sign-ins already on this computer that can read calendars, for an account
    /// entry's page.
    signins: Vec<SignIn>,
    /// Composio's apps, their marks, and connecting them.
    composio: Composio,
    /// The kind of key Composio has, read when its page opens.
    hub_kind: Option<composio::Kind>,
}

impl Integrations {
    /// Whether an integration or an app is open rather than the library; it has its own heading.
    pub(crate) fn in_library(&self) -> bool {
        self.page == Page::Library
    }

    /// The person's integrations, with the window listening for asks. `wake` draws the window.
    pub fn load(wake: impl Fn() + Send + Sync + 'static) -> Integrations {
        let socket = rivet_integrations::ask::socket_path();
        let listener = Listener::bind(&socket, wake).map_err(|e| eprintln!("riveting: integrations can't ask before a change: {e}")).ok();
        let path = record::path();
        let mut me = Integrations::with(record::load(&path), Box::new(Keyring), Some(path));
        me.op_installed = Op::installed();
        me.socket = listener.as_ref().map(|_| socket);
        me.listener = listener;
        me.check_all();
        me
    }

    fn with(list: Vec<Integration>, secrets: Box<dyn Secrets>, path: Option<PathBuf>) -> Integrations {
        Integrations {
            list,
            secrets,
            path,
            listener: None,
            socket: None,
            asks: Vec::new(),
            page: Page::Library,
            query: String::new(),
            category: None,
            name: String::new(),
            address: String::new(),
            key: String::new(),
            header: String::new(),
            command: String::new(),
            env: Vec::new(),
            error: String::new(),
            checks: Arc::default(),
            removing: false,
            to_cloud: false,
            signing: None,
            proposals: Vec::new(),
            key_warn: None,
            key_ok: false,
            key_ref: String::new(),
            picker: None,
            op_installed: true,
            vaults: Arc::default(),
            account_signing: None,
            signins: Vec::new(),
            composio: Composio::new(),
            hub_kind: None,
        }
    }

    /// Sample integrations for screenshot runs. `scene` picks the page: integrations (the
    /// library), integration-key (Hugging Face's page with a key typed), integration-added
    /// (GitHub's page), integration-signin (Linear's page, waiting for the browser),
    /// integration-signed-in (Linear's page once signed in), ask (a card in Nova's chat),
    /// integration-card (Nova asking to add Linear and Stripe), key-warning (a key typed in
    /// Nova's chat), integration-1password (1Password's page with a token typed),
    /// integration-1password-cli (its page without the 1Password CLI), integration-1password-added
    /// (its page once added), integration-from-1password (Hugging Face's page with From
    /// 1Password open), integration-google (Google Calendar's page, with a Google sign-in Rivet
    /// Calendar made), integration-google-added (its page once added), or
    /// integration-activepieces and integration-activepieces-added (Activepieces' page before and
    /// after signing in, with RIVET_RIVETING_CLOUD=here for a server that runs it),
    /// integration-api and integration-api-added (an API with a key, Home Assistant, before and
    /// after it's added), or integration-local and integration-local-added (an MCP server on this
    /// computer, Grafana, before and after).
    pub fn sample(scene: &str) -> Integrations {
        let secrets = Memory::default();
        let _ = secrets.set("github", "sample-token-not-a-key");
        let _ = secrets.set("hugging-face", "sample-token-not-a-key");
        let github = Integration { id: "github".into(), name: "GitHub".into(), entry: "github".into(), source: "mcp".into(), address: "https://api.githubcopilot.com/mcp/".into(), ..Default::default() };
        let _ = secrets.set("linear", &Grant { access: "sample-access-not-a-token".into(), refresh: "sample-refresh".into(), ..Default::default() }.write());
        let linear = Integration { id: "linear".into(), name: "Linear".into(), entry: "linear".into(), source: "mcp".into(), address: "https://mcp.linear.app/mcp".into(), ..Default::default() };
        let hf = Integration { id: "hugging-face".into(), name: "Hugging Face".into(), entry: "hugging-face".into(), source: "mcp".into(), address: "https://huggingface.co/mcp".into(), who: Who::Rivets, rivets: vec!["milo".into()], ..Default::default() };
        let mut me = Integrations::with(vec![github, linear, hf], Box::new(secrets), None);
        if let Ok(mut c) = me.checks.lock() {
            c.insert("github".into(), Ok((26, 18)));
            c.insert("hugging-face".into(), Ok((9, 9)));
            c.insert("linear".into(), Ok((23, 12)));
        }
        match scene {
            "integration-key" => {
                me.list.retain(|i| i.id != "hugging-face");
                me.page = Page::Entry("hugging-face".into());
                me.key = "hf_sample_not_a_key".into();
            }
            "integration-signin" => {
                me.list.retain(|i| i.id != "linear");
                me.page = Page::Entry("linear".into());
                me.signing = Some(Signing { entry: "linear".into(), again: None, name: "Linear".into(), address: "https://mcp.linear.app/mcp".into(), cancel: Arc::default(), done: Arc::default() });
            }
            "integration-signed-in" => me.page = Page::Added("linear".into()),
            "integration-composio" => me.page = Page::Entry("composio".into()),
            "integration-activepieces" => me.page = Page::Entry("activepieces".into()),
            "integration-activepieces-added" => {
                let _ = me.secrets.set("activepieces", &Grant { access: "sample-access-not-a-token".into(), refresh: "sample-refresh".into(), ..Default::default() }.write());
                me.list.push(Integration { id: "activepieces".into(), name: "Activepieces".into(), entry: "activepieces".into(), source: activepieces::SOURCE.into(), address: "https://automations.example.com/mcp".into(), ..Default::default() });
                if let Ok(mut c) = me.checks.lock() {
                    c.insert("activepieces".into(), Ok((31, 19)));
                }
                me.page = Page::Added("activepieces".into());
            }
            "integration-composio-added" => {
                me.list.push(Integration { id: "composio".into(), name: "Composio".into(), entry: "composio".into(), source: rivet_integrations::composio::SOURCE.into(), ..Default::default() });
                let _ = me.secrets.set("composio", "sample-token-not-a-key");
                if let Ok(mut c) = me.checks.lock() {
                    c.insert("composio".into(), Ok((7, 2)));
                }
                me.page = Page::Added("composio".into());
            }
            "integration-added" => me.page = Page::Added("github".into()),
            "integration-api" => {
                me.page = Page::Entry("api".into());
                me.name = "Home Assistant".into();
                me.address = "https://home.example.org/api".into();
                me.key = "sample-token-not-a-key".into();
            }
            "integration-api-added" => {
                let _ = me.secrets.set("home-assistant", "sample-token-not-a-key");
                me.list.push(Integration { id: "home-assistant".into(), name: "Home Assistant".into(), entry: "api".into(), source: api::SOURCE.into(), address: "https://home.example.org/api".into(), ..Default::default() });
                if let Ok(mut c) = me.checks.lock() {
                    c.insert("home-assistant".into(), Ok((1, 0)));
                }
                me.page = Page::Added("home-assistant".into());
            }
            "integration-local" => {
                me.page = Page::Entry("local-mcp".into());
                me.name = "Grafana".into();
                me.command = "mcp-grafana".into();
                me.env = vec![("GRAFANA_URL".into(), "https://grafana.example.org".into()), ("GRAFANA_SERVICE_ACCOUNT_TOKEN".into(), "sample-token-not-a-key".into())];
            }
            "integration-local-added" => {
                let values = [("GRAFANA_URL".to_string(), "https://grafana.example.org".to_string()), ("GRAFANA_SERVICE_ACCOUNT_TOKEN".to_string(), "sample-token-not-a-key".to_string())];
                let _ = me.secrets.set("grafana", &local::secret(&values));
                me.list.push(Integration { id: "grafana".into(), name: "Grafana".into(), entry: "local-mcp".into(), source: local::SOURCE.into(), command: "mcp-grafana".into(), env: values.iter().map(|(k, _)| k.clone()).collect(), ..Default::default() });
                if let Ok(mut c) = me.checks.lock() {
                    c.insert("grafana".into(), Ok((43, 31)));
                }
                me.open_env("grafana");
                me.page = Page::Added("grafana".into());
            }
            "integration-card" => {
                me.list.retain(|i| i.id != "linear");
                let nova = Conv::Chat("nova".into());
                me.propose("nova".into(), nova.clone(), Proposal { name: "Linear".into(), kind: "sign-in".into(), why: "To read the launch issues and keep the board in step with them.".into(), ..Default::default() });
                me.propose("nova".into(), nova, Proposal { name: "Stripe".into(), why: "To see which invoices from last month are still unpaid.".into(), ..Default::default() });
            }
            "key-warning" => me.key_warn = Some(Conv::Chat("nova".into()).key()),
            "integration-google" => {
                me.page = Page::Entry("google-calendar".into());
                me.signins = vec![SignIn { id: "google:sam@example.org".into(), provider: Some(Provider::Google), user: "sam@example.org".into(), scopes: vec!["https://www.googleapis.com/auth/calendar".into()], apps: vec![Service::Calendar], ..Default::default() }];
            }
            "integration-google-added" => {
                me.list.insert(1, Integration { id: "google-calendar".into(), name: "Google Calendar".into(), entry: "google-calendar".into(), source: account::SOURCE.into(), account: "google:sam@example.org".into(), ..Default::default() });
                if let Ok(mut c) = me.checks.lock() {
                    c.insert("google-calendar".into(), Ok((2, 2)));
                }
                me.page = Page::Added("google-calendar".into());
            }
            "integration-1password" | "integration-1password-cli" => {
                me.page = Page::Entry("1password".into());
                me.op_installed = scene == "integration-1password";
                me.key = "ops_sample-not-a-token".into();
            }
            "integration-1password-added" | "integration-from-1password" => {
                let _ = me.secrets.set("1password", "ops_sample-not-a-token");
                me.list.insert(0, Integration { id: "1password".into(), name: "1Password".into(), entry: "1password".into(), source: onepassword::SOURCE.into(), tools_off: onepassword::OFF_AT_FIRST.iter().map(|t| t.to_string()).collect(), ..Default::default() });
                if let Ok(mut c) = me.checks.lock() {
                    c.insert("1password".into(), Ok((2, 1)));
                }
                if let Ok(mut v) = me.vaults.lock() {
                    *v = Some(Ok(vec!["Rivets".into()]));
                }
                if scene == "integration-1password-added" {
                    me.page = Page::Added("1password".into());
                } else {
                    me.list.retain(|i| i.id != "hugging-face");
                    me.page = Page::Entry("hugging-face".into());
                    me.picker = Some(Picker { at: Pick::Entry, query: String::new(), found: Arc::new(Mutex::new(Some(Ok(sample_items())))) });
                }
            }
            s if s.starts_with("integration-composio-") || s == "ask-composio" => me.sample_composio(s),
            "ask" => me.asks.push(Pending::new(Ask { rivet: "nova".into(), integration: "GitHub".into(), tool: "create_issue".into(), detail: r#"{"repo":"rivetsoft/apps","title":"Board cards lose their order after a restart"}"#.into(), once: false }).0),
            _ => {}
        }
        me
    }

    /// Composio's scenes for screenshot runs: integration-composio-library (its apps in the
    /// library), -search (searched for "project"), -app (Slack's page with Connect),
    /// -connecting (Notion's, waiting on the browser), -setup (an app that needs the person's
    /// own setup), -connected and -tools (GitHub connected, with its account and tools),
    /// -rivet (Nova's details with its apps), -card (Nova asking for Google Calendar), and
    /// -connect-key (Composio's page on a Connect key, with switches for its own tools).
    /// ask-composio is Nova asking to create a GitHub issue through its app.
    fn sample_composio(&mut self, scene: &str) {
        if let Some(kind) = scene.strip_prefix("integration-composio-server") {
            self.sample_composio_server(kind.trim_start_matches('-'));
            return;
        }
        self.composio = Composio::sample();
        let connect_key = scene == "integration-composio-connect-key";
        let _ = self.secrets.set("composio", &if connect_key { format!("ck_{}", "sample") } else { "sample-not-a-key".to_string() });
        let hub = Integration {
            id: "composio".into(),
            name: "Composio".into(),
            entry: "composio".into(),
            source: composio::SOURCE.into(),
            account: if connect_key { String::new() } else { "rivet-0123456789abcdef0123".into() },
            tools_off: if connect_key { composio::OFF_AT_FIRST.iter().map(|t| t.to_string()).collect() } else { Vec::new() },
            ..Default::default()
        };
        let github = Integration {
            id: "github".into(),
            name: "GitHub".into(),
            entry: "github".into(),
            source: composio::APP_SOURCE.into(),
            account: "ca_sample_github".into(),
            tools_on: vec![
                "GITHUB_GET_AN_ISSUE".into(),
                "GITHUB_LIST_REPOSITORY_ISSUES".into(),
                "GITHUB_SEARCH_ISSUES_AND_PULL_REQUESTS".into(),
                "GITHUB_CREATE_AN_ISSUE".into(),
                "GITHUB_UPDATE_AN_ISSUE".into(),
                "GITHUB_CREATE_AN_ISSUE_COMMENT".into(),
                "GITHUB_GET_A_PULL_REQUEST".into(),
                "GITHUB_LIST_PULL_REQUESTS".into(),
                "GITHUB_GET_REPOSITORY_CONTENT".into(),
            ],
            ..Default::default()
        };
        let gmail = Integration { id: "gmail".into(), name: "Gmail".into(), entry: "gmail".into(), source: composio::APP_SOURCE.into(), account: "ca_sample_gmail".into(), who: Who::Rivets, rivets: vec!["ada".into()], ..Default::default() };
        let hn = Integration { id: "hacker-news".into(), name: "Hacker News".into(), entry: "hackernews".into(), source: composio::APP_SOURCE.into(), who: Who::Rivets, rivets: vec!["nova".into(), "kai".into()], ..Default::default() };
        let linear = self.list.iter().find(|i| i.id == "linear").cloned();
        self.list = if connect_key { vec![hub] } else { vec![hub, github, gmail, hn] };
        self.list.extend(linear.filter(|_| !connect_key));
        self.composio.sample_tools("github");
        self.hub_kind = Some(composio::kind(&self.secrets.get("composio").unwrap_or_default()));
        match scene {
            "integration-composio-search" => self.query = "project".into(),
            "integration-composio-app" => self.page = Page::App("slack".into()),
            "integration-composio-connecting" => {
                self.page = Page::App("notion".into());
                self.composio.connecting = Some(composio_view::Connecting::sample("notion", "Notion"));
            }
            "integration-composio-setup" => {
                self.composio.show_all = true;
                self.page = Page::App("acme_crm".into());
            }
            "integration-composio-connected" | "integration-composio-tools" => self.page = Page::Added("github".into()),
            "integration-composio-connect-key" => self.page = Page::Added("composio".into()),
            "integration-composio-card" => self.propose("nova".into(), Conv::Chat("nova".into()), Proposal { name: "Google Calendar".into(), kind: "sign-in".into(), why: "To see when you're free before I book the venue tour.".into(), ..Default::default() }),
            "ask-composio" => self.asks.push(Pending::new(Ask { rivet: "nova".into(), integration: "GitHub".into(), tool: "GITHUB_CREATE_AN_ISSUE".into(), detail: r#"{"owner":"rivetsoft","repo":"apps","title":"Board cards lose their order after a restart"}"#.into(), once: false }).0),
            _ => {}
        }
    }

    /// Composio on the sample server, for RIVET_RIVETING_CLOUD=server: integration-composio-server
    /// (its library, as a teammate), -server-key (the same as its owner, with the key's row),
    /// -server-app (Slack's page with Connect), -server-tools (GitHub connected, at its tools),
    /// -server-nokey (a server with no key, as a teammate) and -server-nokey-owner (the same as
    /// its owner).
    fn sample_composio_server(&mut self, kind: &str) {
        let tools_on = ["GET_AN_ISSUE", "LIST_REPOSITORY_ISSUES", "SEARCH_ISSUES_AND_PULL_REQUESTS", "CREATE_AN_ISSUE", "UPDATE_AN_ISSUE", "CREATE_AN_ISSUE_COMMENT", "GET_A_PULL_REQUEST", "LIST_PULL_REQUESTS", "GET_REPOSITORY_CONTENT"].iter().map(|t| format!("GITHUB_{t}")).collect();
        let app = |id: &str, name: &str, slug: &str, account: bool| Integration { id: id.into(), name: name.into(), entry: slug.into(), source: composio::APP_SOURCE.into(), account: if account { slug.into() } else { String::new() }, ..Default::default() };
        let apps = vec![
            Integration { tools_on, ..app("github", "GitHub", "github", true) },
            Integration { who: Who::Rivets, rivets: vec!["ada".into()], ..app("gmail", "Gmail", "gmail", true) },
            Integration { who: Who::Rivets, rivets: vec!["nova".into(), "kai".into()], ..app("hacker-news", "Hacker News", "hackernews", false) },
        ];
        let (key, owner) = match kind {
            "nokey" => (false, false),
            "nokey-owner" => (false, true),
            "key" => (true, true),
            _ => (true, false),
        };
        self.composio = Composio::sample_server(key, owner, if key { apps } else { Vec::new() });
        self.composio.sample_tools("github");
        self.list.retain(|i| !matches!(i.source.as_str(), composio::SOURCE | composio::APP_SOURCE));
        match kind {
            "app" => self.page = Page::App("slack".into()),
            "tools" => self.page = Page::App("github".into()),
            _ => {}
        }
    }

    /// The environment's rows for an added MCP server on this computer: its names, with the
    /// values left empty, since a saved value is never shown again.
    fn open_env(&mut self, id: &str) {
        self.env = self.list.iter().find(|i| i.id == id).map(|i| i.env.iter().map(|k| (k.clone(), String::new())).collect()).unwrap_or_default();
    }

    fn save(&mut self) {
        if let Some(path) = &self.path
            && let Err(e) = record::save(path, &self.list)
        {
            self.error = format!("Your integrations couldn't be saved: {e}.");
        }
    }

    /// Lists each integration's tools again, on a thread.
    fn check_all(&self) {
        if self.path.is_none() {
            return;
        }
        let (list, checks, vaults) = (self.list.clone(), self.checks.clone(), self.vaults.clone());
        std::thread::spawn(move || {
            if let Some(op) = list.iter().find(|i| i.source == onepassword::SOURCE) {
                let found = Keyring.get(&op.id).ok_or_else(|| "No service account token is saved.".to_string()).and_then(|t| Op::system().vaults(&t));
                if let Ok(mut v) = vaults.lock() {
                    *v = Some(found);
                }
            }
            let found = rivet_integrations::serve::check(&list, &Keyring);
            if let Ok(mut c) = checks.lock() {
                *c = found;
            }
        });
    }

    /// Signs in to Google in the browser, on a thread, asking only to read calendars: with the
    /// person's own Google app when they've set one up for the Rivet apps, else Rivet's.
    fn sign_in_account(&mut self, ctx: &egui::Context, entry: &str) {
        self.error.clear();
        let (cancel, done): (Arc<AtomicBool>, FromOp<String>) = (Arc::default(), Arc::default());
        let (c, d, ctx) = (cancel.clone(), done.clone(), ctx.clone());
        std::thread::spawn(move || {
            let got = (|| {
                let (client, own) = match rivet_accounts::clients::get(Provider::Google) {
                    Some(own) => (own, true),
                    None => (Provider::Google.builtin().ok_or("Set up your own Google app on the Online Accounts page first.")?, false),
                };
                let tokens = rivet_accounts::oauth::sign_in(Provider::Google, &client, Service::Rivets, &c)?;
                if tokens.email.is_empty() {
                    return Err("Google didn't say which account was signed in to, so it wasn't kept.".to_string());
                }
                rivet_accounts::signins::keep(Provider::Google, &tokens.email, &client, own, Service::Rivets, &tokens).map(|s| s.id)
            })();
            if let Ok(mut x) = d.lock() {
                *x = Some(got);
            }
            ctx.request_repaint();
        });
        self.account_signing = Some(AccountSigning { entry: entry.to_string(), cancel, done });
    }

    /// Adds an account integration reading through the sign-in `account`, or returns the one
    /// already reading through it. Its id.
    fn add_account(&mut self, entry: &str, account: &str) -> String {
        if let Some(i) = self.list.iter().find(|i| i.source == account::SOURCE && i.account == account) {
            let id = i.id.clone();
            self.check(&id);
            return id;
        }
        let e = catalog::get(entry).unwrap_or_default();
        let id = record::new_id(&e.name, &self.list);
        self.list.push(Integration { id: id.clone(), name: e.name, entry: e.id, source: account::SOURCE.into(), account: account.to_string(), ..Default::default() });
        self.save();
        self.check(&id);
        id
    }

    /// Takes a finished Google sign-in, and adds its integration. Its id, when it worked.
    fn finish_account(&mut self) -> Option<String> {
        let got = self.account_signing.as_ref()?.done.lock().ok()?.take()?;
        let s = self.account_signing.take()?;
        match got {
            Ok(account) => Some(self.add_account(&s.entry, &account)),
            Err(e) => {
                self.error = e;
                None
            }
        }
    }

    /// The 1Password integration, when it's added.
    fn onepassword(&self) -> Option<&Integration> {
        self.list.iter().find(|i| i.source == onepassword::SOURCE)
    }

    /// Opens From 1Password under a key field, reading the items on a thread.
    fn open_picker(&mut self, ctx: &egui::Context, at: Pick) {
        let found: FromOp<Vec<onepassword::Item>> = Arc::default();
        if self.path.is_some() {
            let token = self.onepassword().and_then(|i| self.secrets.get(&i.id));
            let (f, ctx) = (found.clone(), ctx.clone());
            std::thread::spawn(move || {
                let got = token.ok_or_else(|| "1Password has no service account token saved. Add it on 1Password's page.".to_string()).and_then(|t| Op::system().items(&t));
                if let Ok(mut x) = f.lock() {
                    *x = Some(got);
                }
                ctx.request_repaint();
            });
        }
        self.picker = Some(Picker { at, query: String::new(), found });
    }

    fn check(&self, id: &str) {
        if let Ok(mut c) = self.checks.lock() {
            c.remove(id);
        }
        self.check_all();
    }

    /// Starts signing in to `address` in the browser, on a thread. `again` is the integration it
    /// signs in to again; None adds a new one from `entry` when it's done.
    fn sign_in(&mut self, ctx: &egui::Context, entry: &str, again: Option<String>, name: String, address: String) {
        if !address.starts_with("https://") && !address.starts_with("http://") {
            self.error = "The address starts with https:// (or http:// for one on this network).".into();
            return;
        }
        self.error.clear();
        let s = Signing { entry: entry.to_string(), again, name: name.clone(), address: address.clone(), cancel: Arc::default(), done: Arc::default() };
        let (cancel, done, ctx) = (s.cancel.clone(), s.done.clone(), ctx.clone());
        std::thread::spawn(move || {
            let got = rivet_integrations::signin::sign_in(&name, &address, &cancel);
            if let Ok(mut d) = done.lock() {
                *d = Some(got);
            }
            ctx.request_repaint();
        });
        self.signing = Some(s);
    }

    /// Takes a finished sign-in: keeps it in the keyring, and adds the integration if it's new.
    /// The id of the integration it was for, when it worked.
    fn finish_sign_in(&mut self) -> Option<String> {
        let got = self.signing.as_ref()?.done.lock().ok()?.take()?;
        let s = self.signing.take()?;
        let grant = match got {
            Ok(g) => g,
            Err(e) => {
                self.error = e;
                return None;
            }
        };
        let id = s.again.clone().unwrap_or_else(|| record::new_id(&s.name, &self.list));
        if let Err(e) = self.secrets.set(&id, &grant.write()) {
            self.error = e;
            return None;
        }
        if s.again.is_none() {
            let source = catalog::get(&s.entry).map_or_else(|| "mcp".to_string(), |e| e.engine);
            self.list.push(Integration { id: id.clone(), name: s.name, entry: s.entry, source, address: s.address, ..Default::default() });
            self.save();
        }
        self.check(&id);
        Some(id)
    }

    /// Keeps a Rivet's request to add an integration as a card. One it already has is dropped;
    /// a repeat replaces the earlier card.
    pub(crate) fn propose(&mut self, rivet: String, conv: Conv, p: Proposal) {
        if self.existing(&p).is_some_and(|i| i.for_rivet(&rivet)) {
            return;
        }
        self.proposals.retain(|x| !(x.rivet == rivet && x.p.name.eq_ignore_ascii_case(&p.name)));
        self.proposals.push(Proposed { rivet, conv, p, key: String::new(), key_ref: String::new() });
    }

    /// The integration already added that a request names.
    fn existing(&self, p: &Proposal) -> Option<&Integration> {
        let entry = entry_for(p);
        self.list.iter().find(|i| i.name.eq_ignore_ascii_case(&p.name) || (entry.id != "mcp" && i.entry == entry.id))
    }

    /// Asks that arrived since the last frame.
    pub fn take_asks(&mut self) -> usize {
        let Some(l) = &self.listener else { return 0 };
        let new: Vec<Pending> = l.asks.try_iter().collect();
        let n = new.len();
        self.asks.extend(new);
        n
    }
}

/// The tool server for a Rivet's provider, when it has an integration this version serves:
/// `riveting integration-mcp RIVET SOCKET STAMP [COMPUTER]`. The stamp changes with its
/// integrations, so the provider starts again with the new list. `computer` is the Rivet's
/// computer's settings when it has one on, where 1Password's run_with_secrets runs.
pub fn tools_for(list: &[Integration], rivet: &str, socket: Option<&std::path::Path>, computer: Option<String>) -> Option<rivet_engine::Tools> {
    if !list.iter().any(|i| i.for_rivet(rivet) && i.served()) {
        return None;
    }
    let program = std::env::current_exe().ok()?;
    let socket = socket.map_or("-".to_string(), |s| s.display().to_string());
    let mut args = vec!["integration-mcp".into(), rivet.to_string(), socket, record::stamp(list, rivet)];
    args.extend(computer);
    Some(rivet_engine::Tools { name: rivet_integrations::NAME.into(), program, args })
}

/// The library entry a request is for: the one with its name, whose address wins over the
/// Rivet's so a familiar name can't point somewhere else, or the bring-your-own entry.
fn entry_for(p: &Proposal) -> Entry {
    catalog::all().into_iter().find(|e| e.id != "mcp" && e.name.eq_ignore_ascii_case(p.name.trim())).or_else(|| catalog::get("mcp")).unwrap_or_default()
}

/// An entry's tile: its service's mark, or its letters, in one color on its color. In Retro the
/// tile is a sticker with an ink outline and a hard shadow.
fn tile(ui: &mut egui::Ui, e: &Entry, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let t = e.tile();
    let fill = Color32::from_rgb(t.fill[0], t.fill[1], t.fill[2]);
    let ink = Color32::from_rgb(t.ink[0], t.ink[1], t.ink[2]);
    let v = ui.visuals().clone();
    let p = ui.painter();
    if theme::retro() {
        rivet_look::ink::sticker(p, rect, &rivet_look::ink::Sticker { fill, ink: theme::retro_frame(&v), shadow: theme::retro_ink(&v), radius: theme::r_button() as f32, tilt: 0.0, lift: 2.0, line: 1.5 });
    } else if rivet_look::palette::luminance(fill) < 0.08 {
        p.rect(rect, r_sm(), fill, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
    } else {
        p.rect_filled(rect, r_sm(), fill);
    }
    let mark = size * 0.58;
    match e.mark().and_then(|svg| mark_texture(ui.ctx(), &e.icon, svg, (mark * ui.ctx().pixels_per_point()).round() as u32)) {
        Some(tex) => theme::paint_tex(p, &tex, egui::Rect::from_center_size(rect.center(), Vec2::splat(mark)), ink),
        None => {
            p.text(rect.center(), egui::Align2::CENTER_CENTER, e.letters(), ui_font(size * 0.4), ink);
        }
    }
}

/// A mark drawn white at `px` pixels, to be tinted, made once per size.
fn mark_texture(ctx: &egui::Context, name: &str, svg: &str, px: u32) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique(("integration-mark", name, px));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let white = svg.replacen("<svg ", "<svg fill=\"#fff\" ", 1);
    let t = ctx.load_texture(format!("integration-mark-{name}-{px}"), rivet_look::icons::render_svg(white.as_bytes(), px)?, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Where a key is read from in 1Password, for a sentence: `Rivets/npm, credential`.
fn ref_text(reference: &str) -> String {
    format!("{}, {}", onepassword::label(reference), reference.rsplit('/').next().unwrap_or(""))
}

/// Items for screenshot runs of From 1Password.
fn sample_items() -> Vec<onepassword::Item> {
    let item = |title: &str, category: &str, fields: &[&str]| onepassword::Item { vault: "Rivets".into(), title: title.into(), category: category.into(), fields: fields.iter().map(|f| onepassword::Field { label: f.to_string(), reference: format!("op://Rivets/{title}/{f}") }).collect() };
    vec![item("Hugging Face", "api credential", &["credential"]), item("npm", "api credential", &["credential"]), item("OpenAI", "api credential", &["credential"]), item("Stripe", "login", &["username", "password"])]
}

/// A key read from 1Password, in place of its field: where it's read from, and Use a Key
/// Instead. True when that's clicked.
fn picked_row(ui: &mut egui::Ui, reference: &str) -> bool {
    ui.horizontal(|ui| {
        ui.label(format!("From 1Password: {}", ref_text(reference)));
        ui.link("Use a Key Instead").clicked()
    })
    .inner
}

/// The entry an integration was added from, or one made from the integration itself.
fn entry_of(i: &Integration) -> Entry {
    catalog::get(&i.entry).map(|e| Entry { name: i.name.clone(), ..e }).unwrap_or_else(|| Entry { id: i.id.clone(), name: i.name.clone(), color: "#555555".into(), ..Default::default() }) // check-app: allow an integration's mark tint, content like the catalog's brand colors
}

impl App {
    /// Answers asks whose Rivet is gone, and says where a new one waits.
    pub(crate) fn integrations_poll(&mut self) {
        if let Some(id) = self.integrations.finish_sign_in().or_else(|| self.integrations.finish_account()).or_else(|| self.integrations.finish_connect()) {
            self.signed_in_from_card(&id);
            self.open_added(&id);
        }
        if self.integrations.take_asks() == 0 {
            return;
        }
        let Some(ask) = self.integrations.asks.last().map(|p| p.ask.clone()) else { return };
        let here = match &self.open {
            Some(Conv::Chat(id)) => *id == ask.rivet,
            Some(Conv::Room(id)) => self.settings.desk.room(id).is_some_and(|r| r.members.contains(&ask.rivet)),
            _ => false,
        };
        if !here || self.view != crate::gui::View::Chat {
            let name = self.settings.desk.rivet(&ask.rivet).map(|r| r.name.clone()).unwrap_or_else(|| "A Rivet".into());
            self.done = Some(format!("{name} is waiting for you to allow a change, in its chat."));
        }
    }

    /// The cards asking before a change, at the end of a conversation with that Rivet in it.
    pub(crate) fn integration_asks(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let in_conv = |rivet: &str| match conv {
            Conv::Chat(id) => id == rivet,
            Conv::Room(id) => self.settings.desk.room(id).is_some_and(|r| r.members.iter().any(|m| m == rivet)),
            Conv::Side(_) => false,
        };
        let shown: Vec<usize> = (0..self.integrations.asks.len()).filter(|i| in_conv(&self.integrations.asks[*i].ask.rivet)).collect();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let mut answered: Option<(usize, Answer)> = None;
        let mut settings_for: Option<String> = None;
        for i in shown {
            let ask = self.integrations.asks[i].ask.clone();
            let who = self.settings.desk.rivet(&ask.rivet).map(|r| (r.name.clone(), r.face.color));
            ui.add_space(12.0);
            let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width().min(580.0));
                ui.horizontal(|ui| {
                    if let Some((_, color)) = &who {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        self.faces.small(ui, r, *color);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(RichText::new("Allow a change?").size(12.0 * rivet_look::fonts::scale()).strong().color(accent));
                        let name = who.as_ref().map_or("A Rivet", |w| w.0.as_str());
                        ui.add(egui::Label::new(RichText::new(format!("{name} wants to use {}: {}", ask.integration, ask.tool)).color(v.strong_text_color())).wrap());
                        if !ask.detail.is_empty() {
                            ui.add(egui::Label::new(RichText::new(&ask.detail).monospace().small().color(v.weak_text_color())).wrap());
                        }
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Allow").color(ui.visuals().selection.stroke.color)))).clicked() {
                                answered = Some((i, Answer::Allow));
                            }
                            if !ask.once && ui.button("Allow for This Chat").on_hover_text(format!("Allow {} again without asking until {name} restarts", ask.tool)).clicked() {
                                answered = Some((i, Answer::Always));
                            }
                            if ui.button("Don't Allow").clicked() {
                                answered = Some((i, Answer::Deny));
                            }
                            if ui.link("Integration settings").on_hover_text(format!("{} in Preferences, Integrations", ask.integration)).clicked() {
                                settings_for = Some(ask.integration.clone());
                            }
                        });
                    });
                });
            });
        }
        if let Some((i, answer)) = answered {
            self.integrations.asks.remove(i).answer(answer);
        }
        self.proposal_cards(ui, conv);
        self.key_warning(ui, conv);
        if let Some(name) = settings_for {
            if let Some(id) = self.integrations.list.iter().find(|x| x.name == name).map(|x| x.id.clone()) {
                self.open_added(&id);
            }
            self.open_integrations();
        }
    }

    /// The cards of Rivets asking to add an integration in this conversation. Adding happens only
    /// on the person's click, and the Rivet reads in the conversation what they chose.
    fn proposal_cards(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let mut done: Option<(usize, String)> = None;
        for idx in 0..self.integrations.proposals.len() {
            if self.integrations.proposals[idx].conv != *conv {
                continue;
            }
            let (rivet, p) = (self.integrations.proposals[idx].rivet.clone(), self.integrations.proposals[idx].p.clone());
            let who = self.settings.desk.rivet(&rivet).map(|r| (r.name.clone(), r.face.color));
            let name = who.as_ref().map_or("A Rivet".to_string(), |w| w.0.clone());
            let e = entry_for(&p);
            let known = e.id != "mcp";
            let shown = if known { e.name.clone() } else { p.name.clone() };
            let address = if known { e.address.clone() } else { p.address.clone() };
            let off = self.integrations.existing(&p).cloned();
            // An app Composio's library has is connected through it, with Connect on the card.
            if off.is_none()
                && let Some(t) = self.integrations.composio_hub().and_then(|_| self.integrations.composio.named(&p.name))
            {
                let ready = self.integrations.composio.library().is_some_and(|l| t.ready(&l.set_up));
                if let Some(said) = self.app_card_in_chat(ui, &name, who.as_ref(), &p.why, &t, ready) {
                    done = Some((idx, said));
                }
                continue;
            }
            ui.add_space(12.0);
            let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width().min(580.0));
                ui.horizontal_top(|ui| {
                    if let Some((_, color)) = &who {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        self.faces.small(ui, r, *color);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        if let Some(i) = &off {
                            ui.label(RichText::new(format!("{name} asks to use {}", i.name)).strong().color(v.strong_text_color()));
                            if !p.why.is_empty() {
                                ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", p.why)).italics()).wrap());
                            }
                            ui.horizontal(|ui| {
                                if ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Allow").color(ui.visuals().selection.stroke.color)))).clicked() {
                                    done = Some((idx, format!("You let {name} use {}.", i.name)));
                                    let others: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
                                    if let Some(x) = self.integrations.list.iter_mut().find(|x| x.id == i.id) {
                                        x.set_for(&rivet, true, &others);
                                    }
                                    self.integrations.save();
                                }
                                if ui.button("Not Now").clicked() {
                                    done = Some((idx, format!("You chose Not Now for {name} using {}.", i.name)));
                                }
                            });
                            return;
                        }
                        ui.label(RichText::new("Add an integration?").size(12.0 * rivet_look::fonts::scale()).strong().color(accent));
                        ui.horizontal(|ui| {
                            tile(ui, &Entry { name: shown.clone(), ..e.clone() }, 30.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(RichText::new(format!("{name} asks to add {shown}")).strong().color(v.strong_text_color()));
                                ui.label(RichText::new(if address.is_empty() { "No address given".to_string() } else { address.clone() }).small().monospace().color(weak));
                            });
                        });
                        if !p.why.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", p.why)).italics()).wrap());
                        }
                        if address.is_empty() && e.needs != "cloud" && e.engine == "mcp" {
                            ui.add(egui::Label::new(RichText::new(format!("{name} didn't say where {shown} is, so it can't be added from here.")).small().color(weak)).wrap());
                            if ui.button("Not Now").clicked() {
                                done = Some((idx, format!("You chose Not Now for {shown}.")));
                            }
                            return;
                        }
                        let sign_in = e.auth == Auth::McpOAuth || e.auth == Auth::OAuth || (!known && p.kind == "sign-in");
                        let wants_key = !sign_in && (e.auth == Auth::ApiKey && (known || p.kind == "key"));
                        if wants_key {
                            let label = if known { e.key.clone() } else { "Token".to_string() };
                            let at = Pick::Card(rivet.clone(), p.name.clone());
                            if self.integrations.proposals[idx].key_ref.is_empty() {
                                ui.horizontal(|ui| {
                                    let key = &mut self.integrations.proposals[idx].key;
                                    ui.add(egui::TextEdit::singleline(key).id(egui::Id::unique(("riveting-proposal-key", idx))).password(true).hint_text(format!("Paste the {}", label.to_lowercase())).desired_width(320.0)).accessible_name(label);
                                    if e.engine != onepassword::SOURCE {
                                        self.op_button(ui, at.clone());
                                    }
                                });
                            } else if picked_row(ui, &self.integrations.proposals[idx].key_ref) {
                                self.integrations.proposals[idx].key_ref.clear();
                            }
                            if let Some(r) = self.picker_part(ui, &at) {
                                self.integrations.proposals[idx].key_ref = r;
                                self.integrations.proposals[idx].key.clear();
                            }
                            if known && !e.key_help.is_empty() {
                                ui.add(egui::Label::new(RichText::new(&e.key_help).small().color(weak)).wrap());
                            }
                        }
                        ui.add(egui::Label::new(RichText::new(format!("Every Rivet can use it. The {} goes into your keyring, and {name} never sees it.", if sign_in { "sign-in" } else { "key" })).small().color(weak)).wrap());
                        ui.horizontal(|ui| {
                            let busy = self.integrations.signing.is_some() || self.integrations.account_signing.is_some();
                            if sign_in {
                                let with = if e.auth == Auth::OAuth { "Google".to_string() } else { shown.clone() };
                                if ui.add_enabled(!busy, rivet_look::widgets::primary(ui, egui::Button::new(RichText::new(format!("Sign In with {with}")).color(ui.visuals().selection.stroke.color)))).clicked() {
                                    if e.auth == Auth::OAuth {
                                        self.integrations.sign_in_account(ui.ctx(), &e.id);
                                    } else {
                                        self.integrations.sign_in(ui.ctx(), &e.id, None, shown.clone(), address.clone());
                                    }
                                }
                            } else {
                                let ready = !wants_key || !self.integrations.proposals[idx].key.trim().is_empty() || !self.integrations.proposals[idx].key_ref.is_empty() || !known;
                                if ui.add_enabled(ready, rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Add Integration").color(ui.visuals().selection.stroke.color)))).clicked() {
                                    self.integrations.key = std::mem::take(&mut self.integrations.proposals[idx].key);
                                    self.integrations.key_ref = std::mem::take(&mut self.integrations.proposals[idx].key_ref);
                                    self.integrations.error.clear();
                                    let page = self.integrations.page.clone();
                                    self.add_integration(&e, shown.clone(), address.clone());
                                    self.integrations.page = page;
                                    if self.integrations.error.is_empty() {
                                        done = Some((idx, format!("You added {shown}. {name} and every other Rivet can use it.")));
                                    }
                                }
                            }
                            if ui.button("Not Now").clicked() {
                                if let Some(s) = self.integrations.signing.as_ref().filter(|s| s.name == shown) {
                                    s.cancel.store(true, Ordering::Relaxed);
                                }
                                if let Some(s) = self.integrations.account_signing.as_ref().filter(|s| s.entry == e.id) {
                                    s.cancel.store(true, Ordering::Relaxed);
                                }
                                done = Some((idx, format!("You chose Not Now for {shown}.")));
                            }
                        });
                        let waiting = self.integrations.signing.as_ref().is_some_and(|s| s.name == shown) || self.integrations.account_signing.as_ref().is_some_and(|s| s.entry == e.id);
                        if waiting {
                            let to = if e.auth == Auth::OAuth { "Google" } else { shown.as_str() };
                            ui.horizontal(|ui| {
                                rivet_look::widgets::spinner(ui);
                                ui.label(RichText::new(format!("Sign in to {to} in the browser window that opened.")).small());
                            });
                        }
                        if !self.integrations.error.is_empty() {
                            ui.label(RichText::new(&self.integrations.error).small().color(theme::status(ui.ctx()).danger));
                        }
                    });
                });
            });
        }
        if let Some((idx, said)) = done {
            let p = self.integrations.proposals.remove(idx);
            if self.settings.desk.push(&p.conv, Line::note(said).now()).is_some() {
                self.save();
            }
        }
    }

    /// Offered in place of sending a message that looks like a key.
    fn key_warning(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        if self.integrations.key_warn.as_deref() != Some(conv.key().as_str()) {
            return;
        }
        let v = ui.visuals().clone();
        let warn = theme::status(ui.ctx()).warning;
        ui.add_space(12.0);
        egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, warn, 0.08)).corner_radius(r_md()).stroke(Stroke::new(1.0, warn.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width().min(580.0));
            ui.label(RichText::new("This looks like a key. Add it as an integration instead?").strong());
            ui.add(egui::Label::new(RichText::new("Sent in a message, it stays in the chat and the Rivet sees it.").small().color(v.weak_text_color())).wrap());
            ui.horizontal(|ui| {
                if ui.button("Add Integration").clicked() {
                    self.integrations.key_warn = None;
                    self.open_integrations();
                }
                if ui.button("Send Anyway").clicked() {
                    self.integrations.key_ok = true;
                    self.send();
                }
            });
        });
    }

    /// Removes the cards a finished sign-in answered, and says so in their conversations.
    fn signed_in_from_card(&mut self, id: &str) {
        let Some(name) = self.integrations.list.iter().find(|i| i.id == id).map(|i| i.name.clone()) else { return };
        let answered: Vec<Proposed> = self.integrations.proposals.extract_if(.., |p| entry_for(&p.p).name.eq_ignore_ascii_case(&name) || p.p.name.eq_ignore_ascii_case(&name)).collect();
        for p in answered {
            self.settings.desk.push(&p.conv, Line::note(format!("You signed in to {name}. Every Rivet can use it.")).now());
        }
        self.save();
    }

    /// Preferences, Integrations: the library, an entry's page, or an added integration's page.
    pub(crate) fn integrations_page(&mut self, ui: &mut egui::Ui) {
        // Composio's apps come from the server while the Rivets live on one that has them.
        let server = self.cloud.server.clone().filter(|_| self.settings.on_cloud);
        self.integrations.composio_from(server.as_ref());
        self.integrations.composio_server_poll(ui.ctx());
        match self.integrations.page.clone() {
            Page::Library => self.library(ui),
            Page::Entry(id) => match catalog::get(&id) {
                Some(e) => self.entry_page(ui, &e),
                None => self.integrations.page = Page::Library,
            },
            Page::Added(id) => match self.integrations.list.iter().find(|i| i.id == id).cloned() {
                Some(i) => self.added_page(ui, &i),
                None => self.integrations.page = Page::Library,
            },
            Page::App(slug) => self.app_page(ui, &slug),
        }
    }

    fn library(&mut self, ui: &mut egui::Ui) {
        let weak = ui.visuals().weak_text_color();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Keys stay in your keyring.").color(weak));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                rivet_look::search::SearchBox::new(&mut self.integrations.query, "riveting-library-search", "Search the library").width(220.0).show(ui);
            });
        });
        let query = self.integrations.query.clone();
        let server = self.integrations.composio.server_view().cloned();
        // With Composio on the server, its apps there take the place of this computer's Composio.
        let shows = |i: &Integration| entry_of(i).matches(&query) || i.name.to_lowercase().contains(&query.to_lowercase());
        let added: Vec<Integration> = self.integrations.list.iter().filter(|i| (server.is_none() || !matches!(i.source.as_str(), composio::SOURCE | composio::APP_SOURCE)) && shows(i)).cloned().collect();
        let on_server: Vec<Integration> = server.iter().flat_map(|o| o.apps.iter()).filter(|i| shows(i)).cloned().collect();
        if !on_server.is_empty() {
            ui.add_space(14.0);
            ui.label(RichText::new("Connected on your Burrow").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            ui.add_space(2.0);
            for i in on_server {
                if self.added_row(ui, &i) {
                    self.open_app(&i.entry);
                }
            }
        }
        if !added.is_empty() {
            ui.add_space(14.0);
            ui.label(RichText::new("Added").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            ui.add_space(2.0);
            for i in added {
                if self.added_row(ui, &i) {
                    self.open_added(&i.id);
                }
            }
        }
        if let Some(o) = &server {
            self.server_composio(ui, o);
        }
        // With Composio on a person's own id, its apps fill the library, and an app it has
        // shows once, through Composio.
        let apps = if self.integrations.composio_apps_on() {
            let ctx = ui.ctx().clone();
            self.integrations.read_library(&ctx, false);
            self.integrations.composio.library()
        } else {
            None
        };
        // Composio's own entry adds a key on this computer, which Rivets on the server don't use.
        let entries: Vec<Entry> = catalog::all().into_iter().filter(|e| e.matches(&query) && apps.as_ref().is_none_or(|l| !composio_view::covered(e, l)) && (server.is_none() || e.engine != composio::SOURCE)).collect();
        if let Some(lib) = &apps {
            self.composio_apps(ui, lib, &query);
        } else if self.integrations.composio_apps_on() {
            ui.add_space(14.0);
            let problem = self.integrations.composio.problem.lock().map(|p| p.clone()).unwrap_or_default();
            if self.integrations.composio.reading.load(Ordering::Relaxed) || problem.is_empty() {
                ui.horizontal(|ui| {
                    rivet_look::widgets::spinner(ui);
                    ui.label(RichText::new("Reading Composio's apps…").color(weak));
                });
            } else {
                ui.add(egui::Label::new(RichText::new(problem).color(theme::status(ui.ctx()).warning)).wrap());
                if ui.button("Try Again").clicked() {
                    let ctx = ui.ctx().clone();
                    self.integrations.read_library(&ctx, true);
                }
            }
        }
        if entries.is_empty() && self.integrations.list.is_empty() && apps.is_none() {
            ui.add_space(20.0);
            ui.label(RichText::new("Nothing in the library matches that.").color(weak));
            return;
        }
        if entries.is_empty() {
            return;
        }
        let cloud = self.cloud.server.is_some();
        ui.add_space(14.0);
        ui.label(RichText::new(if apps.is_some() { "More ways to connect" } else { "Library" }).size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        ui.add_space(2.0);
        if apps.is_none() {
            ui.horizontal_wrapped(|ui| {
                let mut pick = |ui: &mut egui::Ui, label: &str, value: Option<String>| {
                    if ui.selectable_label(self.integrations.category == value, label).clicked() {
                        self.integrations.category = value;
                    }
                };
                pick(ui, "All", None);
                for cat in catalog::categories(&catalog::all()) {
                    pick(ui, &cat.clone(), Some(cat));
                }
            });
        }
        ui.add_space(6.0);
        {
            let category = if apps.is_some() { None } else { self.integrations.category.clone() };
            let in_cat: Vec<&Entry> = entries.iter().filter(|e| category.as_ref().is_none_or(|c| *c == e.category)).collect();
            let per_row = if ui.available_width() >= 560.0 { 3 } else { 2 };
            let w = (ui.available_width() - 8.0 * (per_row - 1) as f32) / per_row as f32;
            for row in in_cat.chunks(per_row) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(8.0);
                    for e in row.iter().copied() {
                        let added = e.id != "mcp" && self.integrations.list.iter().any(|i| i.entry == e.id);
                        let badge = if added {
                            Some("Added")
                        } else if e.ready(cloud) == Ready::NeedsCloud {
                            Some("Needs Burrow Bubble")
                        } else if e.engine == onepassword::SOURCE && !self.integrations.op_installed {
                            Some("Needs the 1Password CLI")
                        } else {
                            None
                        };
                        if self.entry_card(ui, e, badge, w) {
                            match self.integrations.list.iter().find(|i| i.entry == e.id && added) {
                                Some(i) => {
                                    let id = i.id.clone();
                                    self.open_added(&id);
                                }
                                None => self.open_entry(e),
                            }
                        }
                    }
                });
                ui.add_space(8.0);
            }
        }
    }

    fn entry_card(&mut self, ui: &mut egui::Ui, e: &Entry, badge: Option<&str>, w: f32) -> bool {
        let v = ui.visuals().clone();
        let resp = egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)).corner_radius(r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(w - 22.0);
            ui.set_height(58.0);
            ui.horizontal_top(|ui| {
                tile(ui, e, 34.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(&e.name).strong().color(v.strong_text_color()));
                    ui.add(egui::Label::new(RichText::new(&e.about).small().color(v.weak_text_color())).wrap().truncate());
                    match badge {
                        Some(b) => ui.label(RichText::new(b).small().color(if b == "Added" { theme::status(ui.ctx()).success } else { theme::status(ui.ctx()).warning })),
                        None => ui.label(RichText::new(&e.category).small().color(v.weak_text_color())),
                    };
                });
            });
        });
        let r = ui.interact(resp.response.rect, ui.scope_id().with(("integration-entry", &e.id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.hovered() {
            ui.painter().rect_stroke(resp.response.rect, r_md(), Stroke::new(1.0, v.selection.bg_fill), egui::StrokeKind::Inside);
        }
        r.clicked()
    }

    /// One added integration: its tile, name, who has it, and how changes go. True when clicked.
    fn added_row(&mut self, ui: &mut egui::Ui, i: &Integration) -> bool {
        let v = ui.visuals().clone();
        let e = entry_of(i);
        let who = self.who_text(i);
        let resp = egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                match self.integrations.composio.library().and_then(|l| l.get(&i.entry).cloned()).filter(|_| i.source == composio::APP_SOURCE) {
                    Some(t) => self.app_tile(ui, &t, 32.0),
                    None => tile(ui, &e, 32.0),
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(&i.name).strong().color(v.strong_text_color()));
                    let changes = if i.changes == Changes::Ask { "changes ask first" } else { "changes run without asking" };
                    let line = if i.source == composio::SOURCE && !i.account.is_empty() {
                        match self.integrations.list.iter().filter(|x| x.source == composio::APP_SOURCE).count() {
                            1 => "1 app connected".to_string(),
                            n => format!("{n} apps connected"),
                        }
                    } else {
                        format!("{who} · {changes}")
                    };
                    ui.label(RichText::new(line).small().color(v.weak_text_color()));
                });
            });
        });
        ui.add_space(6.0);
        ui.interact(resp.response.rect, ui.scope_id().with(("integration-added", &i.id, &i.source)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    fn who_text(&self, i: &Integration) -> String {
        if i.who == Who::All {
            return "Every Rivet".into();
        }
        let names: Vec<String> = self.settings.desk.visible().filter(|r| i.rivets.contains(&r.id)).map(|r| r.name.clone()).collect();
        if names.is_empty() { "No Rivet yet".into() } else { names.join(", ") }
    }

    fn open_entry(&mut self, e: &Entry) {
        let n = &mut self.integrations;
        n.page = Page::Entry(e.id.clone());
        n.name = if e.category == "Bring your own" { String::new() } else { e.name.clone() };
        n.address.clear();
        n.key.clear();
        n.header.clear();
        n.command.clear();
        n.env = vec![(String::new(), String::new())];
        n.key_ref.clear();
        n.picker = None;
        n.error.clear();
        if e.auth == Auth::OAuth && n.path.is_some() {
            n.signins = rivet_accounts::signins::list().into_iter().filter(|s| s.provider == Some(Provider::Google) && s.covers(Service::Rivets)).collect();
        }
    }

    fn open_added(&mut self, id: &str) {
        let n = &mut self.integrations;
        n.page = Page::Added(id.to_string());
        n.key.clear();
        n.open_env(id);
        n.picker = None;
        n.error.clear();
        n.removing = false;
        n.composio.confirm = false;
        n.composio.tool_query.clear();
        n.hub_kind = n.list.iter().find(|i| i.id == id && i.source == composio::SOURCE).and_then(|i| n.secrets.get(&i.id)).map(|k| composio::kind(&k));
    }

    fn back(&mut self, ui: &mut egui::Ui) {
        if ui.button("‹ Library").clicked() {
            self.integrations.page = Page::Library;
            self.integrations.key.clear();
        }
        ui.add_space(8.0);
    }

    fn integration_heading(ui: &mut egui::Ui, e: &Entry, sub: &str) {
        ui.horizontal(|ui| {
            tile(ui, e, 52.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(&e.name).size(20.0 * rivet_look::fonts::scale()).strong());
                ui.label(RichText::new(sub).color(ui.visuals().weak_text_color()));
            });
        });
    }

    fn entry_page(&mut self, ui: &mut egui::Ui, e: &Entry) {
        self.back(ui);
        let weak = ui.visuals().weak_text_color();
        Self::integration_heading(ui, e, &e.category);
        ui.add_space(8.0);
        ui.label(&e.about);
        ui.add_space(10.0);
        let cloud = self.cloud.server.clone();
        if e.ready(cloud.is_some()) == Ready::NeedsCloud {
            ui.add(egui::Label::new(RichText::new("This one needs a Burrow Bubble server. Pair this computer with yours, then add it.").color(theme::status(ui.ctx()).warning)).wrap());
            if ui.button("Open Burrow Bubble").clicked() {
                self.integrations.to_cloud = true;
            }
            return;
        }
        if e.engine == activepieces::SOURCE {
            self.activepieces_part(ui, e);
            return;
        }
        if e.auth == Auth::McpOAuth {
            self.sign_in_part(ui, e, None);
            return;
        }
        if e.auth == Auth::OAuth {
            self.account_part(ui, e);
            return;
        }
        if e.engine == local::SOURCE {
            self.local_part(ui, e);
            return;
        }
        let w = ui.available_width().min(460.0);
        let is_op = e.engine == onepassword::SOURCE;
        if is_op && !self.onepassword_steps(ui) {
            return;
        }
        let n = &mut self.integrations;
        if e.asks_address() {
            ui.label(RichText::new("Name").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            ui.add(egui::TextEdit::singleline(&mut n.name).hint_text("What your Rivets call it").desired_width(w)).accessible_name("Name");
            ui.label(RichText::new("Address").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            ui.add(egui::TextEdit::singleline(&mut n.address).hint_text(if e.engine == api::SOURCE { "https://api.example.org/v1" } else { "https://example.org/mcp" }).desired_width(w)).accessible_name("Address");
        }
        if e.engine == api::SOURCE {
            ui.label(RichText::new("Key header").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            ui.add(egui::TextEdit::singleline(&mut n.header).hint_text("Authorization").desired_width(w)).accessible_name("Key header");
            ui.add(egui::Label::new(RichText::new("Empty sends the key as a bearer token. Rivets can only reach this address.").small().color(weak)).wrap());
        }
        ui.label(RichText::new(&e.key).size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        let mut enter = false;
        if self.integrations.key_ref.is_empty() {
            let beside = !is_op && self.integrations.onepassword().is_some();
            ui.horizontal(|ui| {
                let field = ui.add(egui::TextEdit::singleline(&mut self.integrations.key).id(egui::Id::unique(KEY_FIELD)).password(true).hint_text(format!("Paste the {}", e.key_in_sentence())).desired_width(if beside { w - 128.0 } else { w })).accessible_name(&e.key);
                enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if beside {
                    self.op_button(ui, Pick::Entry);
                }
            });
        } else if picked_row(ui, &self.integrations.key_ref) {
            self.integrations.key_ref.clear();
        }
        if let Some(r) = self.picker_part(ui, &Pick::Entry) {
            self.integrations.key_ref = r;
            self.integrations.key.clear();
        }
        let n = &mut self.integrations;
        if !is_op {
            ui.add(egui::Label::new(RichText::new(&e.key_help).small().color(weak)).wrap());
        }
        ui.add_space(6.0);
        let kept = if !n.key_ref.is_empty() {
            "Riveting reads the key from 1Password when a Rivet needs it. Rivets never see it, and it isn't in any chat."
        } else if is_op {
            "The token goes into your keyring. Rivets never see it, and it isn't in any chat."
        } else {
            "The key goes into your keyring. Rivets never see it, and it isn't in any chat."
        };
        ui.add(egui::Label::new(RichText::new(kept).small().color(weak)).wrap());
        ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's added.").small().color(weak)).wrap());
        if !n.error.is_empty() {
            ui.label(RichText::new(&n.error).color(theme::status(ui.ctx()).danger));
        }
        ui.add_space(8.0);
        let address = if is_op {
            String::new()
        } else if e.needs == "cloud" {
            cloud.map(|s| format!("{}/mcp", s.url.trim_end_matches('/'))).unwrap_or_default()
        } else if e.asks_address() {
            n.address.trim().to_string()
        } else {
            e.address.clone()
        };
        let name = if e.asks_address() { n.name.trim().to_string() } else { e.name.clone() };
        let ready = (is_op || !address.is_empty()) && !name.is_empty() && (matches!(e.id.as_str(), "mcp" | "api") || !n.key.is_empty() || !n.key_ref.is_empty());
        let add = ui.add_enabled(ready, rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Add Integration").color(ui.visuals().selection.stroke.color)))).clicked() || (enter && ready);
        if add {
            self.add_integration(e, name.clone(), address.clone());
        }
        if e.asks_address() && e.engine == "mcp" && self.integrations.signing.is_none() {
            ui.add_space(4.0);
            let can = !address.is_empty() && !name.is_empty();
            if ui.add_enabled(can, egui::Button::new("Sign In Instead")).on_hover_text("For a server with a sign-in of its own, in your browser").clicked() {
                self.integrations.sign_in(ui.ctx(), &e.id, None, name, address);
            }
        }
        self.waiting_part(ui, &e.id);
    }

    /// Where Activepieces is on the paired Burrow Bubble server, as the server says; it asks the
    /// server when it hasn't yet.
    fn activepieces_url(&mut self) -> Option<String> {
        if self.cloud.integrations.is_none() && !self.cloud.reading_integrations && self.cloud.online == Some(true) {
            self.cloud.read_integrations(&self.ctx);
        }
        self.cloud.integrations.as_ref()?.get("activepieces")?.get("url")?.as_str().and_then(activepieces::address)
    }

    /// Activepieces' entry: signing in to it on the paired server, and where apps are connected.
    fn activepieces_part(&mut self, ui: &mut egui::Ui, e: &Entry) {
        let weak = ui.visuals().weak_text_color();
        let Some(url) = self.activepieces_url() else {
            let text = if self.cloud.integrations.is_none() { "Asking your Burrow about Activepieces…" } else { "Your Burrow doesn't run Activepieces. Its owner can add it beside the server." };
            ui.add(egui::Label::new(RichText::new(text).color(weak)).wrap());
            return;
        };
        let at = Entry { address: activepieces::mcp_address(&url), ..e.clone() };
        self.sign_in_part(ui, &at, None);
        self.activepieces_apps(ui, e, &url);
    }

    /// Where Activepieces' apps are connected, and what one that signs in needs.
    fn activepieces_apps(&mut self, ui: &mut egui::Ui, e: &Entry, url: &str) {
        ui.add_space(14.0);
        ui.label(RichText::new("Apps").size(12.0 * rivet_look::fonts::scale()).strong().color(ui.visuals().weak_text_color()));
        ui.add(egui::Label::new(format!("Your Rivets use the apps you connect in Activepieces. {}", e.note)).wrap());
        ui.add_space(4.0);
        if ui.button("Open Activepieces").on_hover_text(url).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
    }

    /// Sign In for an entry whose server has its own sign-in, or for an added integration
    /// (`again`) to sign in to again.
    fn sign_in_part(&mut self, ui: &mut egui::Ui, e: &Entry, again: Option<&Integration>) {
        let weak = ui.visuals().weak_text_color();
        let name = again.map_or_else(|| e.name.clone(), |i| i.name.clone());
        if again.is_none() {
            ui.add(egui::Label::new(RichText::new(format!("You sign in to {name} in your browser, and choose there what your Rivets can reach.")).color(weak)).wrap());
            ui.add(egui::Label::new(RichText::new("The sign-in goes into your keyring. Rivets never see it, and it isn't in any chat.").small().color(weak)).wrap());
            ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's added.").small().color(weak)).wrap());
            ui.add_space(8.0);
        }
        if !self.integrations.error.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.integrations.error).color(theme::status(ui.ctx()).danger)).wrap());
            ui.add_space(4.0);
        }
        match &self.integrations.signing {
            Some(s) if s.entry == e.id && s.again.as_deref() == again.map(|i| i.id.as_str()) => {}
            Some(s) => {
                ui.label(RichText::new(format!("Finish signing in to {} first.", s.name)).color(weak));
            }
            None => {
                let label = if again.is_some() { "Sign In Again".to_string() } else { format!("Sign In with {name}") };
                let button = rivet_look::widgets::primary(ui, egui::Button::new(RichText::new(label).color(ui.visuals().selection.stroke.color)));
                if ui.add(button).clicked() {
                    let address = again.map_or_else(|| e.address.clone(), |i| i.address.clone());
                    self.integrations.sign_in(ui.ctx(), &e.id, again.map(|i| i.id.clone()), name, address);
                }
            }
        }
        self.waiting_part(ui, &e.id);
    }

    /// While a sign-in for this entry waits on the browser: what to do, and Stop.
    fn waiting_part(&mut self, ui: &mut egui::Ui, entry: &str) {
        let Some(s) = self.integrations.signing.as_ref().filter(|s| s.entry == entry) else { return };
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            rivet_look::widgets::spinner(ui);
            ui.label(format!("Sign in to {} in the browser window that opened.", s.name));
        });
        ui.add(egui::Label::new(RichText::new("Riveting waits 5 minutes. If no window opened, check your browser.").small().color(ui.visuals().weak_text_color())).wrap());
        if ui.button("Stop").clicked() {
            s.cancel.store(true, Ordering::Relaxed);
        }
    }

    fn add_integration(&mut self, e: &Entry, name: String, address: String) {
        let is_op = e.engine == onepassword::SOURCE;
        if !is_op && !address.starts_with("https://") && !address.starts_with("http://") {
            self.integrations.error = "The address starts with https:// (or http:// for one on this network).".into();
            return;
        }
        if e.engine == api::SOURCE && !self.integrations.header.trim().chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            self.integrations.error = "A header's name is letters, digits and dashes, such as X-API-Key.".into();
            return;
        }
        let n = &mut self.integrations;
        let id = record::new_id(&name, &n.list);
        let key = std::mem::take(&mut n.key);
        // Composio on a project key gets the person's own id, which puts its apps in the
        // library; on a Connect key its sandbox starts off.
        let (composio_user, composio_off) = match (e.engine == composio::SOURCE, composio::kind(&key)) {
            (true, composio::Kind::Project) if !key.trim().is_empty() => (composio::new_user(), Vec::new()),
            (true, _) => (String::new(), composio::OFF_AT_FIRST.iter().map(|t| t.to_string()).collect()),
            _ => (String::new(), Vec::new()),
        };
        if !key.trim().is_empty()
            && let Err(err) = n.secrets.set(&id, key.trim())
        {
            n.error = err;
            return;
        }
        let key_ref = std::mem::take(&mut n.key_ref);
        let tools_off = if is_op { onepassword::OFF_AT_FIRST.iter().map(|t| t.to_string()).collect() } else { composio_off };
        let header = if e.engine == api::SOURCE { n.header.trim().to_string() } else { String::new() };
        let hub = !composio_user.is_empty();
        n.list.push(Integration { id: id.clone(), name, entry: e.id.clone(), source: e.engine.clone(), address, key_ref, tools_off, header, account: composio_user, ..Default::default() });
        n.save();
        n.check(&id);
        if hub {
            n.page = Page::Library;
            return;
        }
        self.open_added(&id);
    }

    /// An MCP server on this computer's page before it's added: its name, its command and the
    /// values it needs.
    fn local_part(&mut self, ui: &mut egui::Ui, e: &Entry) {
        let weak = ui.visuals().weak_text_color();
        let w = ui.available_width().min(460.0);
        let n = &mut self.integrations;
        ui.label(RichText::new("Name").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        ui.add(egui::TextEdit::singleline(&mut n.name).hint_text("What your Rivets call it").desired_width(w)).accessible_name("Name");
        ui.label(RichText::new("Command").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        ui.add(egui::TextEdit::singleline(&mut n.command).hint_text("npx -y @playwright/mcp").code_editor().desired_width(w)).accessible_name("Command");
        ui.add(egui::Label::new(RichText::new("Riveting starts it for each Rivet that uses it. A Rivet with a computer runs it there.").small().color(weak)).wrap());
        self.env_rows(ui, w, false);
        let n = &mut self.integrations;
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new("Values go into your keyring and the server's environment, never into a chat.").small().color(weak)).wrap());
        ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's added.").small().color(weak)).wrap());
        if !n.error.is_empty() {
            ui.label(RichText::new(&n.error).color(theme::status(ui.ctx()).danger));
        }
        ui.add_space(8.0);
        let ready = !n.name.trim().is_empty() && !n.command.trim().is_empty();
        if ui.add_enabled(ready, rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Add Integration").color(ui.visuals().selection.stroke.color)))).clicked() {
            let Some(values) = self.typed_env() else { return };
            let n = &mut self.integrations;
            let id = record::new_id(n.name.trim(), &n.list);
            if values.iter().any(|(_, v)| !v.is_empty())
                && let Err(err) = n.secrets.set(&id, &local::secret(&values))
            {
                n.error = err;
                return;
            }
            let env = values.into_iter().map(|(k, _)| k).collect();
            n.list.push(Integration { id: id.clone(), name: n.name.trim().to_string(), entry: e.id.clone(), source: local::SOURCE.into(), command: n.command.trim().to_string(), env, ..Default::default() });
            n.save();
            n.check(&id);
            self.open_added(&id);
        }
    }

    /// The environment's rows: a name and a masked value each, and Add Variable. Once `saved`,
    /// an empty value keeps the one in the keyring.
    fn env_rows(&mut self, ui: &mut egui::Ui, w: f32, saved: bool) {
        let weak = ui.visuals().weak_text_color();
        ui.label(RichText::new("Environment").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        let mut gone = None;
        for (at, (name, value)) in self.integrations.env.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(name).hint_text("NAME").code_editor().desired_width(w * 0.42)).accessible_name("Variable name");
                let hint = if saved && !name.is_empty() { "Saved. Paste to replace it" } else { "Value" };
                ui.add(egui::TextEdit::singleline(value).id(egui::Id::unique((KEY_FIELD, at))).password(true).hint_text(hint).desired_width(w * 0.58 - 40.0)).accessible_name("Value");
                if ui.small_button("✕").on_hover_text("Remove this variable").clicked() {
                    gone = Some(at);
                }
            });
        }
        if let Some(at) = gone {
            self.integrations.env.remove(at);
        }
        if ui.button("Add Variable").clicked() {
            self.integrations.env.push((String::new(), String::new()));
        }
    }

    /// The rows as typed, with blank ones left out, or None (with the error shown) when a name
    /// can't be one.
    fn typed_env(&mut self) -> Option<Vec<(String, String)>> {
        let n = &mut self.integrations;
        let rows: Vec<(String, String)> = n.env.iter().map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).filter(|(k, v)| !k.is_empty() || !v.is_empty()).collect();
        if let Some((k, _)) = rows.iter().find(|(k, _)| !local::env_name(k)) {
            n.error = if k.is_empty() { "A value needs a name.".into() } else { format!("{k} can't be a variable's name. Use letters, digits and underscores.") };
            return None;
        }
        n.error.clear();
        Some(rows)
    }

    /// 1Password's setup, before its token field. False when the CLI isn't installed, and then
    /// the page ends with how to install it.
    fn onepassword_steps(&mut self, ui: &mut egui::Ui) -> bool {
        let weak = ui.visuals().weak_text_color();
        let step = |ui: &mut egui::Ui, n: &str, text: &str, link: Option<(&str, &str)>| {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new(n).strong());
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(text).wrap());
                    if let Some((words, url)) = link {
                        ui.hyperlink_to(words, url);
                    }
                });
            });
            ui.add_space(4.0);
        };
        step(ui, "1.", "Make a vault called Rivets, and move in the items your Rivets may use.", Some(("Open 1Password.com", "https://start.1password.com/")));
        step(ui, "2.", "Make a service account with read access to that vault only. Give it write access only if Rivets should save new logins.", Some(("How to make a service account", "https://developer.1password.com/docs/service-accounts/get-started/")));
        step(ui, "3.", "Paste its token here.", None);
        ui.add(egui::Label::new(RichText::new("No Rivet sees a value unless you turn on Read a secret into the chat.").small().color(weak)).wrap());
        ui.add_space(8.0);
        if self.integrations.op_installed {
            return true;
        }
        ui.add(egui::Label::new(RichText::new("Needs the 1Password CLI. Install it from 1Password's package repository, then open this page again.").color(theme::status(ui.ctx()).warning)).wrap());
        ui.hyperlink_to("How to install the 1Password CLI", onepassword::INSTALL);
        if ui.button("Check Again").clicked() {
            self.integrations.op_installed = Op::installed();
        }
        false
    }

    /// An account entry's page: the Google sign-ins already here that read calendars, and Sign In
    /// with Google.
    fn account_part(&mut self, ui: &mut egui::Ui, e: &Entry) {
        let weak = ui.visuals().weak_text_color();
        ui.add(egui::Label::new(RichText::new("Riveting asks Google only to read your calendars, so no Rivet can change them.").color(weak)).wrap());
        ui.add(egui::Label::new(RichText::new("The sign-in goes into your keyring. Rivets never see it, and it isn't in any chat.").small().color(weak)).wrap());
        ui.add(egui::Label::new(RichText::new("Every Rivet can use it. You can choose which ones once it's added.").small().color(weak)).wrap());
        ui.add_space(8.0);
        if self.integrations.path.is_some() && Provider::Google.builtin().is_none() && !rivet_accounts::clients::has(Provider::Google) {
            ui.add(egui::Label::new(RichText::new("Set up your own Google app on the Online Accounts page in Rivet Manager or Rivet Shell first.").color(theme::status(ui.ctx()).warning)).wrap());
            if ui.link("How to Make a Google App").clicked() {
                let _ = rivet_xdg::launch::open_url(&rivet_accounts::own_app_docs(Provider::Google));
            }
            return;
        }
        if !self.integrations.error.is_empty() {
            ui.add(egui::Label::new(RichText::new(&self.integrations.error).color(theme::status(ui.ctx()).danger)).wrap());
            ui.add_space(4.0);
        }
        let here = self.integrations.signins.clone();
        if !here.is_empty() {
            ui.label(RichText::new("Already signed in on this computer").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
            for s in here {
                ui.horizontal(|ui| {
                    ui.label(&s.user);
                    if ui.button("Use This Account").on_hover_text("Rivet Calendar or Rivet Mail signed in to it. Rivets only read its calendars.").clicked() {
                        if self.integrations.path.is_some()
                            && let Err(err) = rivet_accounts::signins::adopt(&s.id, Service::Rivets)
                        {
                            self.integrations.error = err;
                            return;
                        }
                        let id = self.integrations.add_account(&e.id, &s.id);
                        self.open_added(&id);
                    }
                });
            }
            ui.add_space(8.0);
        }
        self.account_waiting(ui, &e.id, false);
    }

    /// Sign In with Google, or, while a sign-in waits on the browser, what to do and Stop.
    /// `again` is for an account integration already added.
    fn account_waiting(&mut self, ui: &mut egui::Ui, entry: &str, again: bool) {
        match &self.integrations.account_signing {
            Some(s) => {
                ui.horizontal(|ui| {
                    rivet_look::widgets::spinner(ui);
                    ui.label("Sign in to Google in the browser window that opened.");
                });
                ui.add(egui::Label::new(RichText::new("Riveting waits 5 minutes. If no window opened, check your browser.").small().color(ui.visuals().weak_text_color())).wrap());
                if ui.button("Stop").clicked() {
                    s.cancel.store(true, Ordering::Relaxed);
                }
            }
            None => {
                let label = if again { "Sign In Again" } else { "Sign In with Google" };
                if ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new(label).color(ui.visuals().selection.stroke.color)))).clicked() {
                    self.integrations.sign_in_account(ui.ctx(), entry);
                }
            }
        }
    }

    /// From 1Password, beside a key field, when 1Password is added.
    fn op_button(&mut self, ui: &mut egui::Ui, at: Pick) {
        if self.integrations.onepassword().is_none() || self.integrations.picker.as_ref().is_some_and(|p| p.at == at) {
            return;
        }
        if ui.button("From 1Password").on_hover_text("Use a key kept in 1Password. Riveting reads it when a Rivet needs it.").clicked() {
            self.integrations.open_picker(ui.ctx(), at);
        }
    }

    /// The From 1Password list under the key field `at`, while it's open: the items' names and
    /// fields, never their values. The reference picked, once one is.
    fn picker_part(&mut self, ui: &mut egui::Ui, at: &Pick) -> Option<String> {
        let p = self.integrations.picker.as_mut().filter(|p| p.at == *at)?;
        let v = ui.visuals().clone();
        let found = p.found.lock().ok().and_then(|f| f.clone());
        let (mut chosen, mut close) = (None, false);
        ui.add_space(4.0);
        egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)).corner_radius(r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width().min(460.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new("From 1Password").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| close = ui.button("Close").clicked());
            });
            match found {
                None => {
                    ui.horizontal(|ui| {
                        rivet_look::widgets::spinner(ui);
                        ui.label("Reading your vaults…");
                    });
                }
                Some(Err(e)) => {
                    ui.add(egui::Label::new(RichText::new(e).color(theme::status(ui.ctx()).danger)).wrap());
                }
                Some(Ok(items)) => {
                    rivet_look::search::SearchBox::new(&mut p.query, "riveting-1password-search", "Search your items").show(ui);
                    let q = p.query.trim().to_lowercase();
                    let shown: Vec<&onepassword::Item> = items.iter().filter(|i| q.is_empty() || i.title.to_lowercase().contains(&q)).collect();
                    egui::ScrollArea::vertical().max_height(170.0).auto_shrink([false, true]).show(ui, |ui| {
                        for item in &shown {
                            for f in &item.fields {
                                ui.horizontal(|ui| {
                                    if ui.selectable_label(false, format!("{}, {}", item.title, f.label)).clicked() {
                                        chosen = Some(f.reference.clone());
                                    }
                                    ui.label(RichText::new(format!("{} vault", item.vault)).small().color(v.weak_text_color()));
                                });
                            }
                        }
                    });
                    if shown.is_empty() {
                        ui.add(egui::Label::new(RichText::new("No items match. Move the item into a vault your service account reaches.").small().color(v.weak_text_color())).wrap());
                    }
                }
            }
            ui.add(egui::Label::new(RichText::new("Only names are shown here. The value stays in 1Password until a Rivet's call needs it.").small().color(v.weak_text_color())).wrap());
        });
        if chosen.is_some() || close {
            self.integrations.picker = None;
        }
        chosen
    }

    fn added_page(&mut self, ui: &mut egui::Ui, i: &Integration) {
        self.back(ui);
        let weak = ui.visuals().weak_text_color();
        let e = entry_of(i);
        let app = i.source == composio::APP_SOURCE;
        let hub_apps = i.source == composio::SOURCE && !i.account.is_empty();
        let toolkit = if app { self.integrations.composio.library().and_then(|l| l.get(&i.entry).cloned()) } else { None };
        if let Some(t) = &toolkit {
            self.app_heading(ui, t, &i.name);
        } else {
            Self::integration_heading(
                ui,
                &e,
                if app {
                    "Through Composio"
                } else if !i.command.is_empty() {
                    &i.command
                } else if i.address.is_empty() {
                    &e.category
                } else {
                    &i.address
                },
            );
        }
        let mut changed: Option<Integration> = None;
        let section = |ui: &mut egui::Ui, text: &str| {
            ui.add_space(14.0);
            ui.label(RichText::new(text).size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        };
        // An app on a server that doesn't let this device change it is shown as it is.
        let on_server = app && self.integrations.composio.on_server();
        if on_server && self.integrations.composio.server_view().is_some_and(|o| !o.can_change) {
            ui.disable();
        }
        if app {
            self.app_account(ui, i);
            section(ui, "Tools");
            self.app_tools(ui, i, &mut changed);
        } else if hub_apps {
            self.hub_apps(ui);
        }
        if !app && !hub_apps {
            section(ui, "Tools");
        }
        let check = if app || hub_apps { None } else { self.integrations.checks.lock().ok().and_then(|c| c.get(&i.id).cloned()) };
        if !app && !hub_apps {
            ui.horizontal(|ui| {
                match &check {
                    None => ui.label("Checking…"),
                    Some(Ok(_)) if i.source == api::SOURCE => ui.label("One tool, request: GET and HEAD read, other methods change"),
                    Some(Ok((all, reads))) => ui.label(format!("{all} tools: {reads} read, {} change", all - reads)),
                    Some(Err(e)) => ui.add(egui::Label::new(RichText::new(e).color(theme::status(ui.ctx()).danger)).wrap()),
                };
                if !self.checking && ui.button("Check Again").clicked() {
                    self.integrations.check(&i.id);
                }
            });
        }
        let is_op = i.source == onepassword::SOURCE;
        if is_op {
            self.onepassword_sections(ui, i, &mut changed);
        }
        let saved = if app { None } else { self.integrations.secrets.get(&i.id) };
        if app {
        } else if i.source == local::SOURCE {
            self.local_sections(ui, i, &mut changed);
        } else if i.source == account::SOURCE {
            section(ui, "Account");
            ui.add(egui::Label::new(format!("Reads as {}. The sign-in is in your keyring, and no Rivet sees it.", account::user(&i.account))).wrap());
            ui.add_space(4.0);
            self.account_waiting(ui, &i.entry, true);
        } else if e.auth == Auth::McpOAuth || saved.as_deref().is_some_and(|s| Grant::read(s).is_some()) {
            section(ui, "Sign-in");
            ui.label(if saved.is_some() { "Signed in. The sign-in is in your keyring, and no Rivet sees it." } else { "Not signed in." });
            ui.add_space(4.0);
            self.sign_in_part(ui, &e, Some(i));
            if i.source == activepieces::SOURCE
                && let Some(url) = self.activepieces_url()
            {
                self.activepieces_apps(ui, &e, &url);
            }
        } else if !i.key_ref.is_empty() {
            section(ui, "Key");
            if picked_row(ui, &i.key_ref) {
                changed = Some(Integration { key_ref: String::new(), ..i.clone() });
            }
            ui.add(egui::Label::new(RichText::new("Riveting reads it when a Rivet needs it, and holds it for up to 10 minutes. No Rivet sees it.").small().color(weak)).wrap());
        } else {
            section(ui, if is_op { "Service account token" } else { "Key" });
            let has_key = saved.is_some();
            ui.label(if has_key { "Saved in your keyring. No Rivet sees it." } else { "No key saved." });
            let w = ui.available_width().min(460.0);
            let beside = !is_op && self.integrations.onepassword().is_some();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.integrations.key).id(egui::Id::unique(KEY_FIELD)).password(true).hint_text(if has_key { "Paste a new key to replace it" } else { "Paste the key" }).desired_width(w - if beside { 250.0 } else { 130.0 })).accessible_name("Key");
                if ui.add_enabled(!self.integrations.key.trim().is_empty(), egui::Button::new(if has_key { "Replace Key" } else { "Save Key" })).clicked() {
                    let key = std::mem::take(&mut self.integrations.key);
                    match self.integrations.secrets.set(&i.id, key.trim()) {
                        Ok(()) => self.integrations.check(&i.id),
                        Err(e) => self.integrations.error = e,
                    }
                }
                if beside {
                    self.op_button(ui, Pick::Added(i.id.clone()));
                }
            });
            if let Some(r) = self.picker_part(ui, &Pick::Added(i.id.clone())) {
                self.integrations.secrets.clear(&i.id);
                changed = Some(Integration { key_ref: r, ..i.clone() });
            }
            if i.source == api::SOURCE {
                let sent = if i.header.is_empty() { "Sent as a bearer token, only to this address.".to_string() } else { format!("Sent in the {} header, only to this address.", i.header) };
                ui.add(egui::Label::new(RichText::new(sent).small().color(weak)).wrap());
            }
            if i.source == composio::SOURCE && !hub_apps {
                self.hub_own_tools(ui, i, &mut changed);
            }
        }
        if !hub_apps {
            section(ui, "Who can use it");
            let mut who = i.who;
            if ui.radio_value(&mut who, Who::All, "Every Rivet, and new ones").changed() | ui.radio_value(&mut who, Who::Rivets, "Chosen Rivets").changed() {
                let mut x = i.clone();
                x.who = who;
                if who == Who::Rivets && x.rivets.is_empty() {
                    x.rivets = self.settings.desk.visible().map(|r| r.id.clone()).collect();
                }
                changed = Some(x);
            }
            if i.who == Who::Rivets {
                let rivets: Vec<(String, String, [u8; 3])> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone(), r.face.color)).collect();
                for (id, name, color) in rivets {
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        let mut on = i.rivets.contains(&id);
                        if ui.checkbox(&mut on, "").changed() {
                            let mut x = changed.clone().unwrap_or_else(|| i.clone());
                            x.set_for(&id, on, &[]);
                            changed = Some(x);
                        }
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                        self.faces.small(ui, r, color);
                        ui.label(name);
                    });
                }
            }
            section(ui, "Changes");
            if i.source == account::SOURCE {
                ui.add(egui::Label::new(RichText::new("None: Rivets can only read it.").color(weak)).wrap());
            } else {
                let mut ask = i.changes == Changes::Ask;
                if ui.checkbox(&mut ask, "Ask me before a change").changed() {
                    let mut x = changed.clone().unwrap_or_else(|| i.clone());
                    x.changes = if ask { Changes::Ask } else { Changes::Allow };
                    changed = Some(x);
                }
                ui.add(egui::Label::new(RichText::new(if ask { "Reading runs at once. A change waits for you in the Rivet's chat." } else { "Rivets make changes without asking you." }).small().color(weak)).wrap());
            }
        }
        if !self.integrations.error.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(&self.integrations.error).color(theme::status(ui.ctx()).danger));
        }
        ui.add_space(18.0);
        if app {
            self.app_disconnect(ui, i);
        } else if self.integrations.removing {
            ui.add(egui::Label::new(format!("Remove {}? Your Rivets lose its tools, and its key is cleared from your keyring.", i.name)).wrap());
            ui.horizontal(|ui| {
                if rivet_look::widgets::danger_button(ui, "Remove Integration").clicked() {
                    let n = &mut self.integrations;
                    n.secrets.clear(&i.id);
                    if n.path.is_some()
                        && let Some(p) = account::provider(&i.account)
                    {
                        rivet_accounts::signins::release(p, account::user(&i.account), Service::Rivets);
                    }
                    n.list.retain(|x| x.id != i.id);
                    n.save();
                    n.removing = false;
                    n.page = Page::Library;
                }
                if ui.button("Keep It").clicked() {
                    self.integrations.removing = false;
                }
            });
        } else if rivet_look::widgets::danger_button(ui, "Remove Integration…").clicked() {
            self.integrations.removing = true;
        }
        if on_server {
            if let Some(x) = changed {
                let ctx = ui.ctx().clone();
                self.integrations.composio_change(&ctx, i, x);
            }
        } else if let Some(x) = changed {
            let again = x.key_ref != i.key_ref;
            if let Some(slot) = self.integrations.list.iter_mut().find(|y| y.id == x.id) {
                *slot = x;
            }
            self.integrations.save();
            if again {
                self.integrations.check(&i.id);
            }
        }
    }

    /// An MCP server on this computer's page once added: its environment, with empty values
    /// keeping the saved ones.
    fn local_sections(&mut self, ui: &mut egui::Ui, i: &Integration, changed: &mut Option<Integration>) {
        let weak = ui.visuals().weak_text_color();
        ui.add_space(14.0);
        let w = ui.available_width().min(460.0);
        self.env_rows(ui, w, true);
        let typed = self.integrations.env.iter().map(|(k, _)| k.trim()).filter(|k| !k.is_empty()).collect::<Vec<_>>() != i.env.iter().map(String::as_str).collect::<Vec<_>>() || self.integrations.env.iter().any(|(_, v)| !v.trim().is_empty());
        if ui.add_enabled(typed, egui::Button::new("Save Environment")).clicked()
            && let Some(rows) = self.typed_env()
        {
            let n = &mut self.integrations;
            let kept = local::env(n.secrets.get(&i.id).as_deref(), &i.env);
            let values: Vec<(String, String)> = rows.iter().map(|(k, v)| (k.clone(), if v.is_empty() { kept.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or_default() } else { v.clone() })).collect();
            let saved = if values.iter().any(|(_, v)| !v.is_empty()) {
                n.secrets.set(&i.id, &local::secret(&values))
            } else {
                n.secrets.clear(&i.id);
                Ok(())
            };
            match saved {
                Ok(()) => {
                    *changed = Some(Integration { env: rows.into_iter().map(|(k, _)| k).collect(), ..i.clone() });
                    n.env.iter_mut().for_each(|(_, v)| v.clear());
                    n.check(&i.id);
                }
                Err(err) => n.error = err,
            }
        }
        ui.add(egui::Label::new(RichText::new("Values are in your keyring, and a Rivet's computer that runs the server can read them.").small().color(weak)).wrap());
    }

    /// 1Password's page: the vaults its token reaches, and what Rivets may do with it.
    fn onepassword_sections(&mut self, ui: &mut egui::Ui, i: &Integration, changed: &mut Option<Integration>) {
        let weak = ui.visuals().weak_text_color();
        let danger = theme::status(ui.ctx()).danger;
        ui.add_space(14.0);
        ui.label(RichText::new("Vaults").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        if !self.integrations.op_installed {
            ui.add(egui::Label::new(RichText::new("Needs the 1Password CLI. Install it from 1Password's package repository.").color(theme::status(ui.ctx()).warning)).wrap());
            ui.hyperlink_to("How to install the 1Password CLI", onepassword::INSTALL);
        }
        let vaults = self.integrations.vaults.lock().ok().and_then(|v| v.clone());
        match vaults {
            None => {
                ui.label("Checking…");
            }
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(e).color(danger)).wrap());
            }
            Some(Ok(v)) if v.is_empty() => {
                ui.label("The token reaches no vault yet.");
            }
            Some(Ok(v)) if v.len() == 1 => {
                ui.label(format!("The token reaches {}.", v[0]));
            }
            Some(Ok(v)) => {
                ui.add(egui::Label::new(format!("The token reaches {} vaults: {}. Rivets can use every item in them.", v.len(), v.join(", "))).wrap());
            }
        }
        ui.add_space(14.0);
        ui.label(RichText::new("What Rivets can do").size(12.0 * rivet_look::fonts::scale()).strong().color(weak));
        ui.add(egui::Label::new(RichText::new("They can always list items and their references. A value is never listed.").small().color(weak)).wrap());
        let choices = [
            ("run_with_secrets", "Run commands with secrets", "On a Rivet's computer, with the values in the command's environment and taken out of what it prints. Asks you first, and needs the Rivet to have a computer."),
            ("save_item", "Save new logins", "Needs a service account with write access to the vault. Asks you first."),
            ("read_secret", "Read a secret into the chat", "The value is in the chat, and the Rivet's provider sees it. Asks you every time."),
        ];
        for (tool, label, help) in choices {
            let mut on = !i.tools_off.iter().any(|t| t == tool);
            if ui.checkbox(&mut on, label).changed() {
                let x = changed.get_or_insert_with(|| i.clone());
                x.tools_off.retain(|t| t != tool);
                if !on {
                    x.tools_off.push(tool.to_string());
                }
            }
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.add(egui::Label::new(RichText::new(help).small().color(weak)).wrap());
            });
        }
    }

    /// A Rivet's integrations, in its details: a checkbox for each one added.
    pub(crate) fn integrations_section(&mut self, ui: &mut egui::Ui, rivet: &str) {
        let weak = ui.visuals().weak_text_color();
        if self.integrations.list.is_empty() {
            ui.add(egui::Label::new(RichText::new("None added yet. Add one from the library.").small().color(weak)).wrap());
            if ui.link("Open Integrations").clicked() {
                self.open_integrations();
            }
            return;
        }
        let others: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
        let mut changed = false;
        // Composio with the person's own id gives no tools itself: its apps are listed instead.
        for i in self.integrations.list.iter_mut().filter(|i| !(i.source == composio::SOURCE && !i.account.is_empty())) {
            let mut on = i.for_rivet(rivet);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut on, &i.name).changed() {
                    i.set_for(rivet, on, &others);
                    changed = true;
                }
                if i.source == composio::APP_SOURCE {
                    ui.label(RichText::new("through Composio").small().color(weak));
                }
            });
        }
        if changed {
            self.integrations.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rivet_gets_the_tool_server_only_with_an_integration_it_has() {
        let mut gh = Integration { id: "github".into(), name: "GitHub".into(), source: "mcp".into(), address: "https://example.org/mcp".into(), ..Default::default() };
        let t = tools_for(std::slice::from_ref(&gh), "nova", None, None).unwrap();
        assert_eq!((t.name.as_str(), t.args[0].as_str(), t.args[1].as_str(), t.args[2].as_str()), ("integrations", "integration-mcp", "nova", "-"));
        assert!(rivet_integrations::system_line(std::slice::from_ref(&gh), "nova").contains("integrations through their tools: GitHub."));
        gh.who = Who::Rivets;
        assert!(tools_for(std::slice::from_ref(&gh), "nova", None, None).is_none());
        let line = rivet_integrations::system_line(&[gh], "nova");
        assert!(!line.contains("through their tools") && line.contains("```integration\nname: Linear"), "with none of its own, a Rivet is still told how to ask for one");
    }
}
