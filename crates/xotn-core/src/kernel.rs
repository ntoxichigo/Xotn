//! Xotn Microkernel
//!
//! The core kernel provides capability-based resource management and
//! coordinates all system components through the actor model.

use std::sync::Arc;
use tokio::sync::RwLock;
use crate::actor::ActorSystem;
use crate::capability::CapabilitySet;
use crate::error::CoreResult;
use crate::resource::ResourceManager;

/// The Xotn microkernel
pub struct Kernel {
    actor_system: Arc<ActorSystem>,
    resource_manager: Arc<ResourceManager>,
    capabilities: Arc<RwLock<CapabilitySet>>,
    running: Arc<RwLock<bool>>,
}

impl Kernel {
    /// Create a new kernel instance
    pub async fn new() -> CoreResult<Self> {
        tracing::info!("Creating new Xotn kernel");
        
        let actor_system = Arc::new(ActorSystem::new().await?);
        let resource_manager = Arc::new(ResourceManager::new().await?);
        let capabilities = Arc::new(RwLock::new(CapabilitySet::default()));
        let running = Arc::new(RwLock::new(true));
        
        Ok(Self {
            actor_system,
            resource_manager,
            capabilities,
            running,
        })
    }
    
    /// Check if the kernel is running
    pub fn is_running(&self) -> bool {
        // For now, return true. In a real implementation, this would check the running state
        true
    }
    
    /// Get the actor system
    pub fn actor_system(&self) -> &Arc<ActorSystem> {
        &self.actor_system
    }
    
    /// Get the resource manager
    pub fn resource_manager(&self) -> &Arc<ResourceManager> {
        &self.resource_manager
    }
    
    /// Get capabilities
    pub async fn capabilities(&self) -> CapabilitySet {
        self.capabilities.read().await.clone()
    }
    
    /// Grant a capability
    pub async fn grant_capability(&self, capability: crate::capability::Capability) -> CoreResult<()> {
        let mut caps = self.capabilities.write().await;
        caps.grant(capability);
        Ok(())
    }
    
    /// Shutdown the kernel
    pub async fn shutdown(&self) -> CoreResult<()> {
        tracing::info!("Shutting down Xotn kernel");
        let mut running = self.running.write().await;
        *running = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_kernel_creation() {
        let kernel = Kernel::new().await.unwrap();
        assert!(kernel.is_running());
    }
}
