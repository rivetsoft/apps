//! Folder listings: `MLSD`/`MLST` facts (RFC 3659), and `LIST`'s lines in the Unix and DOS forms
//! for servers without them. Names come from the server, so any that could leave the folder they
//! were listed in are dropped.

use chrono::{NaiveDate, NaiveDateTime, TimeZone};

use crate::listing::{Entry, fmt_time, ls_time, mode_from};

/// A name that stays inside its folder.
pub fn safe_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\0', '\r', '\n'])
}

/// `YYYYMMDDHHMMSS[.sss]`, which FTP gives in UTC, as seconds since 1970.
pub fn utc_time(s: &str) -> Option<i64> {
    let s = s.split('.').next()?;
    Some(NaiveDateTime::parse_from_str(s, "%Y%m%d%H%M%S").ok()?.and_utc().timestamp())
}

fn dated(mut e: Entry, mtime: Option<i64>) -> Entry {
    if let Some(t) = mtime.and_then(|t| chrono::Local.timestamp_opt(t, 0).single()) {
        e.mtime = t.timestamp();
        e.modified = fmt_time(t.into(), chrono::Local::now());
    }
    e
}

/// One `fact=value;fact=value; name` line. None for the folder itself, its parent, and lines
/// that aren't facts.
pub fn parse_mlsd(line: &str) -> Option<Entry> {
    let (facts, name) = line.split_once(' ')?;
    if !facts.contains('=') {
        return None;
    }
    let mut e = Entry { name: name.to_string(), ..Default::default() };
    let mut mtime = None;
    for fact in facts.split(';') {
        let Some((key, value)) = fact.split_once('=') else { continue };
        match key.to_ascii_lowercase().as_str() {
            "type" => {
                let v = value.to_ascii_lowercase();
                if v == "cdir" || v == "pdir" {
                    return None;
                }
                e.is_dir = v == "dir";
                e.is_link = v.starts_with("os.unix=slink") || v.starts_with("os.unix=symlink");
            }
            "size" => e.size = value.parse().unwrap_or(0),
            "modify" => mtime = utc_time(value),
            "unix.mode" => e.mode = u32::from_str_radix(value, 8).map(|m| m & 0o7777).unwrap_or(0),
            "unix.ownername" => e.owner = value.to_string(),
            "unix.groupname" => e.group = value.to_string(),
            "unix.owner" | "unix.uid" if e.owner.is_empty() => e.owner = value.to_string(),
            "unix.group" | "unix.gid" if e.group.is_empty() => e.group = value.to_string(),
            _ => {}
        }
    }
    if e.is_dir {
        e.size = 0;
    }
    safe_name(&e.name).then(|| dated(e, mtime))
}

/// One line of `LIST`: `ls -l` as Unix servers send it, or the DOS form.
pub fn parse_list(line: &str) -> Option<Entry> {
    parse_unix(line).or_else(|| parse_dos(line)).filter(|e| safe_name(&e.name))
}

/// The next `n` words, and what follows them.
fn words(line: &str, n: usize) -> (Vec<&str>, &str) {
    let mut rest = line;
    let mut found = Vec::new();
    while found.len() < n {
        let t = rest.trim_start();
        if t.is_empty() {
            break;
        }
        let end = t.find(char::is_whitespace).unwrap_or(t.len());
        found.push(&t[..end]);
        rest = &t[end..];
    }
    (found, rest)
}

fn parse_unix(line: &str) -> Option<Entry> {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (head, _) = words(line, 9);
    let perms = *head.first()?;
    if perms.len() < 10 || !"-dlcbps".contains(perms.get(..1)?) {
        return None;
    }
    // The group column is left out by some servers, so find the date by its month.
    let month = (3..head.len()).find(|&i| MONTHS.contains(&head[i]) && head[i - 1].parse::<u64>().is_ok())?;
    let (fields, rest) = words(line, month + 3);
    if fields.len() < month + 3 {
        return None;
    }
    // The name keeps its own spaces; only the single separator before it goes.
    let mut name = rest.strip_prefix(' ').unwrap_or(rest);
    let is_link = perms.starts_with('l');
    if is_link {
        name = name.split_once(" -> ").map(|(n, _)| n).unwrap_or(name);
    }
    let is_dir = perms.starts_with('d');
    let (day, time) = (fields[month + 1], fields[month + 2]);
    Some(Entry {
        name: name.to_string(),
        is_dir,
        is_link,
        size: if is_dir { 0 } else { fields[month - 1].parse().ok()? },
        modified: format!("{} {day:>2} {time:>5}", fields[month]),
        mtime: ls_time(fields[month], day, time).unwrap_or(0),
        mode: mode_from(perms),
        owner: if month > 3 { fields[2].to_string() } else { String::new() },
        group: if month > 4 { fields[3].to_string() } else { String::new() },
    })
}

/// `12-23-26  10:20AM       <DIR>          name`
fn parse_dos(line: &str) -> Option<Entry> {
    let (fields, rest) = words(line, 3);
    let [date, time, size] = fields.as_slice() else { return None };
    let mut d = date.split('-').map(|p| p.parse::<u32>().ok());
    let (month, day, year) = (d.next()??, d.next()??, d.next()??);
    let year = match year {
        0..70 => 2000 + year,
        70..100 => 1900 + year,
        y => y,
    } as i32;
    let (clock, half) = time.split_at_checked(time.len().checked_sub(2)?)?;
    let (h, m) = clock.split_once(':')?;
    let h: u32 = h.parse::<u32>().ok()? % 12 + if half.eq_ignore_ascii_case("PM") { 12 } else { 0 };
    let at = NaiveDate::from_ymd_opt(year, month, day)?.and_hms_opt(h, m.parse().ok()?, 0)?;
    let is_dir = size.eq_ignore_ascii_case("<DIR>");
    let e = Entry { name: rest.trim_start().to_string(), is_dir, size: if is_dir { 0 } else { size.parse().ok()? }, ..Default::default() };
    Some(dated(e, chrono::Local.from_local_datetime(&at).earliest().map(|t| t.timestamp())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_facts() {
        let e = parse_mlsd("type=file;size=12;modify=20260115100000;UNIX.mode=0644;UNIX.owner=1000;UNIX.group=100; odd name [1].txt").unwrap();
        assert_eq!((e.name.as_str(), e.size, e.mode, e.owner.as_str(), e.mtime), ("odd name [1].txt", 12, 0o644, "1000", 1_768_471_200));
        assert!(!e.modified.is_empty());
        assert!(parse_mlsd("Type=dir;Modify=20260115100000.123; sub").unwrap().is_dir);
        assert!(parse_mlsd("type=OS.unix=slink:/srv; link").unwrap().is_link);
        assert!(parse_mlsd("type=cdir; .").is_none() && parse_mlsd("type=pdir; ..").is_none());
        assert!(parse_mlsd("type=file; ../../.bashrc").is_none(), "a name that leaves the folder");
        assert!(parse_mlsd("250-Listing").is_none());
    }

    #[test]
    fn reads_unix_lists() {
        let e = parse_list("-rw-r--r--   1 me       staff        1234 Nov 15  2024 two  spaces .txt").unwrap();
        assert_eq!((e.name.as_str(), e.size, e.owner.as_str(), e.group.as_str(), e.modified.as_str()), ("two  spaces .txt", 1234, "me", "staff", "Nov 15  2024"));
        let d = parse_list("drwxr-xr-x 2 ftp 4096 Jan  3 09:12 no group").unwrap();
        assert!(d.is_dir && d.name == "no group" && d.group.is_empty() && d.size == 0);
        let l = parse_list("lrwxrwxrwx 1 me me 7 Jan 1 10:00 current -> releases/2").unwrap();
        assert!(l.is_link && l.name == "current");
        assert!(parse_list("total 24").is_none());
        assert!(parse_list("drwxr-xr-x 2 me me 40 Jan 1 10:00 ..").is_none());
        assert!(parse_list("-rw-r--r-- 1 me me 1 Jan 1 10:00 /etc/passwd").is_none());
    }

    #[test]
    fn reads_dos_lists() {
        let d = parse_list("12-23-26  10:20AM       <DIR>          wwwroot").unwrap();
        assert!(d.is_dir && d.name == "wwwroot");
        let f = parse_list("01-05-2025  12:05PM                  987 web config.xml").unwrap();
        assert_eq!((f.name.as_str(), f.size), ("web config.xml", 987));
        assert!(parse_list("é nonsense line here").is_none());
    }
}
