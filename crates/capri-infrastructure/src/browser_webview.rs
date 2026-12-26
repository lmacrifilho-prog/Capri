//! Windows-only isolated WebView2 session.
//!
//! No GPUI HWND, browser profile, cookies, OS SSO or host-object bridge is shared.
//! Every window gets a fresh, ACL-audited user-data directory and runs in private
//! mode. Downloads, popups, site permissions and dev tools fail closed.

use crate::browser_navigation_policy::{BrowserNavigationPolicy, NavigationDecision};
use crate::windows_provider_profile_storage::create_default_browser_profile_session_directory;
use capri_application::browser::BrowserLaunchFailure;
use std::cell::RefCell;
use std::rc::Rc;
use std::thread;
use windows_webview::{
    ControllerOptions, EnvironmentOptions, PermissionState, WebResourceResponse, WebViewWindow,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserLaunchError {
    InvalidOrUnsafeUrl,
    PrivateStorageUnavailable,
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

    let spawned = thread::Builder::new()
        .name("capri-isolated-webview2".to_owned())
        .spawn(move || {
            let result = WebViewWindow::new("Capri — Navegador isolado")
                .size(1180, 780)
                .environment_options(
                    EnvironmentOptions::new()
                        .user_data_folder(user_data_folder)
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

                    #[cfg(feature = "ci-browser-session-smoke")]
                    let cross_origin_request_marker = std::env::var_os(
                        "CAPRI_CI_BROWSER_CROSS_ORIGIN_REQUEST_PATH",
                    )
                    .map(std::path::PathBuf::from);

                    let web_resources = webview.on_web_resource_requested("*", move |request| {
                        let uri = request.uri();
                        if !BrowserNavigationPolicy::permits_web_resource_url(&uri) {
                            return Some(
                                WebResourceResponse::new(Vec::new())
                                    .status(403, "Forbidden")
                                    .content_type("text/plain"),
                            );
                        }

                        #[cfg(feature = "ci-browser-session-smoke")]
                        if uri == "https://example.org/" {
                            if let Some(path) = cross_origin_request_marker.as_ref() {
                                let temporary_path = path.with_extension("tmp");
                                let write_result = std::fs::write(&temporary_path, uri.as_bytes())
                                    .and_then(|()| std::fs::rename(&temporary_path, path));
                                if let Err(error) = write_result {
                                    let _ = std::fs::remove_file(&temporary_path);
                                    eprintln!(
                                        "Could not atomically write cross-origin Browser marker: {error}"
                                    );
                                }
                            }
                            return Some(
                                WebResourceResponse::new(
                                    b"<!doctype html><title>Capri cross-origin fixture</title><p>intercepted</p>".to_vec(),
                                )
                                .content_type("text/html"),
                            );
                        }

                        None
                    })?;

                    #[cfg(feature = "ci-browser-session-smoke")]
                    let navigation_completed = {
                        let result_path = std::env::var_os("CAPRI_CI_BROWSER_SESSION_RESULT_PATH")
                            .map(std::path::PathBuf::from);
                        let completed_webview = webview.clone();
                        webview.on_navigation_completed(move |args| {
                            let source = completed_webview.source();
                            if let Some(path) = result_path.as_ref() {
                                let result = format!(
                                    "success={}\nsource={}\ntitle={}\n",
                                    args.is_success(),
                                    source,
                                    completed_webview.document_title()
                                );
                                let temporary_path = path.with_extension("tmp");
                                let write_result = std::fs::write(&temporary_path, result)
                                    .and_then(|()| std::fs::rename(&temporary_path, path));
                                if let Err(error) = write_result {
                                    let _ = std::fs::remove_file(&temporary_path);
                                    eprintln!(
                                        "Could not atomically write CI Browser navigation result: {error}"
                                    );
                                }
                            }

                            if args.is_success() && source == "https://example.com/" {
                                let iframe_fixture = r#"(() => {
                                    const frame = document.createElement("iframe");
                                    frame.title = "Capri cross-origin request fixture";
                                    frame.src = "https://example.org/";
                                    document.body.appendChild(frame);
                                    return "cross-origin iframe appended";
                                })()"#;
                                if let Err(error) =
                                    completed_webview.execute_script(iframe_fixture, |_| {})
                                {
                                    eprintln!("Could not append CI cross-origin iframe: {error}");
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
                        navigation_completed,
                    ]);

                    #[cfg(not(feature = "ci-browser-session-smoke"))]
                    window.host().retain_all([
                        navigation,
                        new_window,
                        permissions,
                        downloads,
                        web_resources,
                    ]);

                    webview.navigate(&initial_url)
                });

            if let Err(error) = result {
                eprintln!("Capri isolated WebView2 session ended with an error: {error:?}");
            }

            // Private-mode browsing data is not retained intentionally. If WebView2
            // still holds a profile file, leave the ACL-protected folder in place;
            // never broaden permissions or fall back to an unprotected temp path.
            if let Err(error) = std::fs::remove_dir_all(&cleanup_directory) {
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
            BrowserLaunchError::BrowserThreadUnavailable => {
                BrowserLaunchFailure::BrowserThreadUnavailable
            }
        })
    }
}
