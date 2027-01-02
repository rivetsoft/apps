//! Rivet FTP's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`), against the demo server (OpenSSH's sftp-server on a
//! local folder, no network). A computer without it checks what needs no server.

use std::time::Duration;

use rivet_tools::check::{Home, text};
use rivet_tools::client::{self, Client, Ran, Runner, Target};
use serde_json::{Value, json};

const FTP: &str = env!("CARGO_BIN_EXE_rivet-ftp");
const SITE: &str = "[Work site]\nprotocol = sftp\nhost = example.com\nuser = me\n";

fn has_server() -> bool {
    ["/usr/libexec/openssh/sftp-server", "/usr/lib/openssh/sftp-server", "/usr/lib/ssh/sftp-server", "/usr/libexec/sftp-server"].iter().any(|p| std::path::Path::new(p).exists())
}

#[test]
fn a_controller_lists_the_tools_and_the_saved_connections() {
    let home = Home::new("ftp");
    assert_eq!(home.list("ftp", FTP), ["ftp_list_connections", "ftp_list_folder", "ftp_download", "ftp_upload", "ftp_open_connection"]);
    assert_eq!(text(&home.call("ftp", FTP, "list_connections", json!({}), false)), "No connections are saved in Rivet FTP yet.");
    home.file(".config/rivet-ftp/connections.conf", SITE);
    let r = home.call("ftp", FTP, "list_connections", json!({}), false);
    assert_eq!((r["structuredContent"]["connections"][0]["name"].as_str(), r["structuredContent"]["connections"][0]["type"].as_str()), (Some("Work site"), Some("sftp")), "{r}");
    let no = home.call("ftp", FTP, "list_folder", json!({ "connection": "Nowhere" }), false);
    assert!(no["isError"] == true && text(&no).contains("The saved ones: Work site."), "{no}");
    // Sending files out and writing them here both need the person's OK.
    for (tool, args) in [("upload", json!({ "connection": "Work site", "files": ["/etc/hostname"] })), ("download", json!({ "connection": "Work site", "path": "a" }))] {
        assert_eq!(home.call("ftp", FTP, tool, args, false)["isError"], true);
    }
}

#[test]
fn copies_both_ways_and_writes_over_nothing() {
    if !has_server() {
        return;
    }
    let home = Home::new("ftp-copy");
    home.file(".config/rivet-ftp/connections.conf", SITE);
    let page = home.file("server/www/index.html", "<h1>Hello</h1>");
    home.file("server/www/odd name [1].txt", "odd");
    let server = page.parent().unwrap().parent().unwrap().to_str().unwrap().to_string();
    let demo = |argv: &[&str], input: &[u8], env: &[(String, String)], limit: Duration| -> Result<Ran, String> {
        let env: Vec<(String, String)> = env.iter().cloned().chain([("RIVET_FTP_DEMO_SERVER".to_string(), server.clone())]).collect();
        home.run(argv, input, &env, limit)
    };
    let call = |tool: &str, args: Value| client::call(&demo, &Target { id: "ftp", program: FTP, name: "Rivet FTP" }, tool, args, true, Client { name: "check", version: "1" }, Duration::from_secs(60)).unwrap();
    let listed = call("list_folder", json!({ "connection": "work site", "folder": "www" }));
    let names: Vec<&str> = listed["structuredContent"]["entries"].as_array().unwrap_or_else(|| panic!("{listed}")).iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["index.html", "odd name [1].txt"]);
    // Down, one file and a folder, and not over what is there.
    let into = home.path().join("Downloads");
    let got = call("download", json!({ "connection": "Work site", "path": "www/odd name [1].txt" }));
    assert_eq!(got["isError"], false, "{got}");
    assert_eq!(std::fs::read_to_string(into.join("odd name [1].txt")).unwrap(), "odd");
    assert_eq!(call("download", json!({ "connection": "Work site", "path": "www", "into": into }))["isError"], false);
    assert_eq!(std::fs::read_to_string(into.join("www/index.html")).unwrap(), "<h1>Hello</h1>");
    let again = call("download", json!({ "connection": "Work site", "path": "www" }));
    assert!(again["isError"] == true && text(&again).contains("is already there"), "{again}");
    assert!(text(&call("download", json!({ "connection": "Work site", "path": "www/none.txt" }))).starts_with("There's nothing at"));
    // Up, and not over what is there.
    let about = home.file("site/about.html", "<h1>About</h1>");
    let sent = call("upload", json!({ "connection": "Work site", "files": [about], "folder": "www" }));
    assert_eq!(sent["isError"], false, "{sent}");
    assert_eq!(std::fs::read_to_string(page.with_file_name("about.html")).unwrap(), "<h1>About</h1>");
    let index = home.file("site/index.html", "new");
    let no = call("upload", json!({ "connection": "Work site", "files": [index], "folder": "www" }));
    assert!(no["isError"] == true && text(&no).contains("is already there, so nothing was uploaded"), "{no}");
    assert_eq!(std::fs::read_to_string(&page).unwrap(), "<h1>Hello</h1>");
}
