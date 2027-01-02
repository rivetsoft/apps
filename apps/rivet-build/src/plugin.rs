//! `rivet-build plugin pack [DIR]`: a plugin's folder (Rivet Shell's, or the apps') as the archive its
//! listing pins in rivetsoft/plugins, its checksum beside it, and the release entry to put at the
//! top of the listing's `releases`. It runs anywhere, with no workspace: a plugin lives in its
//! author's own repository. The package's form is in docs/extensions.md, Packages.

use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::Result;

pub const HELP: &str = "\
rivet-build plugin pack [DIR] [--download URL] [--min-version VERSION]

Packs a plugin's folder (DIR, or this one) as ID-VERSION.tar.gz in the current folder, with its
SHA-256 in ID-VERSION.tar.gz.sha256 beside it. ID is the folder's name (and id= in its plugin.conf,
when it has one) and VERSION is version=. Prints the release to put at the top of the listing's
releases in rivetsoft/plugins.

  --download URL         The address the archive will be at (else a placeholder to fill in)
  --min-version VERSION  The oldest Rivet Shell it runs on, such as 0.7.0
";

/// The biggest archive the shell downloads.
const MAX_BYTES: u64 = 33_554_432;

/// What's left out of the archive: version control.
const SKIPPED: &[&str] = &[".git", ".hg", ".svn"];

pub fn run(args: &[String]) -> Result<ExitCode> {
    match args.split_first() {
        Some((c, rest)) if c == "pack" => pack_command(rest),
        Some((c, _)) if c == "-h" || c == "--help" || c == "help" => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        _ => Err("plugin what? (rivet-build plugin pack [DIR]; rivet-build plugin --help)".into()),
    }
}

fn pack_command(args: &[String]) -> Result<ExitCode> {
    let (mut dir, mut download, mut min_version) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--download" => download = Some(it.next().ok_or("--download needs an address")?.clone()),
            "--min-version" => min_version = Some(it.next().ok_or("--min-version needs a version, such as 0.7.0")?.clone()),
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(ExitCode::SUCCESS);
            }
            o if o.starts_with('-') => return Err(format!("no option {o} (rivet-build plugin --help)")),
            o if dir.is_none() => dir = Some(PathBuf::from(o)),
            o => return Err(format!("one folder at a time ({o})")),
        }
    }
    let out_dir = std::env::current_dir().map_err(|e| e.to_string())?;
    let p = pack(&dir.unwrap_or_else(|| PathBuf::from(".")), &out_dir)?;
    let entry = release_entry(&p, download.as_deref(), min_version.as_deref())?;
    println!("Wrote {} ({} KB)", p.archive.display(), p.bytes.div_ceil(1024));
    println!("sha256 {}", p.sha256);
    println!();
    if download.is_none() {
        println!("Upload the archive, then put its https address in \"download\".");
    }
    let list = if p.shell { "shell/registry.json" } else { "apps/registry.json" };
    println!("Put this at the top of \"releases\" in the {} listing ({list} in rivetsoft/plugins):", p.id);
    println!("{entry}");
    Ok(ExitCode::SUCCESS)
}

/// A packed plugin.
#[derive(Debug)]
pub struct Packed {
    pub id: String,
    pub version: String,
    pub archive: PathBuf,
    pub sha256: String,
    pub bytes: u64,
    /// A Rivet Shell plugin (it has `exec=`), listed in `shell/registry.json`; else the apps'.
    pub shell: bool,
}

/// An id is a folder name and part of a setting's key: small letters, digits, `-` and `_` (the
/// shell's rule).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') && id.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// A key's value in plugin.conf (the last one wins, as in the shell), trimmed.
fn conf_value(text: &str, key: &str) -> String {
    text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| l.split_once('=')).filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string()).next_back().unwrap_or_default()
}

/// Pack the plugin in `dir` as `ID-VERSION.tar.gz` in `out_dir`, holding the folder `ID/`.
pub fn pack(dir: &Path, out_dir: &Path) -> Result<Packed> {
    let dir = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !valid_id(&id) {
        return Err(format!("the folder's name is the plugin's id, and \"{id}\" can't be one: use small letters, digits, - and _"));
    }
    let conf = std::fs::read_to_string(dir.join("plugin.conf")).map_err(|_| format!("{} has no plugin.conf", dir.display()))?;
    let version = conf_value(&conf, "version");
    if version.is_empty() || version.chars().count() > 40 {
        return Err("plugin.conf needs version= (at most 40 characters): the listing names the same version".into());
    }
    if version.contains(['/', '\0']) {
        return Err(format!("version={version} can't be part of a file name"));
    }
    let declared = conf_value(&conf, "id");
    if !declared.is_empty() && declared != id {
        return Err(format!("plugin.conf says id={declared}, but the folder is {id}: a plugin keeps one id, so rename one to match"));
    }
    let shell = !conf_value(&conf, "exec").is_empty();
    if !shell && conf_value(&conf, "program").is_empty() && !adds_without_a_program(&conf) {
        return Err("plugin.conf needs exec= (the program Rivet Shell runs), program= (the apps') or a template, formatter or cursor theme".into());
    }
    let name = format!("{id}-{version}.tar.gz");
    let archive = out_dir.canonicalize().map_err(|e| format!("{}: {e}", out_dir.display()))?.join(&name);
    // The archive being written, when it's written inside the plugin's own folder.
    let itself = archive.strip_prefix(&dir).ok().map(Path::to_path_buf);
    check_tree(&dir, &dir, itself.as_deref())?;
    let parent = dir.parent().ok_or("a plugin's folder can't be /")?;
    // Written inside the plugin's folder, the part would change the folder under tar ("file
    // changed as we read it"), so it's made in the temporary folder and copied in after.
    let tmp = if itself.is_some() { std::env::temp_dir().join(format!("rivet-pack-{}-{name}.part", std::process::id())) } else { archive.with_extension("gz.part") };
    let made = write_archive(parent, &id, itself.as_deref(), &tmp);
    if let Err(e) = made {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let bytes = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if bytes > MAX_BYTES {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("the archive is {} MB; the shell takes at most 32 MB", bytes.div_ceil(1 << 20)));
    }
    let placed = if itself.is_some() { std::fs::copy(&tmp, &archive).map(|_| ()).and_then(|()| std::fs::remove_file(&tmp)) } else { std::fs::rename(&tmp, &archive) };
    if let Err(e) = placed {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("couldn't write {}: {e}", archive.display()));
    }
    let sha256 = sha256(&archive)?;
    let sidecar = archive.with_file_name(format!("{name}.sha256"));
    std::fs::write(&sidecar, format!("{sha256}  {name}\n")).map_err(|e| format!("couldn't write {}: {e}", sidecar.display()))?;
    Ok(Packed { id, version, archive, sha256, bytes, shell })
}

/// A contribution that needs no program of its own: a template, a formatter's filter or a cursor theme.
fn adds_without_a_program(conf: &str) -> bool {
    conf.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| l.split_once('=')).any(|(k, _)| ["template.", "formatter.", "cursor."].iter().any(|p| k.trim().starts_with(p)))
}

/// Everything in the folder is a file, a folder or a link that stays inside it, as the shell
/// requires.
fn check_tree(root: &Path, dir: &Path, itself: Option<&Path>) -> Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let rel = path.strip_prefix(root).unwrap_or(&path);
        if (dir == root && SKIPPED.contains(&e.file_name().to_string_lossy().as_ref())) || itself.is_some_and(|i| rel == i || *rel == *format!("{}.sha256", i.display())) {
            continue;
        }
        let kind = e.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            let target = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            if !target.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
                return Err(format!("{} links to {}, outside the plugin's folder: the shell won't install it", rel.display(), target.display()));
            }
        } else if kind.is_dir() {
            check_tree(root, &path, itself)?;
        } else if !kind.is_file() {
            return Err(format!("{} isn't a file, a folder or a link: the shell won't install it", rel.display()));
        }
    }
    Ok(())
}

/// `tar` of `parent/id`, gzipped, with the same bytes for the same files: names in order, no
/// owners or times of this computer.
fn write_archive(parent: &Path, id: &str, itself: Option<&Path>, to: &Path) -> Result<()> {
    let mut tar = Command::new("tar");
    tar.arg("-C").arg(parent).args(["--sort=name", "--owner=0", "--group=0", "--numeric-owner", "--mtime=@0", "--format=gnu"]);
    for s in SKIPPED {
        tar.arg(format!("--exclude={id}/{s}"));
    }
    if let Some(i) = itself {
        tar.arg(format!("--exclude={id}/{}", i.display()));
        tar.arg(format!("--exclude={id}/{}.sha256", i.display()));
    }
    tar.args(["-cf", "-", id]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut tar = tar.spawn().map_err(|e| format!("couldn't run tar: {e}"))?;
    let out = std::fs::File::create(to).map_err(|e| format!("couldn't write {}: {e}", to.display()))?;
    let gz = Command::new("gzip").args(["-n", "-9"]).stdin(tar.stdout.take().ok_or("tar gave no output")?).stdout(out).stderr(Stdio::null()).status().map_err(|e| format!("couldn't run gzip: {e}"))?;
    let t = tar.wait_with_output().map_err(|e| e.to_string())?;
    if !t.status.success() {
        return Err(format!("tar failed: {}", String::from_utf8_lossy(&t.stderr).trim()));
    }
    if !gz.success() {
        return Err("gzip failed".into());
    }
    Ok(())
}

fn sha256(file: &Path) -> Result<String> {
    let out = Command::new("sha256sum").arg(file).stdin(Stdio::null()).output().map_err(|e| format!("couldn't run sha256sum: {e}"))?;
    let sum = String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("").to_lowercase();
    if sum.len() == 64 { Ok(sum) } else { Err("sha256sum gave no checksum".into()) }
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The release, as it goes at the top of the listing's `releases`.
pub fn release_entry(p: &Packed, download: Option<&str>, min_version: Option<&str>) -> Result<String> {
    let file = p.archive.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let download = download.map(str::to_string).unwrap_or_else(|| format!("https://…/{file}"));
    if !download.starts_with("https://") || !download.ends_with(".tar.gz") {
        return Err(format!("--download should be an https address of a .tar.gz, not {download}"));
    }
    let mut entry = format!("{{ \"version\": {}, \"download\": {}, \"sha256\": {}", json_string(&p.version), json_string(&download), json_string(&p.sha256));
    if let Some(m) = min_version {
        if m.is_empty() || !m.chars().all(|c| c.is_ascii_digit() || c == '.') || m.split('.').any(str::is_empty) {
            return Err(format!("--min-version is digits and dots, such as 0.7.0, not {m}"));
        }
        entry.push_str(&format!(", \"min_version\": {}", json_string(m)));
    }
    entry.push_str(" },");
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-build-plugin-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn plugin(root: &Path, conf: &str) -> PathBuf {
        let d = root.join("weather");
        std::fs::create_dir_all(d.join("lib")).unwrap();
        std::fs::write(d.join("plugin.conf"), conf).unwrap();
        std::fs::write(d.join("weather.sh"), "#!/bin/sh\necho '{\"text\":\"sun\"}'\n").unwrap();
        std::fs::write(d.join("lib/icons.txt"), "sun\n").unwrap();
        d
    }

    fn names(archive: &Path) -> Vec<String> {
        let out = Command::new("tar").arg("-tzf").arg(archive).output().unwrap();
        String::from_utf8_lossy(&out.stdout).lines().map(String::from).collect()
    }

    #[test]
    fn packs_the_folder_under_its_id() {
        let root = scratch("pack");
        let dir = plugin(&root, "name=Weather\n# version=0.1\nversion=1.2\nexec=./weather.sh\n");
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join(".git/HEAD"), "ref").unwrap();
        std::os::unix::fs::symlink("lib/icons.txt", dir.join("icons")).unwrap();
        let p = pack(&dir, &root).unwrap();
        assert_eq!((p.id.as_str(), p.version.as_str()), ("weather", "1.2"));
        assert_eq!(p.archive, root.canonicalize().unwrap().join("weather-1.2.tar.gz"));
        assert_eq!(names(&p.archive), ["weather/", "weather/icons", "weather/lib/", "weather/lib/icons.txt", "weather/plugin.conf", "weather/weather.sh"]);
        assert_eq!(p.sha256.len(), 64);
        assert!(p.shell);
        assert_eq!(std::fs::read_to_string(root.join("weather-1.2.tar.gz.sha256")).unwrap(), format!("{}  weather-1.2.tar.gz\n", p.sha256));
        // The same files make the same archive.
        let again = pack(&dir, &root).unwrap();
        assert_eq!(again.sha256, p.sha256);
        // Written inside the plugin's own folder, it leaves itself out.
        let inside = pack(&dir, &dir).unwrap();
        let again = pack(&dir, &dir).unwrap();
        assert_eq!(inside.sha256, again.sha256);
        assert!(!names(&again.archive).iter().any(|n| n.ends_with(".tar.gz") || n.ends_with(".sha256")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn refuses_what_the_shell_would() {
        let root = scratch("refuse");
        let dir = plugin(&root, "name=Weather\nexec=./weather.sh\n");
        assert!(pack(&dir, &root).unwrap_err().contains("version="));
        std::fs::write(dir.join("plugin.conf"), "version=1\n").unwrap();
        assert!(pack(&dir, &root).unwrap_err().contains("exec="));
        std::fs::write(dir.join("plugin.conf"), "version=1\nid=forecast\nexec=./weather.sh\n").unwrap();
        assert!(pack(&dir, &root).unwrap_err().contains("id=forecast"));
        std::fs::write(dir.join("plugin.conf"), "version=1\nid=weather\ntemplate.day=notes|Day|day.md\n").unwrap();
        assert!(!pack(&dir, &root).unwrap().shell);
        std::fs::write(dir.join("plugin.conf"), "version=1\nexec=./weather.sh\n").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", dir.join("lib/out")).unwrap();
        assert!(pack(&dir, &root).unwrap_err().contains("outside"));
        std::fs::remove_file(dir.join("lib/out")).unwrap();
        std::os::unix::fs::symlink("../../elsewhere", dir.join("lib/up")).unwrap();
        assert!(pack(&dir, &root).unwrap_err().contains("outside"));
        std::fs::remove_file(dir.join("lib/up")).unwrap();
        assert!(Command::new("mkfifo").arg(dir.join("pipe")).status().unwrap().success());
        assert!(pack(&dir, &root).unwrap_err().contains("isn't a file"));
        std::fs::remove_file(dir.join("pipe")).unwrap();
        assert!(pack(&dir, &root).is_ok());
        let bad = root.join("Bad Name");
        std::fs::rename(&dir, &bad).unwrap();
        assert!(pack(&bad, &root).unwrap_err().contains("id"));
        assert!(!std::fs::read_dir(&root).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".part")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_release_entry() {
        let p = Packed { id: "weather".into(), version: "1.2".into(), archive: PathBuf::from("/x/weather-1.2.tar.gz"), sha256: "a".repeat(64), bytes: 10, shell: true };
        let sum = "a".repeat(64);
        assert_eq!(release_entry(&p, None, None).unwrap(), format!(r#"{{ "version": "1.2", "download": "https://…/weather-1.2.tar.gz", "sha256": "{sum}" }},"#));
        let url = "https://github.com/you/w/releases/download/v1.2/weather-1.2.tar.gz";
        assert_eq!(release_entry(&p, Some(url), Some("0.7.0")).unwrap(), format!(r#"{{ "version": "1.2", "download": "{url}", "sha256": "{sum}", "min_version": "0.7.0" }},"#));
        assert!(release_entry(&p, Some("http://x.org/w.tar.gz"), None).is_err());
        assert!(release_entry(&p, None, Some("soon")).is_err());
        assert!(release_entry(&p, None, Some("0..7")).is_err());
        assert_eq!(json_string("a\"b\\c\n"), r#""a\"b\\c\u000a""#);
    }
}
