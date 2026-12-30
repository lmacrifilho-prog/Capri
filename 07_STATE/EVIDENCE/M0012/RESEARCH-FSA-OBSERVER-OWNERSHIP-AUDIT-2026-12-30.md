# M0012 — Static audit of app-owned FSA cancellation probes
Date: 2026-12-30
Status: STATIC_AUDIT_PASS — runtime proof still pending

## Scope

This review checks whether the File System Access (FSA) picker probes can attribute their cancellation to Capri's own WebView2/CDP session, rather than to a second test session. It does not claim that a runtime pipeline passed.

Reviewed research commits:
- Canary x64: `3140513d7a496a99b37571cdd46c1fcb945d4873`
- Canary Windows 11 ARM64: `57925b8a0e530cc38ce189f7acdd8d6a89201588`

The x64 and ARM64 branches contain the same FSA probe script and Rust handler blobs for the relevant files.

## Test-harness sequence

1. Capri's Rust WebView2 handler registers `Page.fileChooserOpened` and requests browser-process `mode=cancel`. The first synthetic HTML file-input event gates the initial navigation; later chooser events are appended to the CI marker.
2. A temporary, separate CDP session is used for the initial HTML-input capability/shape probe. It requests its own `mode=cancel`, triggers only that initial synthetic input, then sends `Page.setInterceptFileChooserDialog(enabled=false)` and closes.
3. A later independent ownership probe tries to enable legacy interception (omitting `mode`) from another session. It requires Chromium's specific conflict response indicating interception is already enabled with a mode. This check runs after the temporary observer has disabled its own interception.
4. The three FSA probes run after that ownership check. The FSA socket sends `Page.enable` and `Runtime.evaluate` only. It does not send `Page.setInterceptFileChooserDialog`, `Page.handleFileChooser`, a path, or an accept command.
5. Each API is triggered with `userGesture=true`: `showOpenFilePicker`, `showSaveFilePicker`, and `showDirectoryPicker`. The script waits for a new event entry written by Capri's Rust callback and then awaits the corresponding JavaScript Promise.
6. The assertions require the expected browser-process event type (`openFile`, `saveFile`, or `directory`), `mode=selectSingle`, a `frameId`, no `backendNodeId`, no `requestId`, and Promise result `AbortError`.

## Chromium source cross-check

The current Chromium browser-process instrumentation gathers the handlers for a file chooser by iterating Page handlers and retaining only those for which `IsInterceptingFileChooserInBrowser()` is true. It then invokes `PageHandler::InterceptFileChooser` with that filtered set. The event is sent to those handlers; a passive CDP session is not added merely by issuing `Page.enable`.

The Chromium PageHandler implementation also confirms:
- `mode=cancel` is a distinct browser-process interception mode;
- the browser-process event type is derived from the native chooser type, including `openFile`, `saveFile`, and `directory`;
- in cancel mode the event is sent without `requestId`, and the chooser callback is canceled;
- the renderer-only `backendNodeId` is not populated by this browser-process event path.

References:
- Chromium `devtools_instrumentation.cc`, handler filtering and interception call: https://chromium.googlesource.com/chromium/src/+/refs/heads/main/content/browser/devtools/devtools_instrumentation.cc#L3126
- Chromium `page_handler.cc`, browser mode, event type, cancel callback and event emission: https://chromium.googlesource.com/chromium/src/+/refs/heads/main/content/browser/devtools/protocol/page_handler.cc#L2089
- DevTools Protocol Page domain: https://chromedevtools.github.io/devtools-protocol/tot/Page/

## Conclusion and limits

The FSA test's attribution is structurally sound: the external FSA socket triggers the JavaScript APIs but does not configure interception. The application callback records the event, and the separate legacy-mode conflict probe checks that Capri's own browser-process mode remains active after the temporary observer is disabled.

This is a static source-and-harness audit only. It does not prove that Canary 162 actually emits all three expected events on x64 or native Windows 11 ARM64, and it does not establish Evergreen Stable support. The three relevant Actions runs remain queued at the time of this review, with no jobs started and no artifacts. No M0012 acceptance criterion is promoted by this document.

## Reviewed Capri source

- FSA harness: https://github.com/lmacrifilho-prog/Capri/blob/3140513d7a496a99b37571cdd46c1fcb945d4873/scripts/dev/test-window-lifecycle.ps1#L1110-L1247
- Application event callback: https://github.com/lmacrifilho-prog/Capri/blob/3140513d7a496a99b37571cdd46c1fcb945d4873/crates/capri-infrastructure/src/browser_webview.rs#L146-L204
