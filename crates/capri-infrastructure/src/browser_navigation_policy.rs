//! Conservative navigation policy for the isolated browser session.
//!
//! This policy deliberately does not grant arbitrary origins at startup. The first
//! origin is taken from the URL the user typed; another origin is admitted only
//! after a user-initiated top-level navigation. Cross-origin redirects are denied.
//! It does not filter DNS answers for subresources; that remains a separate hardening gate.

use std::collections::BTreeSet;
use url::{Host, Url};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserPolicyError {
    InvalidUrl,
    HttpsRequired,
    CredentialsForbidden,
    NonPublicDestination,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationDecision {
    Allow,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserNavigationPolicy {
    approved_origins: BTreeSet<String>,
}

impl BrowserNavigationPolicy {
    pub fn new(initial_url: &str) -> Result<Self, BrowserPolicyError> {
        let (_, origin) = parse_secure_web_url(initial_url)?;
        Ok(Self {
            approved_origins: BTreeSet::from([origin]),
        })
    }

    /// Returns whether a network resource uses HTTPS and a non-local, non-reserved host.
    /// This check is intentionally independent of the top-level origin allowlist so public CDN
    /// resources can load. It validates URL syntax and literal IP ranges; the Browser egress
    /// proxy separately validates every resolved address and pins the outbound socket.
    pub fn permits_web_resource_url(value: &str) -> bool {
        parse_secure_web_url(value).is_ok()
    }

    /// Evaluate a top-level navigation. A new origin requires a direct user
    /// gesture and cannot be introduced by a redirect.
    pub fn decide(
        &mut self,
        target_url: &str,
        user_initiated: bool,
        redirected: bool,
    ) -> NavigationDecision {
        let Ok((_, origin)) = parse_secure_web_url(target_url) else {
            return NavigationDecision::Block;
        };

        if self.approved_origins.contains(&origin) {
            return NavigationDecision::Allow;
        }

        if redirected || !user_initiated {
            return NavigationDecision::Block;
        }

        self.approved_origins.insert(origin);
        NavigationDecision::Allow
    }

    #[cfg(test)]
    fn approved_origin_count(&self) -> usize {
        self.approved_origins.len()
    }
}

fn parse_secure_web_url(value: &str) -> Result<(Url, String), BrowserPolicyError> {
    let url = Url::parse(value).map_err(|_| BrowserPolicyError::InvalidUrl)?;
    if url.scheme() != "https" {
        return Err(BrowserPolicyError::HttpsRequired);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(BrowserPolicyError::CredentialsForbidden);
    }
    if !is_public_web_host(&url) {
        return Err(BrowserPolicyError::NonPublicDestination);
    }
    let origin = url.origin().ascii_serialization();
    if origin == "null" {
        return Err(BrowserPolicyError::InvalidUrl);
    }
    Ok((url, origin))
}

fn is_public_web_host(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(domain)) => {
            let domain = domain.trim_end_matches('.').to_ascii_lowercase();
            domain.contains('.')
                && !(domain == "localhost"
                    || domain.ends_with(".localhost")
                    || domain.ends_with(".local")
                    || domain.ends_with(".lan")
                    || domain.ends_with(".home")
                    || domain.ends_with(".corp")
                    || domain.ends_with(".intranet")
                    || domain.ends_with(".internal")
                    || domain.ends_with(".home.arpa")
                    || domain.ends_with(".test")
                    || domain.ends_with(".invalid")
                    || domain.ends_with(".example"))
        }
        Some(Host::Ipv4(address)) => is_public_ipv4(address),
        Some(Host::Ipv6(address)) => {
            let segments = address.segments();
            let is_documentation_prefix = (segments[0] == 0x2001 && segments[1] == 0x0db8)
                || (segments[0] == 0x3fff && segments[1] <= 0x0fff);
            let is_ipv4_compatible = segments[..6].iter().all(|segment| *segment == 0);
            let is_ietf_protocol_assignment = segments[0] == 0x2001 && segments[1] <= 0x01ff;
            let is_6to4 = segments[0] == 0x2002;
            let is_site_local = segments[0] & 0xffc0 == 0xfec0;
            let is_discard_only =
                segments[0] == 0x0100 && segments[1..4].iter().all(|segment| *segment == 0);
            let is_nat64_well_known_prefix = segments[..6] == [0x0064, 0xff9b, 0, 0, 0, 0];
            let is_nat64_local_use_prefix =
                segments[0] == 0x0064 && segments[1] == 0xff9b && segments[2] == 0x0001;

            !(address.is_loopback()
                || address.is_unspecified()
                || address.is_unique_local()
                || address.is_unicast_link_local()
                || address.is_multicast()
                || is_documentation_prefix
                || is_ipv4_compatible
                || is_ietf_protocol_assignment
                || is_6to4
                || is_site_local
                || is_discard_only
                || is_nat64_well_known_prefix
                || is_nat64_local_use_prefix
                || address
                    .to_ipv4_mapped()
                    .is_some_and(|ipv4| !is_public_ipv4(ipv4)))
        }
        None => false,
    }
}

fn is_public_ipv4(address: std::net::Ipv4Addr) -> bool {
    let [a, b, c, _] = address.octets();
    !(a == 0
        || address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_broadcast()
        || address.is_unspecified()
        || address.is_multicast()
        || (a == 100 && (64..=127).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 192 && b == 0 && c == 2)
        || (a == 192 && b == 88 && c == 99)
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || a >= 224)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_origin_requires_https_without_credentials() {
        assert_eq!(
            BrowserNavigationPolicy::new("http://example.com"),
            Err(BrowserPolicyError::HttpsRequired)
        );
        assert_eq!(
            BrowserNavigationPolicy::new("https://user:secret@example.com"),
            Err(BrowserPolicyError::CredentialsForbidden)
        );
        assert!(BrowserNavigationPolicy::new("https://example.com").is_ok());
    }

    #[test]
    fn local_and_reserved_destinations_are_rejected() {
        for url in [
            "https://localhost/",
            "https://printer.local/",
            "https://service.internal/",
            "https://127.0.0.1/",
            "https://10.0.0.7/",
            "https://192.168.1.1/",
            "https://169.254.1.1/",
            "https://[::1]/",
            "https://[fc00::1]/",
            "https://[::7f00:1]/",
            "https://[2001:0:4136:e378:8000:63bf:3fff:fdd2]/",
            "https://[2001:20::1]/",
            "https://[2002:7f00:1::1]/",
            "https://[64:ff9b::7f00:1]/",
            "https://[64:ff9b:1::7f00:1]/",
            "https://[100::1]/",
            "https://[3fff::1]/",
            "https://[fec0::1]/",
        ] {
            assert_eq!(
                BrowserNavigationPolicy::new(url),
                Err(BrowserPolicyError::NonPublicDestination),
                "unexpectedly accepted {url}"
            );
        }
    }

    #[test]
    fn same_origin_navigation_and_redirects_are_allowed() {
        let mut policy = BrowserNavigationPolicy::new("https://example.com/start").unwrap();
        assert_eq!(
            policy.decide("https://example.com/next", false, false),
            NavigationDecision::Allow
        );
        assert_eq!(
            policy.decide("https://example.com/redirect-target", false, true),
            NavigationDecision::Allow
        );
    }

    #[test]
    fn a_new_origin_requires_a_user_initiated_top_level_navigation() {
        let mut policy = BrowserNavigationPolicy::new("https://example.com").unwrap();
        assert_eq!(
            policy.decide("https://other.example.net/", false, false),
            NavigationDecision::Block
        );
        assert_eq!(policy.approved_origin_count(), 1);
        assert_eq!(
            policy.decide("https://other.example.net/", true, false),
            NavigationDecision::Allow
        );
        assert_eq!(policy.approved_origin_count(), 2);
        assert_eq!(
            policy.decide("https://third.example.org/", false, false),
            NavigationDecision::Block
        );
    }

    #[test]
    fn cross_origin_redirects_are_rejected_even_after_another_origin_was_seen() {
        let mut policy = BrowserNavigationPolicy::new("https://example.com").unwrap();
        assert_eq!(
            policy.decide("https://other.example.net/", true, false),
            NavigationDecision::Allow
        );
        assert_eq!(
            policy.decide("https://not-approved.example.org/", true, true),
            NavigationDecision::Block
        );
    }

    #[test]
    fn subresource_policy_allows_only_https_public_resources() {
        for url in [
            "https://cdn.example.net/app.js",
            "https://images.example.org/logo.svg",
            "https://[2606:4700:4700::1111]/",
            "https://[2001:4860:4860::8888]/",
        ] {
            assert!(BrowserNavigationPolicy::permits_web_resource_url(url));
        }

        for url in [
            "http://cdn.example.net/app.js",
            "file:///C:/Windows/win.ini",
            "https://localhost/script.js",
            "https://service.lan/script.js",
            "https://printer.local/image.png",
            "https://127.0.0.1/",
            "https://10.0.0.7/",
            "https://100.64.0.1/",
            "https://192.0.2.7/",
            "https://198.51.100.7/",
            "https://203.0.113.7/",
            "https://[::1]/",
            "https://[fc00::1]/",
            "https://[2001:db8::1]/",
            "https://[::7f00:1]/",
            "https://[2001:0:4136:e378:8000:63bf:3fff:fdd2]/",
            "https://[2001:20::1]/",
            "https://[2002:7f00:1::1]/",
            "https://[64:ff9b::7f00:1]/",
            "https://[64:ff9b:1::7f00:1]/",
            "https://[100::1]/",
            "https://[3fff::1]/",
            "https://[fec0::1]/",
        ] {
            assert!(
                !BrowserNavigationPolicy::permits_web_resource_url(url),
                "unexpectedly allowed resource {url}"
            );
        }
    }

    #[test]
    fn insecure_schemes_and_malformed_urls_are_rejected() {
        let mut policy = BrowserNavigationPolicy::new("https://example.com").unwrap();
        for url in [
            "http://example.com",
            "file:///C:/Windows/win.ini",
            "javascript:alert(1)",
            "data:text/html,test",
            "not a url",
        ] {
            assert_eq!(
                policy.decide(url, true, false),
                NavigationDecision::Block,
                "unexpectedly accepted {url}"
            );
        }
    }
}
