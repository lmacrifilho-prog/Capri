# Capri vendored windows-webview

Local, security-focused fork of `windows-webview 0.101.0`.

Upstream: https://github.com/microsoft/windows-rs/tree/cdb96e7fe28ed59414ae756b7f5bd627a6d6f189/crates/libs/webview  
Upstream commit: `cdb96e7fe28ed59414ae756b7f5bd627a6d6f189`  
Licenses: MIT OR Apache-2.0; original license texts are preserved.

Capri's change is restricted to `src/protocol.rs`: request-filter registration will require `ICoreWebView2_22::AddWebResourceRequestedFilterWithRequestSourceKinds` and will return the QueryInterface error instead of falling back to the deprecated legacy filter. This intentionally fails Browser initialization on runtimes that lack the source-kind-aware API.

This change does **not** provide DNS pinning or a complete network broker; those remain separate M0012 security gates.
