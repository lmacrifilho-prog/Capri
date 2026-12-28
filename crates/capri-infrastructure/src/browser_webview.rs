//! Windows-only isolated WebView2 session.
//!
//! No GPUI HWND, browser profile, cookies, OS SSO or host-object bridge is shared.
//! Every window gets a fresh, ACL-audited user-data directory and runs in private
//! mode. Downloads, popups, site permissions and dev tools fail closed.

use crate::browser_navigation_policy::{BrowserNavigationPolicy, NavigationDecision};
use crate::browser_network_proxy::BrowserDnsPinnedProxy;
use crate::windows_provider_profile_storage::create_default_browser_profile_session_directory;
use capri_application::browser::BrowserLaunchFailure;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::Duration;
use windows_webview::{
    ControllerOptions, EnvironmentOptions, PermissionState, WebResourceResponse, WebViewWindow,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserLaunchError {
    InvalidOrUnsafeUrl,
    PrivateStorageUnavailable,
    NetworkPolicyUnavailable,
    BrowserThreadUnavailable,
}

pub fn launch_isolated_browser(initial_url: &str) -> Result<(), BrowserLaunchError> {
    let policy = BrowserNavigationPolicy::new(initial_url)
        .map_err(|_| BrowserLaunchError::InvalidOrUnsafeUrl)?;
    let initial_url = initial_url.to_owned();
    let profile_directory = create_default_browser_profile_session_directory()
        .map_err(|_| BrowserLaunchError::PrivateStorageUnavailable)?;
    let cleanup_directory = profile_directory.clone();
    let user_data_folder = profile_directory.to_string_lossy().into_owned();

    // Start the network enforcement boundary before reporting that the browser
    // launch has been accepted. Runtime/proxy failures are synchronous, explicit
    // failures to the Application caller; no browser thread or direct-network
    // fallback is created when the proxy cannot be started.
    let proxy_runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("capri-browser-egress")
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("Capri Browser refused to start: proxy runtime unavailable ({error}).");
            let _ = remove_profile_directory_with_retry(
                &cleanup_directory,
                |directory: &std::path::Path| std::fs::remove_dir_all(directory),
            );
            return Err(BrowserLaunchError::NetworkPolicyUnavailable);
        }
    };

    let proxy = match proxy_runtime.block_on(BrowserDnsPinnedProxy::start()) {
        Ok(proxy) => proxy,
        Err(error) => {
            eprintln!("Capri Browser refused to start: DNS-pinned proxy unavailable ({error:?}).");
            proxy_runtime.shutdown_timeout(Duration::from_millis(250));
            let _ = remove_profile_directory_with_retry(
                &cleanup_directory,
                |directory: &std::path::Path| std::fs::remove_dir_all(directory),
            );
            return Err(BrowserLaunchError::NetworkPolicyUnavailable);
        }
    };
    let proxy_arguments = proxy.browser_arguments();

    let spawned = thread::Builder::new()
        .name("capri-isolated-webview2".to_owned())
        .spawn(move || {
            let result = WebViewWindow::new("Capri — Navegador isolado")
                .size(1180, 780)
                .environment_options(
                    EnvironmentOptions::new()
                        .user_data_folder(user_data_folder)
                        .additional_browser_arguments(proxy_arguments)
                        .allow_single_sign_on_using_os_primary_account(false)
                        .are_browser_extensions_enabled(false),
                )
                .controller_options(
                    ControllerOptions::new()
                        .profile_name("CapriIsolatedSession")
                        .in_private_mode(true),
                )
                .run(move |window| {
                    let webview = window.webview();
                    let settings = webview.settings()?;

                    settings.set_script_enabled(true)?;
                    settings.set_web_message_enabled(false)?;
                    settings.set_host_objects_allowed(false)?;
                    settings.set_dev_tools_enabled(false)?;
                    settings.set_default_context_menus_enabled(false)?;
                    settings.set_default_script_dialogs_enabled(false)?;
                    settings.set_general_autofill_enabled(false)?;
                    settings.set_password_autosave_enabled(false)?;
                    window.controller().set_allow_external_drop(false)?;

                    let policy = Rc::new(RefCell::new(policy));
                    let navigation_policy = Rc::clone(&policy);
                    // Do not load any network page until a synthetic chooser probe
                    // proves browser-process interception is active. Legacy renderer
                    // interception exposes backendNodeId and is not sufficient to cover
                    // File System Access pickers.
                    let file_chooser_event_result_path = std::env::var_os(
                        "CAPRI_CI_BROWSER_FILE_CHOOSER_EVENT_RESULT_PATH",
                    )
                    .map(std::path::PathBuf::from);
                    let file_chooser_policy_result_path = std::env::var_os(
                        "CAPRI_CI_BROWSER_FILE_CHOOSER_POLICY_RESULT_PATH",
                    )
                    .map(std::path::PathBuf::from);
                    let initial_navigation_webview = webview.clone();
                    let chooser_probe_initial_url = initial_url.clone();
                    let chooser_probe_decided = Arc::new(AtomicBool::new(false));
                    let chooser_probe_decided_callback = Arc::clone(&chooser_probe_decided);
                    let file_chooser_opened = webview.on_dev_tools_protocol_event(
                        "Page.fileChooserOpened",
                        move |args| {
                            if chooser_probe_decided_callback.swap(true, Ordering::AcqRel) {
                                return;
                            }

                            let parameters = args.parameter_object_as_json();
                            if let Some(path) = file_chooser_event_result_path.as_ref() {
                                let marker =
                                    format!("opened=true\nparameters={parameters}\n");
                                if let Err(error) = write_browser_ci_marker(path, &marker) {
                                    eprintln!(
                                        "Could not record CI Browser file chooser event: {error}"
                                    );
                                }
                            }

                            if confirms_browser_process_file_chooser_cancel(&parameters) {
                                if let Err(error) = write_file_chooser_policy_marker(
                                    file_chooser_policy_result_path.as_ref(),
                                    true,
                                ) {
                                    eprintln!(
                                        "Capri Browser refused navigation: could not record file chooser policy proof ({error})."
                                    );
                                    return;
                                }

                                if let Err(error) =
                                    initial_navigation_webview.navigate(&chooser_probe_initial_url)
                                {
                                    eprintln!(
                                        "Capri Browser could not start navigation after proving file chooser cancellation ({error:?})."
                                    );
                                }
                            } else {
                                let _ = write_file_chooser_policy_marker(
                                    file_chooser_policy_result_path.as_ref(),
                                    false,
                                );
                                eprintln!(
                                    "Capri Browser refused navigation: WebView2 did not prove browser-process file chooser cancellation; legacy renderer interception is insufficient."
                                );
                            }
                        },
                    )?;
                    let navigation = webview.on_navigation_starting(move |args| {
                        let decision = navigation_policy.borrow_mut().decide(
                            &args.uri(),
                            args.is_user_initiated(),
                            args.is_redirected(),
                        );
                        if decision == NavigationDecision::Block {
                            let _ = args.set_cancel(true);
                        }
                    })?;

                    let new_window = webview.on_new_window_requested(|args| {
                        let _ = args.set_handled(true);
                    })?;

                    let permissions = webview.on_permission_requested(|args| {
                        let _ = args.set_state(PermissionState::Deny);
                    })?;

                    let downloads = webview.on_download_starting(|args| {
                        let _ = args.set_cancel(true);
                        let _ = args.set_handled(true);
                    })?;

                    let web_resources = webview.on_web_resource_requested("*", |request| {
                        if BrowserNavigationPolicy::permits_web_resource_url(&request.uri()) {
                            None
                        } else {
                            Some(
                                WebResourceResponse::new(Vec::new())
                                    .status(403, "Forbidden")
                                    .content_type("text/plain"),
                            )
                        }
                    })?;

                    #[cfg(feature = "ci-browser-session-smoke")]
                    let navigation_completed = {
                        let result_path = std::env::var_os("CAPRI_CI_BROWSER_SESSION_RESULT_PATH")
                            .map(std::path::PathBuf::from);
                        let completed_webview = webview.clone();
                        webview.on_navigation_completed(move |args| {
                            if let Some(path) = result_path.as_ref() {
                                let result = format!(
                                    "success={}\nsource={}\ntitle={}\n",
                                    args.is_success(),
                                    completed_webview.source(),
                                    completed_webview.document_title()
                                );
                                if let Err(error) = write_browser_ci_marker(path, &result) {
                                    eprintln!(
                                        "Could not atomically write CI Browser navigation result: {error}"
                                    );
                                }
                            }
                        })?
                    };

                    #[cfg(feature = "ci-browser-session-smoke")]
                    window.host().retain_all([
                        navigation,
                        new_window,
                        permissions,
                        downloads,
                        web_resources,
                        file_chooser_opened,
                        navigation_completed,
                    ]);

                    #[cfg(not(feature = "ci-browser-session-smoke"))]
                    window.host().retain_all([
                        navigation,
                        new_window,
                        permissions,
                        downloads,
                        web_resources,
                        file_chooser_opened,
                    ]);

                    let file_chooser_policy_result_path = std::env::var_os(
                        "CAPRI_CI_BROWSER_FILE_CHOOSER_POLICY_RESULT_PATH",
                    )
                    .map(std::path::PathBuf::from);
                    let file_chooser_trigger_result_path = std::env::var_os(
                        "CAPRI_CI_BROWSER_FILE_CHOOSER_TRIGGER_RESULT_PATH",
                    )
                    .map(std::path::PathBuf::from);
                    enable_file_chooser_cancellation(
                        webview.clone(),
                        file_chooser_policy_result_path,
                        file_chooser_trigger_result_path,
                    )?;
                    Ok(())
                });

            if let Err(error) = result {
                eprintln!("Capri isolated WebView2 session ended with an error: {error:?}");
            }

            // Stop accepting new CONNECT requests, cancel active tunnels, then
            // bound runtime shutdown. A stuck system DNS resolver retains its
            // single global slot until it exits and cannot spawn unbounded workers.
            drop(proxy);
            proxy_runtime.shutdown_timeout(Duration::from_millis(250));

            // WebView2 may release profile handles shortly after the window loop
            // returns. Retry only transient Windows sharing/lock violations; do
            // not retry ACL or other permission failures and never alter the DACL.
            if let Err(error) = remove_profile_directory_with_retry(
                &cleanup_directory,
                |directory: &std::path::Path| std::fs::remove_dir_all(directory),
            ) {
                eprintln!(
                    "Capri isolated WebView2 profile cleanup was incomplete ({error}); protected folder retained."
                );
            }
        });

    match spawned {
        Ok(_join_handle) => Ok(()),
        Err(_) => {
            let _ = std::fs::remove_dir_all(&profile_directory);
            Err(BrowserLaunchError::BrowserThreadUnavailable)
        }
    }
}

/// Adapter concreto WebView2; o composition root o injeta pela porta Application.
#[derive(Debug, Clone, Copy, Default)]
pub struct WebView2BrowserAdapter;

impl capri_application::browser::BrowserLaunchPort for WebView2BrowserAdapter {
    fn launch_isolated_session(&self, initial_url: &str) -> Result<(), BrowserLaunchFailure> {
        launch_isolated_browser(initial_url).map_err(|failure| match failure {
            BrowserLaunchError::InvalidOrUnsafeUrl => BrowserLaunchFailure::InvalidOrUnsafeUrl,
            BrowserLaunchError::PrivateStorageUnavailable => {
                BrowserLaunchFailure::PrivateStorageUnavailable
            }
            BrowserLaunchError::NetworkPolicyUnavailable => {
                BrowserLaunchFailure::NetworkPolicyUnavailable
            }
            BrowserLaunchError::BrowserThreadUnavailable => {
                BrowserLaunchFailure::BrowserThreadUnavailable
            }
        })
    }
}

/// Writes one short CI marker through a temporary sibling file.
fn write_browser_ci_marker(path: &std::path::Path, contents: &str) -> std::io::Result<()> {
    let temporary_path = path.with_extension("tmp");
    let result = std::fs::write(&temporary_path, contents)
        .and_then(|()| std::fs::rename(&temporary_path, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary_path);
    }
    result
}

fn write_file_chooser_policy_marker(
    path: Option<&std::path::PathBuf>,
    enabled: bool,
) -> std::io::Result<()> {
    if let Some(path) = path {
        write_browser_ci_marker(
            path,
            if enabled {
                "enabled=true\n"
            } else {
                "enabled=false\n"
            },
        )
    } else {
        Ok(())
    }
}

/// The browser-process CDP mode omits renderer-only backendNodeId and the
/// requestId used by interactive "handle" mode. Requiring all fields prevents
/// accepting the renderer-only event as proof of full chooser cancellation.
fn confirms_browser_process_file_chooser_cancel(parameters: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(parameters).is_ok_and(|value| {
        value.get("mode").and_then(serde_json::Value::as_str) == Some("selectSingle")
            && value.get("type").and_then(serde_json::Value::as_str) == Some("openFile")
            && value.get("backendNodeId").is_none()
            && value.get("requestId").is_none()
    })
}

/// CDP success results must be valid JSON and must not contain a protocol error.
fn confirms_protocol_command_success(response: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(response)
        .is_ok_and(|value| value.get("error").is_none())
}

/// Enables browser-process file chooser cancellation and proves it on about:blank.
///
/// The DevTools protocol error envelope for an invalid enum is not available
/// through this windows-webview callback: the wrapper maps failed HRESULTs to
/// `Err` and discards `returnObjectAsJson`. Do not use an invalid-parameter
/// handshake here. Instead, request the valid `mode: "cancel"` behavior and
/// accept it only when the resulting event has the browser-process shape.
/// Legacy renderer events are rejected and the initial URL remains unloaded.
fn confirms_file_chooser_mode_json_error(response: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(response).is_ok_and(|value| {
        value
            .pointer("/error/code")
            .and_then(serde_json::Value::as_i64)
            == Some(-32602)
            && value
                .pointer("/error/message")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|message| message.contains("Invalid mode"))
    })
}

fn is_e_invalidarg_hresult(code: u32) -> bool {
    code == 0x8007_0057
}

fn write_file_chooser_capability_marker(path: Option<&std::path::PathBuf>, contents: &str) {
    if let Some(path) = path
        && let Err(error) = write_browser_ci_marker(path, contents)
    {
        eprintln!("Could not write Browser file chooser capability marker: {error}");
    }
}

fn start_file_chooser_cancel_probe(
    webview: windows_webview::WebView,
    policy_result_path: Option<std::path::PathBuf>,
    trigger_result_path: Option<std::path::PathBuf>,
    capability_result_path: Option<std::path::PathBuf>,
    mode_evidence: String,
) {
    let command_webview = webview.clone();
    let callback_policy_path = policy_result_path.clone();
    let callback_trigger_path = trigger_result_path.clone();
    let callback_capability_path = capability_result_path.clone();
    let sync_failure_policy_path = policy_result_path.clone();
    let sync_failure_trigger_path = trigger_result_path.clone();
    let sync_failure_capability_path = capability_result_path.clone();
    let sync_evidence = mode_evidence.clone();

    if let Err(error) = webview.call_dev_tools_protocol_method(
        "Page.setInterceptFileChooserDialog",
        r#"{ "enabled": true, "mode": "cancel" }"#,
        move |intercept_result| {
            let intercept_succeeded = intercept_result
                .as_ref()
                .is_ok_and(|json| confirms_protocol_command_success(json));
            if !intercept_succeeded {
                let _ = write_file_chooser_policy_marker(callback_policy_path.as_ref(), false);
                if let Some(path) = callback_trigger_path.as_ref() {
                    let _ = write_browser_ci_marker(path, "triggered=false\n");
                }
                let reason = match intercept_result {
                    Ok(response) => format!("unexpected CDP response: {response}"),
                    Err(error) => format!("WebView2 error: {error:?}"),
                };
                write_file_chooser_capability_marker(
                    callback_capability_path.as_ref(),
                    &format!("{sync_evidence}mode-cancel=failed; {reason}\n"),
                );
                eprintln!("Capri Browser refused navigation: mode=cancel was not accepted ({reason}).");
                return;
            }

            write_file_chooser_capability_marker(
                callback_capability_path.as_ref(),
                &format!("{sync_evidence}mode-cancel=accepted\n"),
            );

            let probe_webview = command_webview.clone();
            let evaluation = r#"{ "expression": "(() => { const input = document.createElement('input'); input.type = 'file'; input.id = 'capri-file-chooser-capability-probe'; document.body.appendChild(input); input.click(); return 'capri-file-chooser-probe'; })()", "userGesture": true, "returnByValue": true }"#;
            let result_path = callback_trigger_path.clone();
            let probe_callback_policy_path = callback_policy_path.clone();
            let probe_callback_capability_path = callback_capability_path.clone();
            let probe_sync_failure_policy_path = callback_policy_path.clone();
            let probe_sync_failure_trigger_path = callback_trigger_path.clone();
            let probe_sync_failure_capability_path = callback_capability_path.clone();
            let probe_evidence = sync_evidence.clone();
            let probe_sync_evidence = probe_evidence.clone();

            if let Err(error) = probe_webview.call_dev_tools_protocol_method(
                "Runtime.evaluate",
                evaluation,
                move |evaluation_result| {
                    let succeeded = evaluation_result
                        .as_ref()
                        .ok()
                        .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
                        .is_some_and(|value| {
                            value.get("exceptionDetails").is_none()
                                && value
                                    .pointer("/result/value")
                                    .and_then(serde_json::Value::as_str)
                                    == Some("capri-file-chooser-probe")
                        });
                    if let Some(path) = result_path.as_ref() {
                        let marker = if succeeded {
                            "triggered=true\n"
                        } else {
                            "triggered=false\n"
                        };
                        if let Err(error) = write_browser_ci_marker(path, marker) {
                            eprintln!("Could not record CI Browser file chooser probe result: {error}");
                        }
                    }
                    if !succeeded {
                        let _ = write_file_chooser_policy_marker(
                            probe_callback_policy_path.as_ref(),
                            false,
                        );
                        write_file_chooser_capability_marker(
                            probe_callback_capability_path.as_ref(),
                            &format!("{probe_evidence}mode-cancel=accepted\nprobe=failed\n"),
                        );
                        eprintln!("Capri Browser refused navigation: synthetic file chooser capability probe failed.");
                    } else {
                        write_file_chooser_capability_marker(
                            probe_callback_capability_path.as_ref(),
                            &format!("{probe_evidence}mode-cancel=accepted\nprobe=triggered\n"),
                        );
                    }
                },
            ) {
                let _ = write_file_chooser_policy_marker(
                    probe_sync_failure_policy_path.as_ref(),
                    false,
                );
                if let Some(path) = probe_sync_failure_trigger_path.as_ref() {
                    let _ = write_browser_ci_marker(path, "triggered=false\n");
                }
                write_file_chooser_capability_marker(
                    probe_sync_failure_capability_path.as_ref(),
                    &format!("{probe_sync_evidence}mode-cancel=accepted\nprobe=call-failed; error={error:?}\n"),
                );
                eprintln!("Capri Browser refused navigation: could not trigger chooser probe ({error:?}).");
            }
        },
    ) {
        let _ = write_file_chooser_policy_marker(sync_failure_policy_path.as_ref(), false);
        if let Some(path) = sync_failure_trigger_path.as_ref() {
            let _ = write_browser_ci_marker(path, "triggered=false\n");
        }
        write_file_chooser_capability_marker(
            sync_failure_capability_path.as_ref(),
            &format!("{mode_evidence}mode-cancel=call-failed; error={error:?}\n"),
        );
        eprintln!("Capri Browser refused navigation: mode=cancel call failed ({error:?}).");
    }
}

fn verify_file_chooser_mode_parameter(
    webview: windows_webview::WebView,
    policy_result_path: Option<std::path::PathBuf>,
    trigger_result_path: Option<std::path::PathBuf>,
    capability_result_path: Option<std::path::PathBuf>,
) {
    let baseline_callback_webview = webview.clone();
    let baseline_callback_policy_path = policy_result_path.clone();
    let baseline_callback_trigger_path = trigger_result_path.clone();
    let baseline_callback_capability_path = capability_result_path.clone();
    let baseline_sync_failure_policy_path = policy_result_path.clone();
    let baseline_sync_failure_trigger_path = trigger_result_path.clone();
    let baseline_sync_failure_capability_path = capability_result_path.clone();

    if let Err(error) = webview.call_dev_tools_protocol_method(
        "Page.setInterceptFileChooserDialog",
        r#"{ "enabled": true, "mode": "cancel" }"#,
        move |baseline_result| {
            let baseline_succeeded = baseline_result
                .as_ref()
                .is_ok_and(|json| confirms_protocol_command_success(json));
            if !baseline_succeeded {
                let _ = write_file_chooser_policy_marker(
                    baseline_callback_policy_path.as_ref(),
                    false,
                );
                if let Some(path) = baseline_callback_trigger_path.as_ref() {
                    let _ = write_browser_ci_marker(path, "triggered=false\n");
                }
                let reason = match baseline_result {
                    Ok(response) => format!("unexpected CDP response: {response}"),
                    Err(error) => format!("WebView2 error: {error:?}"),
                };
                write_file_chooser_capability_marker(
                    baseline_callback_capability_path.as_ref(),
                    &format!("baseline-enabled-true-mode-cancel=failed; {reason}\n"),
                );
                eprintln!("Capri Browser refused navigation: file chooser baseline failed ({reason}).");
                return;
            }

            eprintln!("Browser diagnostic: enabled=true with mode=cancel was accepted.");
            let mode_callback_webview = baseline_callback_webview.clone();
            let mode_callback_policy_path = baseline_callback_policy_path.clone();
            let mode_callback_trigger_path = baseline_callback_trigger_path.clone();
            let mode_callback_capability_path = baseline_callback_capability_path.clone();
            let mode_sync_failure_policy_path = baseline_callback_policy_path.clone();
            let mode_sync_failure_trigger_path = baseline_callback_trigger_path.clone();
            let mode_sync_failure_capability_path = baseline_callback_capability_path.clone();

            if let Err(error) = baseline_callback_webview.call_dev_tools_protocol_method(
                "Page.setInterceptFileChooserDialog",
                r#"{ "enabled": true, "mode": "capri-invalid-capability-probe" }"#,
                move |mode_result| {
                    let mode_validation = match &mode_result {
                        Ok(response) => confirms_file_chooser_mode_json_error(response),
                        Err(error) => is_e_invalidarg_hresult(error.code().0 as u32),
                    };
                    if !mode_validation {
                        let _ = write_file_chooser_policy_marker(
                            mode_callback_policy_path.as_ref(),
                            false,
                        );
                        if let Some(path) = mode_callback_trigger_path.as_ref() {
                            let _ = write_browser_ci_marker(path, "triggered=false\n");
                        }
                        let reason = match mode_result {
                            Ok(response) => format!("invalid mode was not rejected: {response}"),
                            Err(error) => format!("unexpected HRESULT: 0x{:08X}", error.code().0 as u32),
                        };
                        write_file_chooser_capability_marker(
                            mode_callback_capability_path.as_ref(),
                            &format!("baseline-enabled-true-mode-cancel=accepted\ninvalid-mode=rejected-no\n{reason}\n"),
                        );
                        eprintln!("Capri Browser refused navigation: runtime did not prove mode validation ({reason}).");
                        return;
                    }

                    let mode_evidence = match &mode_result {
                        Ok(response) => format!(
                            "baseline-enabled-true-mode-cancel=accepted\ninvalid-mode=rejected-cdp\nresponse={response}\n"
                        ),
                        Err(error) => format!(
                            "baseline-enabled-true-mode-cancel=accepted\ninvalid-mode=rejected-e-invalidarg\nhresult=0x{:08X}\n",
                            error.code().0 as u32
                        ),
                    };
                    write_file_chooser_capability_marker(
                        mode_callback_capability_path.as_ref(),
                        &mode_evidence,
                    );
                    eprintln!("Browser diagnostic: invalid mode rejected; mode parameter validation is present.");

                    start_file_chooser_cancel_probe(
                        mode_callback_webview.clone(),
                        mode_callback_policy_path,
                        mode_callback_trigger_path,
                        mode_callback_capability_path,
                        mode_evidence,
                    );
                },
            ) {
                let _ = write_file_chooser_policy_marker(
                    mode_sync_failure_policy_path.as_ref(),
                    false,
                );
                if let Some(path) = mode_sync_failure_trigger_path.as_ref() {
                    let _ = write_browser_ci_marker(path, "triggered=false\n");
                }
                write_file_chooser_capability_marker(
                    mode_sync_failure_capability_path.as_ref(),
                    &format!("baseline-enabled-true-mode-cancel=accepted\ninvalid-mode=call-failed; error={error:?}\n"),
                );
                eprintln!("Capri Browser refused navigation: invalid-mode call failed ({error:?}).");
            }
        },
    ) {
        let _ = write_file_chooser_policy_marker(
            baseline_sync_failure_policy_path.as_ref(),
            false,
        );
        if let Some(path) = baseline_sync_failure_trigger_path.as_ref() {
            let _ = write_browser_ci_marker(path, "triggered=false\n");
        }
        write_file_chooser_capability_marker(
            baseline_sync_failure_capability_path.as_ref(),
            &format!("baseline-enabled-false=call-failed; error={error:?}\n"),
        );
        eprintln!("Capri Browser refused navigation: baseline call failed ({error:?}).");
    }
}

fn enable_file_chooser_cancellation(
    webview: windows_webview::WebView,
    policy_result_path: Option<std::path::PathBuf>,
    trigger_result_path: Option<std::path::PathBuf>,
) -> windows_webview::Result<()> {
    let capability_result_path =
        std::env::var_os("CAPRI_CI_BROWSER_FILE_CHOOSER_CAPABILITY_RESULT_PATH")
            .map(std::path::PathBuf::from);
    let page_webview = webview.clone();
    let callback_policy_path = policy_result_path.clone();
    let callback_trigger_path = trigger_result_path.clone();
    let callback_capability_path = capability_result_path.clone();
    let sync_failure_policy_path = policy_result_path.clone();
    let sync_failure_trigger_path = trigger_result_path.clone();
    let sync_failure_capability_path = capability_result_path.clone();

    if let Err(error) =
        webview.call_dev_tools_protocol_method("Page.enable", "{}", move |page_result| {
            if let Err(error) = page_result {
                let _ = write_file_chooser_policy_marker(callback_policy_path.as_ref(), false);
                if let Some(path) = callback_trigger_path.as_ref() {
                    let _ = write_browser_ci_marker(path, "triggered=false\n");
                }
                write_file_chooser_capability_marker(
                    callback_capability_path.as_ref(),
                    &format!("page-enable=failed; error={error:?}\n"),
                );
                eprintln!(
                    "Capri Browser refused navigation: could not enable Page domain ({error:?})."
                );
                return;
            }
            verify_file_chooser_mode_parameter(
                page_webview.clone(),
                policy_result_path,
                trigger_result_path,
                capability_result_path,
            );
        })
    {
        let _ = write_file_chooser_policy_marker(sync_failure_policy_path.as_ref(), false);
        if let Some(path) = sync_failure_trigger_path.as_ref() {
            let _ = write_browser_ci_marker(path, "triggered=false\n");
        }
        write_file_chooser_capability_marker(
            sync_failure_capability_path.as_ref(),
            &format!("page-enable=call-failed; error={error:?}\n"),
        );
        return Err(error);
    }
    Ok(())
}
/// Removes a closed WebView2 session directory, retrying only transient Windows
/// sharing/lock violations. The bounded retry never changes directory permissions.
fn remove_profile_directory_with_retry<F>(
    directory: &std::path::Path,
    mut remove: F,
) -> std::io::Result<()>
where
    F: FnMut(&std::path::Path) -> std::io::Result<()>,
{
    const MAX_ATTEMPTS: u8 = 9;
    const RETRY_DELAY: Duration = Duration::from_millis(250);

    let mut attempt = 0;
    loop {
        attempt += 1;
        match remove(directory) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error)
                if attempt < MAX_ATTEMPTS
                    && matches!(error.raw_os_error(), Some(32) | Some(33)) =>
            {
                thread::sleep(RETRY_DELAY);
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod file_chooser_policy_tests {
    use super::{confirms_browser_process_file_chooser_cancel, confirms_protocol_command_success};

    #[test]
    fn recognizes_only_successful_protocol_command_responses() {
        assert!(confirms_protocol_command_success("{}"));
        assert!(confirms_protocol_command_success(r#"{ "result": {} }"#));
        assert!(!confirms_protocol_command_success(
            r#"{ "error": { "code": -32602, "message": "Invalid params" } }"#
        ));
        assert!(!confirms_protocol_command_success("not-json"));
    }

    #[test]
    fn accepts_only_browser_process_cancel_events() {
        assert!(confirms_browser_process_file_chooser_cancel(
            r#"{ "frameId": "frame-1", "mode": "selectSingle", "type": "openFile" }"#
        ));
        assert!(!confirms_browser_process_file_chooser_cancel(
            r#"{ "frameId": "frame-1", "backendNodeId": 5, "mode": "selectSingle" }"#
        ));
        assert!(!confirms_browser_process_file_chooser_cancel(
            r#"{ "frameId": "frame-1", "mode": "selectSingle", "type": "openFile", "requestId": "request-1" }"#
        ));
        assert!(!confirms_browser_process_file_chooser_cancel(
            r#"{ "frameId": "frame-1", "mode": "selectMultiple", "type": "openFile" }"#
        ));
        assert!(!confirms_browser_process_file_chooser_cancel(
            r#"{ "frameId": "frame-1", "mode": "selectSingle", "type": "saveFile" }"#
        ));
    }
}

#[cfg(test)]
mod profile_cleanup_tests {
    use super::remove_profile_directory_with_retry;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(1);

    fn unique_test_directory() -> std::path::PathBuf {
        let sequence = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "capri-webview-cleanup-test-{}-{sequence}",
            std::process::id()
        ))
    }

    #[test]
    fn retries_transient_sharing_violations_until_profile_is_removed() {
        let directory = unique_test_directory();
        std::fs::create_dir_all(&directory).expect("create isolated test directory");
        std::fs::write(directory.join("profile.dat"), b"test").expect("create test profile file");
        let mut attempts = 0;

        remove_profile_directory_with_retry(&directory, |path| {
            attempts += 1;
            if attempts < 3 {
                return Err(std::io::Error::from_raw_os_error(32));
            }
            std::fs::remove_dir_all(path)
        })
        .expect("transient profile lock should be retried");

        assert_eq!(attempts, 3);
        assert!(!directory.exists());
    }

    #[test]
    fn does_not_retry_permission_errors() {
        let directory = unique_test_directory();
        let mut attempts = 0;

        let error = remove_profile_directory_with_retry(&directory, |_path| {
            attempts += 1;
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "simulated ACL failure",
            ))
        })
        .expect_err("permission errors must remain failures");

        assert_eq!(attempts, 1);
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    }
}
