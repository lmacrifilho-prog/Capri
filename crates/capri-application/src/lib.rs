//! Camada de aplicação e composição de casos de uso Capri.
//!
//! O bootstrap inicial é puro e não inicia rede, armazenamento ou processos.

#![forbid(unsafe_code)]

use capri_domain::{CAPRI_IDENTITY, ProductIdentity};

/// Estado mínimo inicializado pela camada de aplicação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationRuntime {
    identity: ProductIdentity,
}

impl ApplicationRuntime {
    /// Inicializa o núcleo da aplicação sem efeitos externos.
    pub const fn start() -> Self {
        Self {
            identity: CAPRI_IDENTITY,
        }
    }

    /// Identidade apresentada pela camada de apresentação.
    pub const fn identity(&self) -> ProductIdentity {
        self.identity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_starts_with_capri_identity() {
        let runtime = ApplicationRuntime::start();
        assert_eq!(runtime.identity().name(), "Capri");
    }
}
