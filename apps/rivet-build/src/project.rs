//! Rivetsoft app projects: a Cargo package with `[package.metadata.rivet]`, alone in its repository
//! or one of many in a workspace with a `rivet.toml` at its top.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::Result;

/// `[package.metadata.rivet]`: what the rivet-build command and the release scripts know about an app.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Meta {
    /// The short name commands take: `notes` in `rivet-build release notes`.
    pub id: String,
    /// The name people see: "Rivet Notes".
    pub name: String,
    /// The program the package builds and the release installs.
    pub program: String,
    /// The icon, `data/ICON.svg`.
    pub icon: Option<String>,
    /// The desktop file in `data/` that the release carries.
    pub desktop: Option<String>,
    /// Installed with an entry in the app launcher.
    #[serde(default)]
    pub launcher: bool,
    /// What sort of program it is, which decides what each command does with it.
    pub kind: AppKind,
    /// A group Rivet Manager and rivet-tui list it under, apart from the apps.
    pub category: Option<Category>,
    /// It serves tools to AI assistants as `PROGRAM mcp`, through `rivet-tools` (docs/app-tools.md).
    #[serde(default)]
    pub tools: bool,
    /// Its words come from rivet-i18n catalogs in every language Rivet has, and `rivet-build check`
    /// flags words written into its code (docs/i18n.md).
    #[serde(default)]
    pub i18n: bool,
    /// Where it's built and released. Linux when not said.
    #[serde(default = "linux_only")]
    pub platforms: Vec<Platform>,
    /// The systems it builds and runs on from source (`linux`, `freebsd`): Rivet Manager and
    /// rivet-tui list it only there. Linux and FreeBSD when not said.
    #[serde(default = "linux_and_freebsd")]
    pub runs_on: Vec<String>,
    /// What Rivet Manager does with it beyond an app's Open: `shell` (Open is its settings) or
    /// `manager` (it's Rivet Manager itself).
    pub role: Option<Role>,
    /// Other names commands accept for it.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// What it needs from the system to build or run, as `rivet-build doctor` names them.
    #[serde(default)]
    pub system_deps: Vec<String>,
    /// Standard actions it puts on keys of its own, which `rivet-build check` allows (docs/keyboard.md).
    #[serde(default)]
    pub keys_exceptions: Vec<String>,
    /// The workspace command that makes its README pictures again, when one does.
    pub screenshots: Option<String>,
    pub release: Release,
    /// Its public words, which `rivet-build copy sync` writes everywhere else (docs/copy.md).
    pub copy: Option<Words>,
    /// README pictures `rivet-build shot APP` draws with its sample data.
    #[serde(default)]
    pub scene: Vec<Scene>,
}

/// `[package.metadata.rivet.copy]`: the headline, the plain line under it, the short summary
/// every package list shows, and the promo's caption. utilities/lib/rivet_copy.py writes them out.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub headline: String,
    pub line: String,
    pub short: String,
    pub promo: Option<String>,
    /// Aaron hasn't picked its headline yet: check-copy lists its findings and doesn't fail.
    #[serde(default)]
    pub pending: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Release {
    pub channel: Channel,
    /// Release tags are this and the version: `rivet-notes-v` + `0.4.1`.
    pub tag: String,
    /// The name of its downloads: `rivet-notes-0.4.1-x86_64-linux.tar.gz`.
    pub dist: String,
    /// Not ready to go out: release commands refuse it and pass over it.
    #[serde(default)]
    pub held: bool,
    /// Held, but its nightly edge builds still go out.
    #[serde(default)]
    pub edge_while_held: bool,
    /// Installed for everyone, as root, by the install.sh in its archive (Rivet Greeter): no
    /// AppImage, no edge builds, and Rivet Manager doesn't install it.
    #[serde(default)]
    pub system: bool,
    /// Libraries the release carries beside the program.
    #[serde(default)]
    pub bundle: Vec<String>,
    /// The name it was released under before, whose tags each release also makes.
    pub old_name: Option<String>,
    /// Its program's name before only the program was renamed (Rivet Files' was `rivet`).
    pub old_program: Option<String>,
    /// The oldest Rivet Manager and rivet-tui that can install it (`{ manager = "0.13.0",
    /// tui = "0.6.0" }`): older ones list it as needing an update first (docs/catalog.md).
    #[serde(default)]
    pub min_client: BTreeMap<String, String>,
    /// Versions pulled for a bug or security hole (`rivet-build yank`): never offered or installed.
    #[serde(default)]
    pub yanked: Vec<String>,
    /// The version its downloads are signed from (docs/signed-downloads.md): Rivet Manager and
    /// rivet-tui install that version and later ones only with a good signature.
    pub signed_from: Option<String>,
    /// The glibc the release program is linked for, when newer than the default 2.31.
    pub glibc: Option<String>,
    /// Its release carries a FreeBSD download too (alpha), built by the Release workflow. Yes when
    /// it runs on FreeBSD, unless this says no.
    pub freebsd: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel {
    /// Full releases.
    Stable,
    /// Pre-releases, which Rivet Manager badges Alpha.
    Alpha,
    /// Not released yet, and in no release list.
    Unreleased,
}

/// What sort of program an app is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppKind {
    /// A window (egui through rivet-kit).
    Gui,
    /// A full-screen program in a terminal (rivet-tui).
    Tui,
    /// A command in a terminal (rivetfetch, rivet).
    Cli,
    /// A server, with no interface of its own on this computer (Burrow Bubble).
    Server,
    /// The compositor the session runs (Softcore).
    Compositor,
    /// A Rivet Shell plugin, loaded by the shell.
    ShellPlugin,
}

impl AppKind {
    pub fn word(self) -> &'static str {
        match self {
            AppKind::Gui => "gui",
            AppKind::Tui => "tui",
            AppKind::Cli => "cli",
            AppKind::Server => "server",
            AppKind::Compositor => "compositor",
            AppKind::ShellPlugin => "shell-plugin",
        }
    }

    /// Does it run in a terminal?
    pub fn terminal(self) -> bool {
        matches!(self, AppKind::Tui | AppKind::Cli)
    }
}

/// A group of its own in Rivet Manager and rivet-tui.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Utility,
}

impl Category {
    /// Its word in the catalog.
    pub fn word(self) -> &'static str {
        match self {
            Category::Utility => "utility",
        }
    }
}

/// What Rivet Manager does with an app beyond opening it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    Shell,
    Manager,
}

/// Where an app is built and released.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Platform {
    Linux,
    Macos,
    Windows,
}

impl Platform {
    pub fn word(self) -> &'static str {
        match self {
            Platform::Linux => "linux",
            Platform::Macos => "macos",
            Platform::Windows => "windows",
        }
    }

    pub fn parse(w: &str) -> Option<Platform> {
        [Platform::Linux, Platform::Macos, Platform::Windows].into_iter().find(|p| p.word() == w)
    }
}

fn linux() -> Platform {
    Platform::Linux
}

fn linux_only() -> Vec<Platform> {
    vec![Platform::Linux]
}

fn linux_and_freebsd() -> Vec<String> {
    vec!["linux".into(), "freebsd".into()]
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// Where the picture goes, from the top of the repository. With styles, `{style}` in it is
    /// each style's word.
    pub out: String,
    /// The scene: variables the app reads when it draws itself.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// For a program in a terminal: what it's run with, in Rivet Terminal.
    #[serde(default)]
    pub args: Vec<String>,
    /// Draw it in these styles: "all" (every style rivet-look has) or a list of their words. None
    /// draws it once in the desktop's style.
    pub styles: Option<Styles>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Styles {
    All(String),
    These(Vec<String>),
}

/// One app project.
#[derive(Debug, Clone)]
pub struct Project {
    /// Its folder.
    pub dir: PathBuf,
    /// Its folder from the top of the workspace (`apps/rivet-notes`), or "." alone.
    pub rel: String,
    /// The Cargo package.
    pub package: String,
    pub version: String,
    /// The package's description.
    pub description: String,
    /// The programs Cargo builds from it.
    pub bins: Vec<String>,
    /// Its dependencies' names.
    pub deps: Vec<String>,
    pub meta: Meta,
}

#[derive(Deserialize)]
struct CargoToml {
    package: Option<Package>,
    #[serde(default)]
    bin: Vec<Bin>,
    #[serde(default)]
    dependencies: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: Option<toml::Value>,
    description: Option<String>,
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Metadata {
    rivet: Option<toml::Value>,
}

#[derive(Deserialize)]
struct Bin {
    name: String,
}

impl Project {
    /// The project in this folder, or None when its Cargo.toml has no `[package.metadata.rivet]`.
    pub fn load(dir: &Path) -> Result<Option<Project>> {
        let path = dir.join("Cargo.toml");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
        let cargo: CargoToml = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let Some(package) = cargo.package else { return Ok(None) };
        let Some(raw) = package.metadata.and_then(|m| m.rivet) else { return Ok(None) };
        let meta: Meta = raw.try_into().map_err(|e| format!("{}: [package.metadata.rivet]: {e}", path.display()))?;
        let version = package.version.as_ref().and_then(toml::Value::as_str).unwrap_or("").to_string();
        let bins = if cargo.bin.is_empty() { vec![package.name.clone()] } else { cargo.bin.into_iter().map(|b| b.name).collect() };
        Ok(Some(Project { dir: dir.to_path_buf(), rel: ".".into(), package: package.name, version, description: package.description.unwrap_or_default(), bins, deps: cargo.dependencies.into_keys().collect(), meta }))
    }

    /// Does this name pick this app?
    pub fn named(&self, name: &str) -> bool {
        let m = &self.meta;
        m.id == name || m.aliases.iter().any(|a| a == name) || self.package == name || m.program == name || self.dir.file_name().is_some_and(|d| d == name)
    }

    /// Its release tag for this version.
    pub fn tag(&self) -> String {
        format!("{}{}", self.meta.release.tag, self.version)
    }

    /// Its downloads for this version, on this computer's architecture.
    pub fn downloads(&self) -> Vec<String> {
        self.downloads_at(&self.version)
    }

    /// Its downloads for a version.
    pub fn downloads_at(&self, version: &str) -> Vec<String> {
        let arch = std::env::consts::ARCH;
        let r = &self.meta.release;
        let mut out = vec![format!("{}-{version}-{arch}-linux.tar.gz", r.dist)];
        if self.meta.kind != AppKind::Compositor && !self.meta.release.system {
            out.push(format!("{}-{version}-{arch}.AppImage", self.meta.name.replace(' ', "_")));
        }
        out
    }

    /// Whether its releases carry a FreeBSD download (`freebsd` in its release table).
    pub fn freebsd_download(&self) -> bool {
        self.meta.release.freebsd.unwrap_or_else(|| self.meta.runs_on.iter().any(|o| o == "freebsd"))
    }

    /// The FreeBSD download's name for a version, when it has one: `rivet-notes-0.4.1-x86_64-freebsd.tar.gz`.
    pub fn freebsd_download_at(&self, version: &str) -> Option<String> {
        self.freebsd_download().then(|| format!("{}-{version}-x86_64-freebsd.tar.gz", self.meta.release.dist))
    }

    /// The names the release scripts give it (utilities/lib/apps.sh's app_select), as shell
    /// assignments, so a script can take them from here.
    pub fn shell_vars(&self) -> Vec<(&'static str, String)> {
        let m = &self.meta;
        let r = &m.release;
        let flag = |b: bool| if b { "1".to_string() } else { String::new() };
        vec![
            ("APP_ID", m.id.clone()),
            ("APP", self.rel.clone()),
            ("PKG", self.package.clone()),
            ("BIN", m.program.clone()),
            ("TITLE", m.name.clone()),
            ("TAG_PREFIX", r.tag.clone()),
            ("DIST_NAME", r.dist.clone()),
            ("DESKTOP", m.desktop.clone().unwrap_or_default()),
            ("LAUNCHER", flag(m.launcher)),
            ("STABLE", flag(r.channel == Channel::Stable)),
            ("HOLD", flag(r.held)),
            ("EDGE_WHILE_HELD", flag(r.edge_while_held)),
            ("COMPOSITOR", flag(m.kind == AppKind::Compositor)),
            ("SYSTEM", flag(r.system)),
            ("BUNDLE", r.bundle.join(" ")),
            ("OLD_NAME", r.old_name.clone().unwrap_or_default()),
            ("LINK_GLIBC", r.glibc.clone().unwrap_or_default()),
            ("NO_FREEBSD", flag(!self.freebsd_download())),
        ]
    }

    /// What's wrong with its metadata, each as one line.
    pub fn problems(&self) -> Vec<String> {
        let m = &self.meta;
        let r = &m.release;
        let mut out = Vec::new();
        let mut say = |s: String| out.push(format!("{}: {s}", self.rel));
        if !m.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') || m.id.is_empty() {
            say(format!("id \"{}\" is lowercase letters, digits and dashes", m.id));
        }
        if !self.bins.contains(&m.program) {
            say(format!("program \"{}\" isn't a program the package builds ({})", m.program, self.bins.join(", ")));
        }
        if let Some(icon) = &m.icon
            && !self.dir.join("data").join(format!("{icon}.svg")).is_file()
        {
            say(format!("no icon data/{icon}.svg"));
        }
        if let Some(desktop) = &m.desktop
            && !self.dir.join("data").join(desktop).is_file()
        {
            say(format!("no desktop file data/{desktop}"));
        }
        if r.freebsd == Some(true) && !m.runs_on.iter().any(|o| o == "freebsd") {
            say("freebsd = true needs \"freebsd\" in runs-on".into());
        }
        if m.launcher && m.desktop.is_none() {
            say("launcher = true needs a desktop file".into());
        }
        let gui = m.kind == AppKind::Gui;
        if gui && (m.icon.is_none() || m.desktop.is_none()) {
            say("a gui app has an icon and a desktop file".into());
        }
        let window = self.deps.iter().any(|d| d == "eframe" || d == "rivet-kit");
        if gui && !window {
            say("kind = \"gui\" but it doesn't use eframe or rivet-kit".into());
        }
        if matches!(m.kind, AppKind::Tui | AppKind::Cli | AppKind::Server) && window {
            say(format!("kind = \"{}\" but it uses eframe or rivet-kit, which make a window", m.kind.word()));
        }
        if m.launcher && !gui {
            say(format!("a {} program has no launcher entry", m.kind.word()));
        }
        if let Some(c) = &m.copy {
            // The words themselves are rivet-build check-copy's (docs/copy.md); this is their shape.
            for (field, text) in [("headline", &c.headline), ("line", &c.line), ("short", &c.short)].into_iter().chain(c.promo.as_ref().map(|p| ("promo", p))) {
                if text.trim().is_empty() {
                    say(format!("copy.{field} is empty"));
                }
            }
            if c.short.ends_with('.') {
                say("copy.short has no period at the end: it's a summary field".into());
            }
            if c.pending && c.headline == c.short {
                say("copy.pending: a pending headline is the text from before, not the short".into());
            }
        }
        if m.tools && !self.deps.iter().any(|d| d == "rivet-tools") {
            say("tools = true needs rivet-tools, which serves PROGRAM mcp (docs/app-tools.md)".into());
        }
        if m.i18n {
            if !self.deps.iter().any(|d| d == "rivet-i18n") {
                say("i18n = true needs rivet-i18n, which holds its words (docs/i18n.md)".into());
            }
            for l in ["en", "es", "de", "fr", "pt-BR", "ja", "zh-CN"] {
                if !self.dir.join(format!("locales/{l}/{}.ftl", m.program)).is_file() {
                    say(format!("i18n = true but there's no locales/{l}/{}.ftl", m.program));
                }
            }
        }
        if m.platforms.is_empty() {
            say("platforms is empty".into());
        }
        if m.runs_on.is_empty() {
            say("runs-on is empty".into());
        }
        for s in &m.runs_on {
            if !crate::catalog::SYSTEMS.contains(&s.as_str()) {
                say(format!("runs-on: \"{s}\" isn't a system ({})", crate::catalog::SYSTEMS.join(", ")));
            }
        }
        if let Some(v) = &r.signed_from
            && !crate::catalog::is_version(v)
        {
            say(format!("signed-from: \"{v}\" is a version like 0.13.0"));
        }
        for (client, v) in &r.min_client {
            if !crate::catalog::CLIENTS.contains(&client.as_str()) || !crate::catalog::is_version(v) {
                say(format!("min-client: {client} = \"{v}\" is one of {} with a version like 0.13.0", crate::catalog::CLIENTS.join(", ")));
            }
        }

        for v in &r.yanked {
            if !crate::catalog::is_version(v) {
                say(format!("yanked: \"{v}\" isn't a version like 0.13.0"));
            }
        }
        if r.tag != "v" && !r.tag.ends_with("-v") {
            say(format!("release tag \"{}\" ends in -v (or is v alone)", r.tag));
        }
        if r.edge_while_held && !r.held {
            say("edge-while-held is for a held app".into());
        }
        if r.system && !self.dir.join("install.sh").is_file() {
            say("system = true needs its own install.sh, which installs it for everyone".into());
        }
        for d in &m.system_deps {
            if crate::doctor::dep(d).is_none() {
                say(format!("system-deps: rivet-build doctor doesn't know \"{d}\" (one of: {})", crate::doctor::dep_names().join(", ")));
            }
        }
        if !m.keys_exceptions.is_empty() {
            let keys = std::fs::read_to_string(self.dir.join("src/keys.rs")).unwrap_or_default();
            for id in &m.keys_exceptions {
                if !keys.contains(&format!("\"{id}\"")) && !keys.contains(&format!("standard::{}", id.to_uppercase())) {
                    say(format!("keys-exceptions: \"{id}\" isn't an action in src/keys.rs (docs/keyboard.md)"));
                }
            }
        }
        for b in &r.bundle {
            if b != "pdfium" {
                say(format!("bundle: \"{b}\" isn't a library a release can carry (pdfium)"));
            }
        }
        for s in &m.scene {
            if !s.out.ends_with(".png") {
                say(format!("scene {}: pictures are .png", s.out));
            }
            if s.styles.is_some() && !s.out.contains("{style}") {
                say(format!("scene {}: with styles, the picture's name has {{style}} in it", s.out));
            }
            if let Some(Styles::All(w)) = &s.styles
                && w != "all"
            {
                say(format!("scene {}: styles is \"all\" or a list", s.out));
            }
            if !s.args.is_empty() && !m.kind.terminal() {
                say(format!("scene {}: args are for a program in a terminal", s.out));
            }
            if !matches!(m.kind, AppKind::Gui | AppKind::Tui | AppKind::Cli) {
                say(format!("scene {}: a {} program has nothing to draw", s.out, m.kind.word()));
            }
        }
        if !self.dir.join("CHANGELOG.md").is_file() {
            say("no CHANGELOG.md".into());
        }
        if !self.dir.join("README.md").is_file() {
            say("no README.md".into());
        }
        out
    }
}

/// `rivet.toml`: the workspace's projects and what runs after a release.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub workspace: WorkspaceSection,
    /// What Rivet Manager and rivet-tui fetch: the catalog of apps (docs/catalog.md).
    pub catalog: Option<CatalogSection>,
    /// Internal release targets, in the order they happen.
    #[serde(default)]
    pub target: Vec<Target>,
    /// The home page's words and the rules for everyone's, which utilities/lib/rivet_copy.py reads.
    #[serde(default)]
    pub copy: Option<toml::Table>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct WorkspaceSection {
    /// Folders of projects: `apps/*` is every folder in apps/ with a Cargo.toml.
    pub projects: Vec<String>,
    /// The GitHub repository releases go to.
    pub repo: String,
    /// The script commands not written in Rust yet are passed to.
    pub utilities: Option<String>,
    /// rivet-look's list of styles, which scenes with styles = "all" are drawn in.
    pub styles: Option<String>,
}

/// `[catalog]`: where the catalog is published, where its built-in copy is, and the apps' order.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CatalogSection {
    /// Where Rivet Manager and rivet-tui fetch it; its icons are beside it.
    pub url: String,
    /// The copy compiled into rivet-install, for the first run and offline.
    pub builtin: String,
    /// The apps by id, in the order they're listed.
    pub order: Vec<String>,
    /// The oldest Rivet Manager and rivet-tui that can read it at all.
    #[serde(default)]
    pub min_client: BTreeMap<String, String>,
}

/// Something that happens after an app's GitHub release.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Target {
    pub name: String,
    /// When: once the release is published, or every night.
    pub after: After,
    /// What it does, in one line.
    pub what: String,
    /// What runs it: a command or a workflow.
    pub by: String,
    /// The workflow file that does it, in .github/workflows.
    pub workflow: Option<String>,
    /// The platform it's for: Linux when not said.
    #[serde(default = "linux")]
    pub platform: Platform,
    /// Only these apps.
    #[serde(default)]
    pub apps: Vec<String>,
    /// Every app but these.
    #[serde(default)]
    pub except: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum After {
    Publish,
    Nightly,
}

impl Target {
    /// Does it happen for this app?
    pub fn applies(&self, p: &Project) -> bool {
        let r = &p.meta.release;
        let released = match self.after {
            After::Publish => !r.held && r.channel != Channel::Unreleased,
            After::Nightly => (!r.held || r.edge_while_held) && r.channel != Channel::Unreleased,
        };
        released && p.meta.platforms.contains(&self.platform) && (self.apps.is_empty() || self.apps.iter().any(|a| p.named(a))) && !self.except.iter().any(|a| p.named(a))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A repository of many projects with a rivet.toml: ours.
    Workspace,
    /// One project on its own: an outside developer's app.
    Single,
}

#[derive(Debug, Clone)]
pub struct Workspace {
    pub root: PathBuf,
    pub mode: Mode,
    pub config: Option<Config>,
    pub projects: Vec<Project>,
}

impl Workspace {
    /// The workspace or project this command runs in: `RIVET_ROOT`, or the folder it's run from.
    pub fn find() -> Result<Workspace> {
        let start = match std::env::var_os("RIVET_ROOT") {
            Some(r) => PathBuf::from(r),
            None => std::env::current_dir().map_err(|e| format!("couldn't read the current folder: {e}"))?,
        };
        Workspace::find_from(&start)
    }

    /// The nearest rivet.toml above this folder, else the nearest Cargo.toml with Rivet metadata.
    pub fn find_from(start: &Path) -> Result<Workspace> {
        if let Some(dir) = start.ancestors().find(|d| d.join("rivet.toml").is_file()) {
            return Workspace::load(dir);
        }
        for dir in start.ancestors().filter(|d| d.join("Cargo.toml").is_file()) {
            if let Some(p) = Project::load(dir)? {
                return Ok(Workspace { root: dir.to_path_buf(), mode: Mode::Single, config: None, projects: vec![p] });
            }
        }
        Err(format!("{} isn't in a Rivetsoft app: no rivet.toml above it, and no Cargo.toml with [package.metadata.rivet] (docs/cli.md)", start.display()))
    }

    /// The workspace whose rivet.toml is in this folder.
    pub fn load(root: &Path) -> Result<Workspace> {
        let path = root.join("rivet.toml");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
        let config: Config = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut projects = Vec::new();
        for pattern in &config.workspace.projects {
            let dirs: Vec<PathBuf> = match pattern.strip_suffix("/*") {
                Some(parent) => {
                    let mut d: Vec<PathBuf> = std::fs::read_dir(root.join(parent)).map_err(|e| format!("rivet.toml: {pattern}: {e}"))?.flatten().map(|e| e.path()).filter(|p| p.join("Cargo.toml").is_file()).collect();
                    d.sort();
                    d
                }
                None => vec![root.join(pattern)],
            };
            for dir in dirs {
                if let Some(mut p) = Project::load(&dir)? {
                    p.rel = dir.strip_prefix(root).unwrap_or(&dir).to_string_lossy().into_owned();
                    projects.push(p);
                }
            }
        }
        Ok(Workspace { root: root.to_path_buf(), mode: Mode::Workspace, config: Some(config), projects })
    }

    /// The app a command names. A single project needs no name; in a workspace, the app whose
    /// folder the command is run in needs none either.
    pub fn app(&self, name: Option<&str>) -> Result<&Project> {
        match (self.mode, name) {
            (Mode::Single, None) => Ok(&self.projects[0]),
            (_, Some(n)) => self.projects.iter().find(|p| p.named(n)).ok_or_else(|| format!("no app named {n} (one of: {})", self.ids().join(", "))),
            (Mode::Workspace, None) => {
                let here = std::env::current_dir().ok().and_then(|d| d.canonicalize().ok());
                here.and_then(|h| self.projects.iter().find(|p| p.dir.canonicalize().is_ok_and(|d| h.starts_with(d)))).ok_or_else(|| format!("name the app (one of: {})", self.ids().join(", ")))
            }
        }
    }

    /// Is this word an app's name?
    pub fn is_app(&self, word: &str) -> bool {
        !word.starts_with('-') && self.projects.iter().any(|p| p.named(word))
    }

    pub fn ids(&self) -> Vec<&str> {
        self.projects.iter().map(|p| p.meta.id.as_str()).collect()
    }

    /// The script commands not written in Rust yet go to, when there is one.
    pub fn utilities(&self) -> Option<PathBuf> {
        let rel = self.config.as_ref()?.workspace.utilities.as_ref()?;
        Some(self.root.join(rel))
    }

    /// Every style rivet-look draws, by its word, from the list it keeps for tools.
    pub fn styles(&self) -> Result<Vec<String>> {
        let rel = self.config.as_ref().and_then(|c| c.workspace.styles.as_ref()).ok_or("rivet.toml names no styles list (styles = \"crates/rivet-look/styles\"), so scenes can't be drawn in styles yet")?;
        let path = self.root.join(rel);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
        Ok(text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect())
    }

    /// Every app's problems, and names two apps share.
    pub fn problems(&self) -> Vec<String> {
        let mut out: Vec<String> = self.projects.iter().flat_map(Project::problems).collect();
        out.extend(crate::catalog::problems(self));
        let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
        for p in &self.projects {
            let mut names: Vec<&str> = vec![p.meta.id.as_str()];
            names.extend(p.meta.aliases.iter().map(String::as_str));
            for n in names {
                if let Some(other) = seen.insert(n, p.rel.as_str())
                    && other != p.rel
                {
                    out.push(format!("{}: the name {n} is also {other}'s", p.rel));
                }
            }
        }
        if let Some(c) = &self.config {
            if let Some(copy) = &c.copy
                && !copy.get("home").and_then(|h| h.get("headline")).is_some_and(|h| h.is_str())
            {
                out.push("rivet.toml: [copy.home] has no headline (docs/copy.md)".into());
            }
            for t in &c.target {
                if let Some(w) = &t.workflow
                    && !self.root.join(".github/workflows").join(w).is_file()
                {
                    out.push(format!("rivet.toml: target {}: no .github/workflows/{w}", t.name));
                }
            }
        }
        out
    }
}

/// A word quoted for sh.
pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
