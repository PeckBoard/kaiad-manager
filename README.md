# Peckboard kaiad-manager Plugin

Manage a [Kaiad](https://kaiad.dev) control plane from Peckboard sessions.
Kaiad ships a hosted MCP server (`POST <panel-host>/mcp`, Streamable HTTP in
stateless mode, Bearer `kop_…` API credentials); this plugin bridges it into
every Peckboard session as MCP tools.

## Tools

| Tool | What it does |
| --- | --- |
| `kaiad_status` | Configuration + connectivity diagnostics: handshake, server info, negotiated protocol version, and the tool catalog your credential's scopes expose. |
| `kaiad_list_tools` | The live catalog (services & deployments, builds, the built-in registry, agents, operators, incidents). Compact by default; `names:[…]` returns full input schemas. |
| `kaiad_call` | Proxy one tool invocation (`tools/call`) to the Kaiad MCP server, e.g. `{"name":"list_services","arguments":{}}`. |
| `kaiad_configure` | Set `base_url` / `api_key` and verify the connection. |

Deliberately a passthrough surface rather than a static mirror of Kaiad's
tools: the catalog is discovered live, so it always matches your Kaiad version
and your credential's scopes, and it doesn't bloat every session's tool list.

## Setup

1. In the Kaiad panel mint an **API credential** with the `mcp.read` scope —
   plus `mcp.write` if the tools should be able to mutate (create/update/
   delete, deploy, trigger builds):

   ```bash
   curl -sX POST https://<panel>/api/v1/admin/api-credentials \
     -H "Authorization: Bearer $ADMIN_TOKEN" \
     -H "Content-Type: application/json" \
     -d '{"name":"peckboard","scopes":["mcp.read","mcp.write"]}'
   # => { "token": "kop_...", ... }
   ```

2. Install this plugin from the Peckboard plugin registry and approve it. It
   asks for two permissions:
   - `provide_mcp_tools` — contribute the four tools above;
   - `http_request` — outbound HTTP **including private/LAN targets** (that is
     how it reaches a self-hosted Kaiad panel; approve accordingly).
3. Configure, either
   - **in the Settings UI** (recommended, secret-free): Settings → Plugins →
     kaiad-manager → Settings — the plugin declares `base_url` (URL) and
     `api_key` (secret) in its manifest, so Peckboard renders the form and
     stores both in the plugin's settings, or
   - from any session: `kaiad_configure` with
     `{"base_url":"https://panel.example.com","api_key":"kop_…"}` (the token
     passes through the chat transcript), or
   - in Peckboard's `config.json` (re-applied on every start, wins over the
     other two):

     ```json
     {
       "plugins": {
         "kaiad-manager": {
           "config": {
             "base_url": "https://panel.example.com",
             "api_key": "kop_xxxxxxxxxxxxxxxxxxxx"
           }
         }
       }
     }
     ```

4. `kaiad_status` should report `connected: true` and the tool catalog.

## How It Talks to Kaiad

`src/mcp_client.rs` implements the Streamable HTTP client: `initialize` (once
per configuration, negotiating the protocol version) then plain
Bearer-authenticated `tools/list` / `tools/call` POSTs, parsing both
plain-JSON and SSE-framed responses. Kaiad's transport is **stateless** — a
fresh MCP session per request, bound to the credential's tenant and scopes —
so no `Mcp-Session-Id` header is exchanged; if a stateful deployment does
issue one, the client honours it (echoes it on every request, re-initialises
once on expiry, `DELETE`s it on shutdown). Slow calls are expected — a
`trigger_build` or an `attach_service_to_agent` deploy takes tens of
seconds — so the manifest declares `call_timeout_secs: 120`.

Outbound HTTP goes through Peckboard's `peckboard_http_request` host function
(the WASM sandbox has no network); Peckboard ≥ the version introducing that
host function is required (`min_peckboard` in the registry entry).

## Build

```bash
./build.sh
# → target/wasm32-unknown-unknown/release/peckboard_kaiad_manager_plugin.wasm
```

Copy the artifact to `<dataDir>/plugins/kaiad-manager.wasm` (the file stem is
the plugin id) and restart Peckboard, or install via the registry.

## Tests

- `cargo test` — host-target unit tests (SSE parsing, response decoding,
  endpoint normalisation, verdict shapes; no network, no wasm).
- Peckboard core's `tests/kaiad_manager_plugin.rs` drives the built wasm
  end-to-end against a mock Kaiad MCP endpoint on loopback (stateless
  handshake, SSE and JSON framings, scope-error surfacing, slow calls). Build
  the wasm first or the test skips.
