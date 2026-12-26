# Capri vendored windows-webview

Exact published source for `windows-webview 0.101.0`.

- Upstream repository: https://github.com/microsoft/windows-rs
- Upstream release source commit: `ac9f713f12ba61f08ad93636c7b5d602988b8320`
- Verified against docs.rs `.cargo_vcs_info.json` (`path_in_vcs=crates/libs/webview`).
- License: MIT OR Apache-2.0. Original upstream license texts are preserved.

## Capri security delta

Only `src/protocol.rs` is behaviorally modified. `add_requested_filter`
requires `ICoreWebView2_22::AddWebResourceRequestedFilterWithRequestSourceKinds`
for all request source kinds and all resource contexts. QueryInterface errors
propagate; no fallback to the deprecated legacy filter exists.

The fork remains version `0.101.0`; it does not implement DNS pinning or a
complete network broker. Those remain separate M0012 security gates.
