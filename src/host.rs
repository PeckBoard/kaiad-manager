//! The Peckboard host functions this plugin calls, as thin JSON wrappers
//! over the component SDK (`peckboard_plugin_sdk::host`).
//!
//! Every host function is JSON in / JSON out. The SDK turns a capability
//! denial (`"denied: …"`), a failed operation and an `{"error": "..."}`
//! reply into `Err(String)`, so tool code can use `?`. On a native target
//! (`cargo test`) the calls go to the handler installed with
//! `peckboard_plugin_sdk::host::mock::set`.

use peckboard_plugin_sdk::host;

/// Which host function a [`call_host`] targets. `HttpRequest` needs the
/// `http` capability and only reaches the origin in setting `base_url`;
/// `GetPluginSetting` needs `settings`, and `secrets` for the secret
/// `api_key` (see `manifest.json`). The plugin never writes its settings:
/// `base_url` and `api_key` are written only through the admin settings API.
pub enum HostFn {
    HttpRequest,
    GetPluginSetting,
}

/// Invoke a host function with a JSON value and return its parsed reply.
pub fn call_host(which: HostFn, input: &serde_json::Value) -> Result<serde_json::Value, String> {
    match which {
        HostFn::HttpRequest => host::http_request(input),
        HostFn::GetPluginSetting => host::get_plugin_setting(input),
    }
}
