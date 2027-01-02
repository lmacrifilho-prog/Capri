# Vendored dependency provenance

- Upstream project: https://github.com/leexgone/uiautomation-rs
- Upstream release/tag: `v0.25.2`
- Upstream commit: `3571405ae996a2bfc3ec1d0b9ca4cb6a9a8c9ffd`
- License: Apache-2.0. The full upstream `LICENSE` is retained in this directory.

## Capri-specific modifications and restrictions

This local crate contains only the upstream core, errors, filters, logs, types, and variants modules required by Capri's read-only inspection adapter. It omits upstream inputs, controls, patterns, actions, events, clipboard, process, dialogs, and screenshots modules. Its Cargo manifest declares no default or optional features and does not enable keyboard/mouse, focus, or mutable control patterns.

The unconditionally imported upstream `MouseButton` symbol is removed. Input/event/pattern/clipboard/process/screenshot gated methods in the copied core and filters sources are compiled out with `#[cfg(any())]`. Focus setters and focus-state accessors, context-menu invocation, event-handler removal, and cache-request mutators are also compiled out. The public module graph intentionally does not export any input or control modules.

The dependency is consumed only by Capri's dedicated COM MTA observation worker. It is not a general-purpose RPA surface. Do not add UI side-effect APIs or restore disabled modules/features. The upstream files retain their original notices; the modifications are identified in each modified source file and here.
