//! Live GitHub profile loader + localStorage bookmark persistence for velumix.github.io.
use serde::Deserialize;

pub const GITHUB_URL: &str = "https://github.com/velumix";
pub const DISCORD_URL: &str = "https://discord.com/users/499413963310891017";
pub const VELUM_CODE_SITE_URL: &str = "https://velumix.github.io/velum-code-2/";
pub const VELUM_CODE_REPO_URL: &str = "https://github.com/velumix/velum-code-2";
pub const OBSERVATORY_URL: &str = "/observatory/";

#[derive(Clone, Debug)]
pub struct GitHubProfile {
    pub display_name: String,
    pub username: String,
    pub bio: String,
    pub public_repos: u32,
    pub followers: u32,
    pub live: bool,
}

impl GitHubProfile {
    pub fn snapshot() -> Self {
        Self {
            display_name: "Velumix".to_owned(),
            username: "velumix".to_owned(),
            bio: "Software & gameplay engineer building native Rust/GPUI applications, AI agent studios, code intelligence engines, and Roblox systems.".to_owned(),
            public_repos: 36,
            followers: 1,
            live: false,
        }
    }
}

#[derive(Deserialize)]
struct GhUser {
    name: Option<String>,
    login: Option<String>,
    bio: Option<String>,
    public_repos: Option<u32>,
    followers: Option<u32>,
}

pub fn parse_github_user(json: &str) -> Option<GitHubProfile> {
    let u: GhUser = serde_json::from_str(json).ok()?;
    let fallback = GitHubProfile::snapshot();
    Some(GitHubProfile {
        display_name: u
            .name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(fallback.display_name),
        username: u
            .login
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(fallback.username),
        bio: u
            .bio
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(fallback.bio),
        public_repos: u.public_repos.unwrap_or(fallback.public_repos),
        followers: u.followers.unwrap_or(fallback.followers),
        live: true,
    })
}

#[cfg(target_family = "wasm")]
pub async fn fetch_github_profile() -> Option<GitHubProfile> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let window = web_sys::window()?;
    let opts = web_sys::RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(web_sys::RequestMode::Cors);

    let headers = web_sys::Headers::new().ok()?;
    let _ = headers.set("Accept", "application/vnd.github+json");
    opts.set_headers(&headers);

    let req = web_sys::Request::new_with_str_and_init(
        "https://api.github.com/users/velumix",
        &opts,
    )
    .ok()?;
    let resp_val = JsFuture::from(window.fetch_with_request(&req)).await.ok()?;
    let resp: web_sys::Response = resp_val.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let text_val = JsFuture::from(resp.text().ok()?).await.ok()?;
    let text = text_val.as_string()?;
    parse_github_user(&text)
}

#[cfg(not(target_family = "wasm"))]
pub async fn fetch_github_profile() -> Option<GitHubProfile> {
    None
}

#[cfg(target_family = "wasm")]
pub fn load_bookmarks() -> Vec<String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("velumix-gpui-bookmarks").ok().flatten())
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
}

#[cfg(not(target_family = "wasm"))]
pub fn load_bookmarks() -> Vec<String> {
    Vec::new()
}

#[cfg(target_family = "wasm")]
pub fn save_bookmarks(ids: &[String]) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        if let Ok(json) = serde_json::to_string(ids) {
            let _ = storage.set_item("velumix-gpui-bookmarks", &json);
        }
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn save_bookmarks(_ids: &[String]) {}

#[cfg(test)]
mod tests {
    use super::parse_github_user;

    #[test]
    fn parses_github_user_profile() {
        let json = r#"{"login":"velumix","name":"Velumix","bio":"Rust + GPUI","public_repos":36,"followers":4}"#;
        let p = parse_github_user(json).expect("parsed");
        assert_eq!(p.username, "velumix");
        assert_eq!(p.display_name, "Velumix");
        assert_eq!(p.public_repos, 36);
        assert_eq!(p.followers, 4);
        assert!(p.live);
    }
}
