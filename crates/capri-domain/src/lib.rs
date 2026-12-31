//! Entidades e tipos puros do domínio Capri.
//!
//! Esta fundação não contém dependências de UI, sistema operacional ou rede.

#![forbid(unsafe_code)]

pub mod computer_use;
pub mod conversations;
pub mod mcp;
pub mod mcp_catalog;
pub mod mcp_policy;
pub mod providers;
pub mod skills;
pub mod tasks;
pub mod tools;
pub use providers::*;

/// Identidade imutável do produto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductIdentity {
    name: &'static str,
    version: &'static str,
}

impl ProductIdentity {
    pub const fn name(self) -> &'static str {
        self.name
    }
    pub const fn version(self) -> &'static str {
        self.version
    }
}

pub const CAPRI_IDENTITY: ProductIdentity = ProductIdentity {
    name: "Capri",
    version: env!("CARGO_PKG_VERSION"),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_identity_is_stable() {
        assert_eq!(CAPRI_IDENTITY.name(), "Capri");
        assert_eq!(CAPRI_IDENTITY.version(), "0.1.0");
    }
}
