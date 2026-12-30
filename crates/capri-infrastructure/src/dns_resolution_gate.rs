//! Shared process-wide gate for all blocking system DNS calls in Capri.
//!
//! MCP and the isolated Browser proxy must acquire the same semaphore so
//! timed-out OS resolver calls cannot accumulate independently per subsystem.

use std::sync::{Arc, OnceLock};
use tokio::sync::Semaphore;

const MAX_CONCURRENT_DNS_RESOLUTIONS: usize = 1;

pub(crate) fn shared_dns_resolution_gate() -> Arc<Semaphore> {
    static GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    GATE.get_or_init(|| Arc::new(Semaphore::new(MAX_CONCURRENT_DNS_RESOLUTIONS)))
        .clone()
}

#[cfg(test)]
mod tests {
    use super::shared_dns_resolution_gate;
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn mcp_and_browser_share_one_process_wide_dns_slot() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("create test runtime");

        runtime.block_on(async {
            // These represent the two production call sites. Both adapters call
            // shared_dns_resolution_gate(), so they must receive the same gate.
            let mcp_gate = shared_dns_resolution_gate();
            let browser_gate = shared_dns_resolution_gate();
            assert!(Arc::ptr_eq(&mcp_gate, &browser_gate));

            let permit = mcp_gate
                .clone()
                .acquire_owned()
                .await
                .expect("MCP should acquire the only process-wide slot");
            let (release_sender, release_receiver) = std::sync::mpsc::channel();

            let worker = tokio::task::spawn_blocking(move || {
                // Model the native OS resolver: the blocking worker owns the
                // permit even after its async caller has stopped waiting.
                let _permit = permit;
                release_receiver
                    .recv_timeout(Duration::from_secs(5))
                    .expect("test must release simulated resolver");
            });

            let browser_attempt = tokio::time::timeout(
                Duration::from_millis(50),
                browser_gate.clone().acquire_owned(),
            )
            .await;
            assert!(
                browser_attempt.is_err(),
                "Browser must not start another OS resolver while MCP owns the shared slot"
            );

            release_sender
                .send(())
                .expect("simulated MCP resolver must still be active");
            worker
                .await
                .expect("simulated blocking resolver task must complete");

            let browser_permit = tokio::time::timeout(
                Duration::from_secs(2),
                browser_gate.acquire_owned(),
            )
            .await
            .expect("Browser should acquire the shared slot after MCP resolver exits")
            .expect("shared DNS gate must remain open");
            drop(browser_permit);
        });
    }
}
