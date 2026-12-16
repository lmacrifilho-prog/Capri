//! Camada de aplicação e composição de casos de uso Capri.
//!
//! O bootstrap inicial é puro e não inicia rede, armazenamento ou processos.

#![forbid(unsafe_code)]

pub mod provider_gateway;
pub mod provider_connection;

use capri_domain::{CAPRI_IDENTITY, ProductIdentity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationRuntime {
    identity: ProductIdentity,
}

impl ApplicationRuntime {
    pub const fn start() -> Self {
        Self {
            identity: CAPRI_IDENTITY,
        }
    }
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
