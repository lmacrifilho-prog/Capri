//! Entidades e tipos puros do domínio Capri.
//!
//! Esta fundação não contém dependências de UI, sistema operacional ou rede.

#![forbid(unsafe_code)]

/// Identidade imutável do produto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductIdentity {
    name: &'static str,
    version: &'static str,
}

impl ProductIdentity {
    /// Retorna o nome público do produto.
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Retorna a versão inicial do produto.
    pub const fn version(self) -> &'static str {
        self.version
    }
}

/// Identidade da aplicação Capri.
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
