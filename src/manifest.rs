//! Checks on `manifest.json`, the static manifest `peck-plugin pack` embeds
//! in the component (its full validation runs in `pack` / `check`).

const MANIFEST: &str = include_str!("../manifest.json");

fn manifest() -> serde_json::Value {
    serde_json::from_str(MANIFEST).expect("manifest.json is JSON")
}

#[test]
fn identity_matches_the_crate() {
    let m = manifest();
    assert_eq!(m["id"], "kaiad-manager");
    assert_eq!(m["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(m["hooks"], serde_json::json!(["mcp.tool.invoke"]));
    assert_eq!(m["concurrency"], 1);
    assert_eq!(m["deadline_secs"], 120);
}

#[test]
fn narrowest_capabilities() {
    let m = manifest();
    assert_eq!(
        m["capabilities"],
        serde_json::json!(["settings", "secrets", "http"])
    );
    assert_eq!(m["secrets"], serde_json::json!(["api_key"]));
    assert_eq!(
        m["network"],
        serde_json::json!({ "origin_settings": ["base_url"], "lan": true, "loopback": true })
    );
}

#[test]
fn settings_ids_are_unchanged() {
    let m = manifest();
    let settings = m["settings"].as_array().unwrap();
    assert_eq!(settings.len(), 2);
    assert_eq!(settings[0]["id"], "base_url");
    assert_eq!(settings[0]["type"], "url");
    assert_eq!(settings[1]["id"], "api_key");
    assert_eq!(settings[1]["secret"], true);
    assert!(settings.iter().all(|s| s.get("plugin_writable").is_none()));
}

#[test]
fn every_declared_tool_is_dispatched() {
    let m = manifest();
    let names: Vec<&str> = m["mcp_tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "kaiad_status",
            "kaiad_list_tools",
            "kaiad_call",
            "kaiad_configure"
        ]
    );
    for name in names {
        // Tool-name rule enforced by core: [a-z0-9_], ≤64 chars.
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && name.len() <= 64,
            "bad tool name {name}"
        );
        assert!(
            !crate::handle_invoke(serde_json::json!({ "tool": name, "arguments": {"x": 1} }))
                .contains("does not provide tool"),
            "{name} is declared but not dispatched"
        );
    }
}
