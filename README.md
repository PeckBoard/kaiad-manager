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
| `kaiad_configure` | Answers where to configure the connection (Settings); it changes nothing. |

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

2. Install this plugin from the Peckboard plugin registry and grant it. It
   requests:
   - `settings` — read its own settings;
   - `secrets` — read the secret `api_key`;
   - `http` — outbound HTTP to **the origin in setting `base_url` only**, with
     LAN and loopback addresses allowed (that is how it reaches a self-hosted
     Kaiad panel; untick them at consent if your panel is public).
3. Configure in Settings → Plugins → kaiad-manager → Settings: `base_url`
   (e.g. `https://panel.example.com`) and `api_key` (secret, `kop_…`). Both
   are written only through the admin settings API: the plugin cannot change
   the origin it may reach or its credential, so `kaiad_configure` only points
   here, and Peckboard's `config.json` no longer seeds them.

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
seconds — so the manifest sets `deadline_secs: 120`.

Outbound HTTP goes through Peckboard's `http-request` host function (the
component has no network of its own); the host checks every request against
the granted origin after DNS resolution.

## Build

A WebAssembly component for `wasm32-wasip2`, packed with `manifest.json` by
`peck-plugin` (from the Peckboard plugin SDK):

```bash
./build.sh
# → dist/kaiad-manager.wasm
```

Install it from the Plugins screen or the registry. Pushing to
`component-port` or a `v*` tag runs `.github/workflows/release.yml`, which
builds, packs and checks it with the SDK's reusable workflow.

## Tests

- `cargo test` — host-target unit tests (SSE parsing, response decoding,
  endpoint normalisation, the manifest, and the tools against a fake
  stateless Kaiad endpoint through `peckboard_plugin_sdk::host::mock`,
  including a denied secret read; no network, no wasm).
- `scripts/plugin-smoke/kaiad-manager.json` in the Peckboard repository runs
  the packed component in a scratch Peckboard against a fixture Kaiad MCP
  endpoint on loopback.
