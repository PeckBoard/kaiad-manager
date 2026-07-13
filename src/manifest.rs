//! The plugin manifest: identity, the single `mcp.tool.invoke` hook, the MCP
//! tools this plugin provides (with their input schemas), the operator
//! settings (`base_url`, `api_key`) Peckboard's Settings UI renders, and the
//! host permissions those tools require (`provide_mcp_tools` + `http_request`
//! for the outbound calls to the Kaiad control plane, which may live on the
//! LAN).

/// Build the manifest JSON string returned by the `manifest` export.
pub fn manifest_json() -> String {
    let manifest = serde_json::json!({
        "description": env!("CARGO_PKG_DESCRIPTION"),
        "version": env!("CARGO_PKG_VERSION"),
        "repository": env!("CARGO_PKG_REPOSITORY"),

        "hooks": ["mcp.tool.invoke"],

        // tools/call against Kaiad can legitimately take tens of seconds (a
        // trigger_build or an attach_service_to_agent deploy); the default
        // 2 s Extism call budget counts host-side HTTP time, so raise it.
        "call_timeout_secs": 120,

        // Operator-editable connection settings, rendered by Peckboard's
        // Settings UI (Plugins → kaiad-manager → Settings). They live in the
        // same plugin-settings rows `config::load` reads, so a value saved in
        // the form is exactly what the next tool call uses — and unlike
        // kaiad_configure, the token never passes through a chat transcript.
        // Keys deliberately match the config.json seeding block.
        "settings": [
            {
                "key": "base_url",
                "title": "Kaiad panel URL",
                "description": "Root URL of the Kaiad control plane (panel), e.g. \"https://panel.example.com\" — /mcp is appended automatically (a full …/mcp URL is also accepted).",
                "required": true,
                "type": "url",
                "placeholder": "https://panel.example.com"
            },
            {
                "key": "api_key",
                "title": "API credential token",
                "description": "Kaiad API credential used as the Bearer token (\"kop_…\") with the mcp.read scope — plus mcp.write to run mutating tools. Mint one in the Kaiad panel under API Credentials (or POST /api/v1/admin/api-credentials).",
                "required": true,
                "type": "string",
                "secret": true,
                "placeholder": "kop_…"
            }
        ],
        "mcp_tools": [
            {
                "name": "kaiad_status",
                "title": "Kaiad connection status",
                "description": "Check the Kaiad connection: whether base_url/api_key are configured, and if so handshake with the Kaiad MCP endpoint and report server info, negotiated protocol version, the server's usage instructions, and which tools the configured credential's scopes expose. Start here when Kaiad tools misbehave.",
                "input_schema": {
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }
            },
            {
                "name": "kaiad_list_tools",
                "title": "List Kaiad tools",
                "description": "List the control-plane tools the configured Kaiad credential can use — services & deployments, builds, the built-in registry, agents, operators, incidents. Returns a compact name + description catalog (with read-only/destructive hints); pass names:[…] to fetch the full JSON input schemas of specific tools before invoking them with kaiad_call.",
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "names": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "Return full definitions (including input schema) for just these tool names, e.g. [\"create_service\"]. Omit for the compact catalog of every available tool."
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "kaiad_call",
                "title": "Call a Kaiad tool",
                "description": "Invoke one Kaiad tool by name (e.g. list_services, trigger_build, attach_service_to_agent) with arguments matching its input schema — discover names with kaiad_list_tools and schemas via its names:[…] parameter. The call is proxied to the configured Kaiad control plane's MCP server and bounded by the credential's scopes (mutating tools need mcp.write). delete_* and detach tools take effect immediately; be sure before deleting.",
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "name": {
                            "type": "string",
                            "description": "The Kaiad tool to invoke, e.g. \"list_services\"."
                        },
                        "arguments": {
                            "type": "object",
                            "description": "Arguments per that tool's input schema (kaiad_list_tools with names:[…] shows it). Omit for tools that take none."
                        }
                    },
                    "required": ["name"],
                    "additionalProperties": false
                }
            },
            {
                "name": "kaiad_configure",
                "title": "Configure the Kaiad connection",
                "description": "Set which Kaiad control plane this Peckboard talks to: base_url of the panel (e.g. \"https://panel.example.com\") and api_key (a Kaiad API credential, \"kop_…\", with the mcp.read/mcp.write scopes — minted in the Kaiad panel under API Credentials). Verifies the connection by default and reports the server info. Note the token passes through the chat transcript; operators who prefer not to can instead set both in Settings → Plugins → kaiad-manager, or in Peckboard's config.json under plugins.kaiad-manager.config.",
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "base_url": {
                            "type": "string",
                            "description": "Root URL of the Kaiad panel, e.g. \"https://panel.example.com\" — /mcp is appended automatically (a full …/mcp URL is also accepted)."
                        },
                        "api_key": {
                            "type": "string",
                            "description": "Kaiad API credential used as the Bearer token, e.g. \"kop_…\"."
                        },
                        "verify": {
                            "type": "boolean",
                            "description": "Handshake with the endpoint after saving (default true)."
                        }
                    },
                    "additionalProperties": false
                }
            }
        ],

        "permissions": [
            "provide_mcp_tools",
            "http_request"
        ],
    });
    manifest.to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn manifest_is_valid_json_with_required_fields() {
        let m: serde_json::Value = serde_json::from_str(&super::manifest_json()).unwrap();
        assert!(!m["description"].as_str().unwrap().is_empty());
        assert!(!m["version"].as_str().unwrap().is_empty());
        assert_eq!(m["hooks"], serde_json::json!(["mcp.tool.invoke"]));
        assert_eq!(m["mcp_tools"].as_array().unwrap().len(), 4);
        // Settings the operator edits in Peckboard's UI: URL + secret token,
        // keyed exactly as config.rs reads them.
        let settings = m["settings"].as_array().unwrap();
        assert_eq!(settings.len(), 2);
        assert_eq!(settings[0]["key"], "base_url");
        assert_eq!(settings[0]["type"], "url");
        assert_eq!(settings[0]["required"], true);
        assert_eq!(settings[1]["key"], "api_key");
        assert_eq!(settings[1]["type"], "string");
        assert_eq!(settings[1]["secret"], true);
        assert_eq!(settings[1]["required"], true);
        let perms = m["permissions"].as_array().unwrap();
        assert!(perms.contains(&serde_json::json!("provide_mcp_tools")));
        assert!(perms.contains(&serde_json::json!("http_request")));
        // Tool-name rule enforced by core: [a-z0-9_], ≤64 chars.
        for t in m["mcp_tools"].as_array().unwrap() {
            let name = t["name"].as_str().unwrap();
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && name.len() <= 64,
                "bad tool name {name}"
            );
        }
    }
}
