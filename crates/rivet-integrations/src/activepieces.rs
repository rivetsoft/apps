//! Activepieces Community on the person's Burrow Bubble server: hundreds of apps through its own
//! MCP server, each app connected in Activepieces. Burrow Bubble's compose file runs it with
//! Activepieces' own OAuth apps off (`AP_CLOUD_AUTH_ENABLED=false`), because those send each
//! sign-in and every token refresh through Activepieces' cloud. So an app that signs in there
//! does it with an OAuth app of the person's own, and its tokens stay on the server.
//!
//! A Rivet reaches it like any MCP server that signs in ([crate::signin]): on a computer through
//! the browser, on Burrow Bubble through the web app.

/// The source name in an integration's record, and the catalog's engine.
pub const SOURCE: &str = "activepieces";

/// Its MCP server's address, from the address Activepieces is served at. The project's server
/// (`/mcp`), whose sign-in asks which project to connect.
pub fn mcp_address(url: &str) -> String {
    format!("{}/mcp", url.trim().trim_end_matches('/'))
}

/// Where Activepieces is, as a Burrow Bubble server gives it: an https address, or None.
pub fn address(given: &str) -> Option<String> {
    let url = given.trim().trim_end_matches('/');
    (url.starts_with("https://") && url.len() > "https://".len() && !url.contains(char::is_whitespace)).then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_mcp_server_is_at_mcp() {
        assert_eq!(mcp_address("https://automations.example.org/"), "https://automations.example.org/mcp");
        assert_eq!(address(" https://automations.example.org/ ").as_deref(), Some("https://automations.example.org"));
        assert_eq!(address("http://automations.example.org"), None, "a sign-in only goes over https");
        assert_eq!(address(""), None);
        assert_eq!(address("https://"), None);
    }
}
