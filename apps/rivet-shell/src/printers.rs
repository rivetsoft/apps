//! Printers, through CUPS' own programs: `lpstat` to read them and their queues, `lpinfo` to
//! find new ones, and `lpadmin`, `lpoptions`, `lp` and `cancel` to change them. A change CUPS
//! refuses is asked again through `pkexec`, so the password prompt is the desktop's own.
//! Everything here runs a program and waits: call it from a thread.

use rivet_i18n::t;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Ready,
    Printing,
    Paused,
    Offline,
    OutOfPaper,
    /// A jam, an open cover, no toner: anything else the printer calls an error.
    Attention,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Job {
    /// What CUPS calls it: the queue's name and a number.
    pub id: String,
    /// The file's name, when CUPS says it.
    pub title: String,
    pub owner: String,
    pub bytes: u64,
    pub held: bool,
    pub printing: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Printer {
    /// The queue's name, which every command takes.
    pub name: String,
    pub description: String,
    pub location: String,
    pub uri: String,
    pub state: State,
    pub default: bool,
    pub jobs: Vec<Job>,
}

impl Printer {
    pub fn title(&self) -> &str {
        if self.description.is_empty() { &self.name } else { &self.description }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Printers {
    /// CUPS' programs aren't installed.
    Missing,
    /// Installed, and its scheduler doesn't answer.
    Stopped,
    #[default]
    None,
    List(Vec<Printer>),
}

/// A printer that could be added.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Found {
    pub uri: String,
    pub name: String,
    pub model: String,
    pub device_id: String,
}

// ------------------------------------------------------------------ running

/// A CUPS program, which some systems keep out of a person's PATH.
fn tool(name: &str) -> Option<PathBuf> {
    crate::browser::on_path(name).or_else(|| ["/usr/sbin", "/usr/bin", "/sbin", "/usr/local/sbin", "/usr/local/bin"].iter().map(|d| std::path::Path::new(d).join(name)).find(|p| p.is_file()))
}

/// Run `program` for at most `secs`, in English so it can be read. It gets no terminal, so CUPS
/// never waits on one for a password.
fn run(program: &str, args: &[&str], secs: u32) -> Result<String, String> {
    let path = tool(program).ok_or_else(|| t!("printers-program-is-missing", program = program))?;
    let mut command = Command::new("timeout");
    command.arg(secs.to_string()).arg(path).args(args).env("LC_ALL", "C.UTF-8").env_remove("LANGUAGE").stdin(Stdio::null());
    // SAFETY: setsid is async-signal-safe, and nothing else runs between fork and exec.
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let out = command.output().map_err(|e| format!("{program}: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(text);
    }
    if out.status.code() == Some(124) {
        return Err(t!("printers-took-too-long").to_string());
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(if err.is_empty() { text.trim().to_string() } else { err })
}

/// Whether CUPS turned a change down for want of administrator rights.
fn refused(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    ["forbidden", "unauthorized", "not-authorized", "not authorized", "password for"].iter().any(|w| e.contains(w))
}

/// The first line of what went wrong, without the program's name in front.
fn short(error: &str) -> String {
    let line = error.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or(t!("printers-it-didnt-work"));
    let line = match line.split_once(": ") {
        Some((program, rest)) if !program.contains(' ') => rest,
        _ => line,
    };
    line.trim_end_matches('.').to_string()
}

/// A change to the printing system: asked as this user, and as an administrator when CUPS refuses.
fn admin(program: &str, args: &[&str], secs: u32) -> Result<(), String> {
    let error = match run(program, args, secs) {
        Ok(_) => return Ok(()),
        Err(e) => e,
    };
    if !refused(&error) {
        return Err(short(&error));
    }
    // Root's commands reach this computer's CUPS, so a server chosen with CUPS_SERVER is left to
    // say no itself.
    if std::env::var_os("CUPS_SERVER").is_some() {
        return Err(t!("printers-the-server-refused").to_string());
    }
    as_root(program, args).map(|_| ())
}

/// A CUPS program where the system keeps it, never one found on this person's PATH: it is the
/// path the password window names, and what runs as root.
fn system_tool(name: &str) -> Option<PathBuf> {
    ["/usr/sbin", "/usr/bin", "/sbin", "/bin", "/usr/local/sbin", "/usr/local/bin"].iter().map(|d| std::path::Path::new(d).join(name)).find(|p| p.is_file())
}

fn as_root(program: &str, args: &[&str]) -> Result<String, String> {
    let path = system_tool(program).ok_or_else(|| t!("printers-program-is-missing", program = program))?;
    let pkexec = system_tool("pkexec").ok_or_else(|| t!("printers-needs-an-administrator-without-pkexec").to_string())?;
    // Five minutes to type the password, so a password window nobody answers can't leave the
    // page waiting for good.
    let out = Command::new("timeout").arg("300").arg(pkexec).arg(path).args(args).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        Some(124) => Err(t!("printers-took-too-long").to_string()),
        // pkexec's own: the password window was closed, or the password was refused.
        Some(126) | Some(127) => Err(t!("printers-needs-an-administrators-password").to_string()),
        _ => Err(short(&String::from_utf8_lossy(&out.stderr))),
    }
}

// ------------------------------------------------------------------ reading

/// The state of a queue from its first line, its message and its alerts.
fn state_of(disabled: bool, printing: bool, message: &str, alerts: &str) -> State {
    let has = |w: &str| alerts.split_whitespace().any(|a| a.starts_with(w));
    let message = message.to_ascii_lowercase();
    if disabled {
        State::Paused
    } else if has("media-empty") || has("media-needed") {
        State::OutOfPaper
    } else if has("offline") || ["may not exist or is unavailable", "not responding", "unable to locate", "is offline", "unreachable"].iter().any(|w| message.contains(w)) {
        State::Offline
    } else if alerts.split_whitespace().any(|a| a.ends_with("-error")) {
        State::Attention
    } else if printing {
        State::Printing
    } else {
        State::Ready
    }
}

/// The queues in `lpstat -l -p`'s listing, each with the job it's printing.
fn printers_from(listing: &str) -> Vec<(Printer, Option<String>)> {
    struct Block {
        printer: Printer,
        current: Option<String>,
        disabled: bool,
        message: String,
        alerts: String,
        /// Still in the lines before the form's, where the state's message is.
        head: bool,
    }
    let mut blocks: Vec<Block> = Vec::new();
    for line in listing.lines() {
        if let Some(rest) = line.strip_prefix("printer ") {
            let Some((name, rest)) = rest.split_once(' ') else { continue };
            let current = rest.strip_prefix("now printing ").and_then(|r| r.split_whitespace().next()).map(|j| j.trim_end_matches('.').to_string());
            blocks.push(Block { printer: Printer { name: name.to_string(), ..Default::default() }, current, disabled: rest.starts_with("disabled"), message: String::new(), alerts: String::new(), head: true });
            continue;
        }
        let Some(b) = blocks.last_mut() else { continue };
        let line = line.trim();
        if let Some(v) = line.strip_prefix("Description:") {
            b.printer.description = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Location:") {
            b.printer.location = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Alerts:") {
            b.alerts = v.trim().to_string();
        } else if line.starts_with("Form mounted:") {
            b.head = false;
        } else if b.head && !line.is_empty() {
            b.message.push_str(line);
            b.message.push(' ');
        }
    }
    blocks
        .into_iter()
        .map(|mut b| {
            b.printer.state = state_of(b.disabled, b.current.is_some(), &b.message, &b.alerts);
            (b.printer, b.current)
        })
        .collect()
}

/// The queue a job's id belongs to: all of it before the number.
fn queue_of(id: &str) -> Option<&str> {
    id.rsplit_once('-').filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map(|(q, _)| q)
}

/// The waiting jobs in `lpstat -l -o`'s listing.
fn jobs_from(listing: &str) -> Vec<Job> {
    let mut jobs: Vec<Job> = Vec::new();
    for line in listing.lines() {
        if line.starts_with(char::is_whitespace) {
            if let (Some(job), Some(alerts)) = (jobs.last_mut(), line.trim().strip_prefix("Alerts:")) {
                job.held = alerts.contains("job-hold") || alerts.contains("job-held");
            }
            continue;
        }
        let mut words = line.split_whitespace();
        let (Some(id), Some(owner), Some(bytes)) = (words.next(), words.next(), words.next()) else { continue };
        if queue_of(id).is_some() {
            jobs.push(Job { id: id.to_string(), owner: owner.to_string(), bytes: bytes.parse().unwrap_or(0), ..Default::default() });
        }
    }
    jobs
}

/// Each job's number and file name from `lpq -a`: rank, owner, number, name, size.
fn titles_from(listing: &str) -> Vec<(String, String)> {
    listing
        .lines()
        .filter_map(|line| {
            let line = line.trim().strip_suffix(" bytes")?;
            let (line, _) = line.trim_end().rsplit_once(' ')?;
            let mut rest = line;
            let mut words = [""; 3];
            for w in &mut words {
                let (first, after) = rest.trim_start().split_once(' ')?;
                (*w, rest) = (first, after);
            }
            Some((words[2].to_string(), rest.trim().to_string()))
        })
        .collect()
}

fn default_from(line: &str) -> Option<String> {
    line.lines().find_map(|l| l.strip_prefix("system default destination:")).map(|n| n.trim().to_string())
}

/// Each queue's device from `lpstat -v`.
fn devices_from(listing: &str) -> Vec<(String, String)> {
    listing.lines().filter_map(|l| l.strip_prefix("device for ")?.split_once(": ")).map(|(n, u)| (n.to_string(), u.trim().to_string())).collect()
}

/// Every queue, its state and what waits in it.
pub fn read() -> Printers {
    if tool("lpstat").is_none() {
        return Printers::Missing;
    }
    // It exits with 0 whether or not the scheduler answers, on some versions.
    if !run("lpstat", &["-r"], 10).is_ok_and(|s| s.starts_with("scheduler is running")) {
        return Printers::Stopped;
    }
    // With no queues lpstat fails and says so, which is an empty list.
    let queues = printers_from(&run("lpstat", &["-l", "-p"], 10).unwrap_or_default());
    if queues.is_empty() {
        return Printers::None;
    }
    let default = default_from(&run("lpstat", &["-d"], 10).unwrap_or_default());
    let devices = devices_from(&run("lpstat", &["-v"], 10).unwrap_or_default());
    let jobs = jobs_from(&run("lpstat", &["-l", "-o"], 10).unwrap_or_default());
    let titles = if jobs.is_empty() || tool("lpq").is_none() { Vec::new() } else { titles_from(&run("lpq", &["-a"], 10).unwrap_or_default()) };
    let mut list: Vec<Printer> = queues
        .into_iter()
        .map(|(mut p, current)| {
            p.default = default.as_deref() == Some(p.name.as_str());
            p.uri = devices.iter().find(|(n, _)| *n == p.name).map(|(_, u)| u.clone()).unwrap_or_default();
            p.jobs = jobs.iter().filter(|j| queue_of(&j.id) == Some(p.name.as_str())).cloned().collect();
            for job in &mut p.jobs {
                job.printing = current.as_deref() == Some(job.id.as_str());
                let number = job.id.rsplit('-').next().unwrap_or_default();
                job.title = titles.iter().find(|(n, _)| n == number).map(|(_, t)| t.clone()).unwrap_or_default();
            }
            p
        })
        .collect();
    list.sort_by_key(|p| p.title().to_lowercase());
    Printers::List(list)
}

// ------------------------------------------------------------------ changing

/// Whether a queue's name can go to a command as it is: one CUPS could have made, which no
/// command reads as an option.
fn queue_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 127 && !name.starts_with('-') && !name.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '/' | '\\' | '#' | '?' | '\'' | '"'))
}

/// Whether a job's id is a queue's name and a number.
fn job_ok(job: &str) -> bool {
    queue_of(job).is_some_and(queue_ok)
}

fn checked(ok: bool) -> Result<(), String> {
    if ok { Ok(()) } else { Err(t!("printers-it-didnt-work").to_string()) }
}

/// This person's default, which takes no password.
pub fn set_default(name: &str) -> Result<(), String> {
    checked(queue_ok(name))?;
    run("lpoptions", &["-d", name], 20).map(|_| ()).map_err(|e| short(&e))
}

pub fn set_paused(name: &str, paused: bool) -> Result<(), String> {
    checked(queue_ok(name))?;
    admin(if paused { "cupsdisable" } else { "cupsenable" }, &[name], 30)
}

pub fn remove(name: &str) -> Result<(), String> {
    checked(queue_ok(name))?;
    admin("lpadmin", &["-x", name], 30)
}

pub fn cancel(job: &str) -> Result<(), String> {
    checked(job_ok(job))?;
    admin("cancel", &[job], 30)
}

pub fn hold(job: &str, held: bool) -> Result<(), String> {
    checked(job_ok(job))?;
    admin("lp", &["-i", job, "-H", if held { "hold" } else { "resume" }], 30)
}

/// CUPS' own test page, where it is installed (looked for once).
pub fn test_page_file() -> Option<&'static str> {
    static FILE: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    *FILE.get_or_init(|| ["/usr/share/cups/data/default-testpage.pdf", "/usr/share/cups/data/testprint", "/usr/local/share/cups/data/default-testpage.pdf", "/usr/local/share/cups/data/testprint"].into_iter().find(|f| std::path::Path::new(f).is_file()))
}

pub fn test_page(name: &str) -> Result<(), String> {
    checked(queue_ok(name))?;
    let file = test_page_file().ok_or_else(|| t!("printers-it-didnt-work").to_string())?;
    run("lp", &["-d", name, file], 30).map(|_| ()).map_err(|e| short(&e))
}

/// Send a file to a queue, with `lp`'s other options (`portal::print::Job::lp_args`).
pub fn print(name: &str, file: &std::path::Path, options: &[String]) -> Result<(), String> {
    checked(queue_ok(name))?;
    let file = file.to_str().ok_or_else(|| t!("printers-it-didnt-work").to_string())?;
    let mut args: Vec<&str> = vec!["-d", name];
    args.extend(options.iter().map(String::as_str));
    // The file after "--", so no name is read as an option.
    args.extend(["--", file]);
    run("lp", &args, 120).map(|_| ()).map_err(|e| short(&e))
}

/// CUPS' web page for one queue, or its page for administration.
pub fn web_page(name: Option<&str>) -> String {
    match name {
        Some(n) => format!("http://localhost:631/printers/{}", n.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>()),
        None => "http://localhost:631/admin".to_string(),
    }
}

// ------------------------------------------------------------------ finding and adding

/// How good a way of reaching a printer is: driverless first. None: not a printer.
fn rank(uri: &str) -> Option<u8> {
    let (scheme, rest) = uri.split_once(':')?;
    match scheme {
        "ipps" | "ipp" => Some(0),
        "dnssd" if rest.contains("._ipp") => Some(0),
        "usb" => Some(1),
        // Not printers: a braille embosser's placeholder and the queues CUPS makes itself.
        "cups-brf" | "implicitclass" | "hpfax" => None,
        _ => Some(2),
    }
}

/// The printers in `lpinfo -l -v`'s listing, one entry for each, driverless first. A bare
/// backend ("socket") is a kind of address, not a printer.
fn found_from(listing: &str) -> Vec<Found> {
    let mut all: Vec<Found> = Vec::new();
    for line in listing.lines() {
        let line = line.trim();
        if let Some(uri) = line.strip_prefix("Device: uri = ") {
            all.push(Found { uri: uri.to_string(), ..Default::default() });
            continue;
        }
        let (Some(f), Some((key, value))) = (all.last_mut(), line.split_once('=')) else { continue };
        let value = value.trim();
        match key.trim() {
            "info" => f.name = value.to_string(),
            "make-and-model" if value != "Unknown" => f.model = value.to_string(),
            "device-id" => f.device_id = value.to_string(),
            _ => {}
        }
    }
    all.retain(|f| rank(&f.uri).is_some());
    all.sort_by_key(|f| (rank(&f.uri), !f.uri.starts_with("ipps:"), f.name.to_lowercase()));
    let mut seen = Vec::new();
    all.retain(|f| {
        let key = f.name.to_lowercase().replace(" (driverless)", "");
        let new = !seen.contains(&key);
        seen.push(key);
        new
    });
    all.sort_by_key(|f| (rank(&f.uri), f.name.to_lowercase()));
    all
}

/// Whether looking for printers was refused, so it has to be asked as an administrator.
pub enum FindError {
    NeedsAdmin,
    Other(String),
}

/// Printers on the network and on USB that CUPS can see.
pub fn find(as_admin: bool) -> Result<Vec<Found>, FindError> {
    let args = ["-l", "-v"];
    let listing = if as_admin && std::env::var_os("CUPS_SERVER").is_none() { as_root("lpinfo", &args).map_err(FindError::Other)? } else { run("lpinfo", &args, 45).map_err(|e| if refused(&e) { FindError::NeedsAdmin } else { FindError::Other(short(&e)) })? };
    Ok(found_from(&listing))
}

/// A typed address as a device: a full URI as it is, a host's name as an IPP printer there.
pub fn address(typed: &str) -> Option<Found> {
    let typed = typed.trim();
    if typed.is_empty() || typed.contains(char::is_whitespace) || typed.starts_with('-') {
        return None;
    }
    let (uri, host) = match typed.split_once("://") {
        // Ways to reach a printer on the network; a file or a program isn't one.
        Some((scheme, rest)) if ["ipp", "ipps", "http", "https", "socket", "lpd", "dnssd"].contains(&scheme.to_ascii_lowercase().as_str()) => (typed.to_string(), rest.split(['/', '?']).next().unwrap_or(rest)),
        Some(_) => return None,
        None => (format!("ipp://{typed}/ipp/print"), typed),
    };
    let host = host.rsplit('@').next().unwrap_or(host);
    Some(Found { uri, name: host.split(':').next().unwrap_or(host).to_string(), ..Default::default() })
}

/// A queue's name made from a printer's: CUPS takes no spaces, slashes or `#`.
fn queue_name(from: &str, taken: &[String]) -> String {
    let mut name: String = from.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    name = name.split('_').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("_");
    name = name.trim_start_matches('-').to_string();
    // CUPS takes up to 127 bytes; room is left for a number after it.
    while name.len() > 120 {
        name.pop();
    }
    if name.is_empty() {
        name = "Printer".to_string();
    }
    // CUPS matches names whatever their case.
    let free = |n: &str| !taken.iter().any(|t| t.eq_ignore_ascii_case(n));
    if free(&name) {
        return name;
    }
    (2..).map(|i| format!("{name}_{i}")).find(|n| free(n)).unwrap_or(name)
}

/// A driver for a printer that doesn't speak IPP, from those CUPS has.
fn driver(found: &Found) -> Option<String> {
    let first = |args: &[&str]| run("lpinfo", args, 45).ok().and_then(|out| best_driver(&out));
    (!found.device_id.is_empty()).then(|| first(&["--device-id", &found.device_id, "-m"])).flatten().or_else(|| (!found.model.is_empty()).then(|| first(&["--make-and-model", &found.model, "-m"])).flatten())
}

fn best_driver(listing: &str) -> Option<String> {
    let line = listing.lines().find(|l| l.contains("recommended")).or_else(|| listing.lines().next())?;
    line.split_whitespace().next().map(String::from)
}

/// Make a queue for `found`: without a driver where the printer speaks IPP Everywhere.
pub fn add(found: &Found) -> Result<(), String> {
    let taken: Vec<String> = devices_from(&run("lpstat", &["-v"], 10).unwrap_or_default()).into_iter().map(|d| d.0).collect();
    let name = queue_name(&found.name, &taken);
    let model = match rank(&found.uri) {
        Some(0) => "everywhere".to_string(),
        _ => driver(found).ok_or_else(|| t!("printers-no-driver-for-it").to_string())?,
    };
    // -E after -p turns the queue on and lets it take jobs.
    admin("lpadmin", &["-p", &name, "-E", "-v", &found.uri, "-m", &model, "-D", &found.name], 90)
}

// ------------------------------------------------------------------ screenshots

/// Made-up printers, for screenshots.
pub fn demo() -> Printers {
    let printer = |name: &str, description: &str, location: &str, state, default, jobs| Printer { name: name.into(), description: description.into(), location: location.into(), uri: String::new(), state, default, jobs };
    let job = |id: &str, title: &str, bytes, held, printing| Job { id: id.into(), title: title.into(), owner: "sam".into(), bytes, held, printing };
    Printers::List(vec![
        printer("Office", t!("printers-demo-office"), t!("printers-demo-study"), State::Printing, true, vec![job("Office-12", "report.pdf", 482_000, false, true), job("Office-13", "tickets.pdf", 96_000, true, false)]),
        printer("Photo", t!("printers-demo-photo"), "", State::OutOfPaper, false, Vec::new()),
    ])
}

pub fn demo_found() -> Vec<Found> {
    let found = |uri: &str, name: &str| Found { uri: uri.into(), name: name.into(), ..Default::default() };
    vec![found("ipps://laser.local/ipp/print", "Laser 2400"), found("usb://Example/Inkjet", "Inkjet 300")]
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "printer Empty is idle.  enabled since Thu Dec 24 19:26:09 2026\n\tForm mounted:\n\tDescription: Empty Tray\n\tAlerts: cups-waiting-for-job-completed media-empty-warning\n\tLocation: \nprinter Gone now printing Gone-4.  enabled since Thu Dec 24 19:27:36 2026\n\tThe printer may not exist or is unavailable at this time.\n\tForm mounted:\n\tDescription: Gone\n\tAlerts: none\nprinter Office now printing Office-1.  enabled since Thu Dec 24 19:25:54 2026\n\tPrinting.\n\tForm mounted:\n\tDescription: Office Laser\n\tAlerts: cups-waiting-for-job-completed\n\tLocation: Study\nprinter Old disabled since Thu Dec 24 19:26:31 2026 -\n\tPaused from test\n\tForm mounted:\n\tDescription: Old\n\tAlerts: paused\n";

    #[test]
    fn queues_and_their_states() {
        let l = printers_from(LISTING);
        assert_eq!(l.iter().map(|(p, _)| (p.name.as_str(), p.state)).collect::<Vec<_>>(), [("Empty", State::OutOfPaper), ("Gone", State::Offline), ("Office", State::Printing), ("Old", State::Paused)]);
        assert_eq!((l[2].0.title(), l[2].0.location.as_str(), l[2].1.as_deref()), ("Office Laser", "Study", Some("Office-1")));
        assert_eq!(state_of(false, false, "", "marker-supply-empty-error"), State::Attention);
        assert_eq!(state_of(false, false, "", "offline-report"), State::Offline);
        assert_eq!(state_of(false, false, "", "none"), State::Ready);
    }

    #[test]
    fn jobs_their_names_and_the_default() {
        let jobs =
            jobs_from("Office-1                sam            40960   Thu Dec 24 19:25:54 2026\n\tStatus: Printing.\n\tAlerts: job-printing\n\tqueued for Office\nHome-Office-2           sam             1024   Thu Dec 24 19:25:54 2026\n\tAlerts: job-hold-until-specified\n\tqueued for Home-Office\n");
        assert_eq!(jobs.iter().map(|j| (j.id.as_str(), j.bytes, j.held)).collect::<Vec<_>>(), [("Office-1", 40960, false), ("Home-Office-2", 1024, true)]);
        assert_eq!(queue_of("Home-Office-2"), Some("Home-Office"));
        assert_eq!(titles_from("Rank    Owner   Job     File(s)                         Total Size\nactive  sam     4       my holiday list.txt             1024 bytes\n"), [("4".to_string(), "my holiday list.txt".to_string())]);
        assert_eq!(default_from("system default destination: Office\n").as_deref(), Some("Office"));
        assert_eq!(default_from("no system default destination\n"), None);
        assert_eq!(devices_from("device for Office: ipp://localhost:8531/ipp/print\n"), [("Office".to_string(), "ipp://localhost:8531/ipp/print".to_string())]);
    }

    #[test]
    fn found_printers_are_one_each_and_driverless_first() {
        let block = |uri: &str, info: &str| format!("Device: uri = {uri}\n        class = network\n        info = {info}\n        make-and-model = Unknown\n        device-id = \n");
        let listing = [block("socket", "AppSocket/HP JetDirect"), block("socket://10.0.0.5:9100", "Laser 2400"), block("usb://Example/Inkjet", "Inkjet 300"), block("dnssd://Laser%202400._ipp._tcp.local/", "Laser 2400 (driverless)"), block("cups-brf:/", "Virtual Braille BRF Printer")].concat();
        assert_eq!(found_from(&listing).iter().map(|f| f.uri.as_str()).collect::<Vec<_>>(), ["dnssd://Laser%202400._ipp._tcp.local/", "usb://Example/Inkjet"]);
    }

    #[test]
    fn typed_addresses_and_queue_names() {
        assert_eq!(address("printer.local").map(|f| (f.uri, f.name)), Some(("ipp://printer.local/ipp/print".into(), "printer.local".into())));
        assert_eq!(address("socket://10.0.0.5:9100").map(|f| (f.uri, f.name)), Some(("socket://10.0.0.5:9100".into(), "10.0.0.5".into())));
        assert_eq!(address("two words"), None);
        assert_eq!(address("-x"), None);
        assert_eq!(address("file:///etc/passwd"), None);
        assert!(address("IPPS://laser.local/ipp/print").is_some());
        assert!(queue_name(&"打".repeat(80), &[]).len() <= 120);
        assert!(queue_ok("Office_Laser") && queue_ok("Büro") && !queue_ok("-x") && !queue_ok("a b") && !queue_ok("a/b") && !queue_ok(""));
        assert!(job_ok("Home-Office-2") && !job_ok("-x-2") && !job_ok("Office") && !job_ok("Office-"));
        assert_eq!(web_page(Some("Büro 2")), "http://localhost:631/printers/B%C3%BCro%202");
        assert_eq!(queue_name("Office Laser #2", &[]), "Office_Laser_2");
        assert_eq!(queue_name("Laser", &["laser".to_string()]), "Laser_2");
        assert_eq!(queue_name("///", &[]), "Printer");
        assert_eq!(best_driver("a:/x One\nb:/y Two (recommended)\n").as_deref(), Some("b:/y"));
    }

    #[test]
    fn refusals_are_told_from_other_trouble() {
        assert!(refused("lpadmin: Forbidden") && refused("lpadmin: Unauthorized") && refused("cupsdisable: Operation failed: client-error-forbidden"));
        assert!(!refused("lpadmin: Unable to connect to localhost:8598: Host is down"));
        assert_eq!(short("lpadmin: Unable to connect to localhost:8598: Host is down."), "Unable to connect to localhost:8598: Host is down");
    }

    /// Against whichever CUPS the environment names (CUPS_SERVER): only reads.
    #[test]
    #[ignore = "reads this computer's printers"]
    fn printers_here() {
        eprintln!("{:#?}", read());
    }

    /// Every change the page makes, against a scratch CUPS named by CUPS_SERVER, with an IPP
    /// printer at the address in RIVET_SHELL_TEST_PRINTER (ippeveprinter serves one).
    #[test]
    #[ignore = "needs a scratch CUPS and an IPP printer"]
    fn changes_against_cups() {
        let (Ok(_), Ok(uri)) = (std::env::var("CUPS_SERVER"), std::env::var("RIVET_SHELL_TEST_PRINTER")) else { panic!("set CUPS_SERVER and RIVET_SHELL_TEST_PRINTER") };
        let queue = || match read() {
            Printers::List(l) => l.into_iter().find(|p| p.name == "Rivet_Test"),
            _ => None,
        };
        add(&Found { uri, name: "Rivet Test".into(), ..Default::default() }).unwrap();
        assert_eq!(queue().map(|p| (p.description, p.state)), Some(("Rivet Test".into(), State::Ready)));
        set_default("Rivet_Test").unwrap();
        assert!(queue().unwrap().default);
        set_paused("Rivet_Test", true).unwrap();
        assert_eq!(queue().unwrap().state, State::Paused);
        test_page("Rivet_Test").unwrap();
        let job = queue().unwrap().jobs.remove(0);
        assert!(!job.held && !job.printing && !job.title.is_empty(), "{job:?}");
        hold(&job.id, true).unwrap();
        assert!(queue().unwrap().jobs[0].held);
        hold(&job.id, false).unwrap();
        assert!(!queue().unwrap().jobs[0].held);
        cancel(&job.id).unwrap();
        assert!(queue().unwrap().jobs.is_empty());
        set_paused("Rivet_Test", false).unwrap();
        assert_eq!(queue().unwrap().state, State::Ready);
        remove("Rivet_Test").unwrap();
        assert_eq!(queue(), None);
    }
}
