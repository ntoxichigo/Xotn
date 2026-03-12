//! Xotn Core - Microkernel for AI Agent Assistant
//!
//! This crate provides the foundational microkernel for Xotn, implementing
//! capability-based resource management, actor model for agents, and
//! self-hosting capabilities.

pub mod actor;
pub mod capability;
pub mod error;
pub mod kernel;
pub mod resource;
pub mod runtime;

pub use actor::{Actor, ActorId, ActorRef, ActorSystem};
pub use capability::{Capability, CapabilitySet};
pub use error::{CoreError, CoreResult};
pub use kernel::Kernel;
pub use resource::{Resource, ResourceLimits, ResourceManager};
pub use runtime::Runtime;

/// Xotn version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the Xotn core kernel
pub async fn init() -> CoreResult<Kernel> {
    tracing::info!("Initializing Xotn Core v{}", VERSION);
    Kernel::new().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_init() {
        let kernel = init().await.unwrap();
        assert!(kernel.is_running());
    }
}
