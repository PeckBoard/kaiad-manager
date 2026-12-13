//! Plugin configuration: where the target Kaiad control plane lives and how
//! to authenticate against it.
//!
//! The two values (`base_url`, `api_key`) are plugin settings the operator
//! edits in Peckboard's Settings UI (Plugins → kaiad-manager → Settings).
//! `base_url` names the only origin the plugin's network grant reaches and
//! `api_key` is a secret, so both are written only through the admin
//! settings API: the plugin reads them (`get-plugin-setting`) and never
//! writes them. Peckboard's `config.json` no longer seeds them.

use crate::host::{HostFn, call_host};

/// A ready-to-use target: non-empty `base_url` and `api_key`.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub base_url: String,
    pub api_key: String,
}

impl Config {
    /// The MCP endpoint URL. `base_url` is normally the Kaiad panel root
    /// (`https://panel.example.com`) and `/mcp` is appended; a value that
    /// already ends in `/mcp` is used as-is so pasting the full endpoint also
    /// works.
    pub fn endpoint(&self) -> String {
        endpoint_from(&self.base_url)
    }

    /// Identity of this configuration for session caching: a cached MCP
    /// session is only reused while the target and credential are unchanged.
    pub fn fingerprint(&self) -> String {
        format!("{}\n{}", self.base_url, self.api_key)
    }
}

pub fn endpoint_from(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/mcp") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/mcp")
    }
}

/// `api_key` shortened for echoing back to a session: enough to recognise,
/// never enough to reuse.
pub fn mask_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let head: String = chars[..6].iter().collect();
    format!("{head}…({} chars)", chars.len())
}

/// Load the configuration from plugin settings; a helpful error when either
/// half is missing.
pub fn load() -> Result<Config, String> {
    let base_url = get_setting("base_url")?.unwrap_or_default();
    let api_key = get_setting("api_key")?.unwrap_or_default();
    if base_url.trim().is_empty() || api_key.trim().is_empty() {
        return Err(NOT_CONFIGURED.to_string());
    }
    Ok(Config {
        base_url: base_url.trim().to_string(),
        api_key: api_key.trim().to_string(),
    })
}

pub fn get_setting(key: &str) -> Result<Option<String>, String> {
    let out = call_host(HostFn::GetPluginSetting, &serde_json::json!({ "key": key }))?;
    Ok(match out.get("value") {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(s)) => Some(s.clone()),
        // Tolerate a non-string value (e.g. hand-edited): keep its JSON text.
        Some(v) => Some(v.to_string()),
    })
}

/// Where the connection is configured, for an unconfigured plugin.
pub const NOT_CONFIGURED: &str = "kaiad-manager is not configured. Configure this in Settings: an \
     operator sets the Kaiad panel URL (base_url, e.g. \"https://panel.example.com\") and API \
     credential (api_key, a Kaiad API credential \"kop_…\" with the mcp.read/mcp.write scopes) \
     in Settings → Plugins → kaiad-manager.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_normalisation() {
        assert_eq!(
            endpoint_from("https://panel.example.com"),
            "https://panel.example.com/mcp"
        );
        assert_eq!(
            endpoint_from("https://panel.example.com/"),
            "https://panel.example.com/mcp"
        );
        assert_eq!(
            endpoint_from("https://panel.example.com/mcp"),
            "https://panel.example.com/mcp"
        );
        assert_eq!(
            endpoint_from("  https://kaiad.internal/mcp/  "),
            "https://kaiad.internal/mcp"
        );
    }

    #[test]
    fn key_masking_never_leaks() {
        assert_eq!(mask_key("kop_abc"), "****");
        let masked = mask_key("kop_0123456789abcdef");
        assert!(masked.starts_with("kop_01"), "{masked}");
        assert!(!masked.contains("abcdef"), "{masked}");
    }
}
