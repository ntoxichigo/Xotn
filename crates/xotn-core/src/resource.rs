//! Resource Management
//!
//! Manages system resources (CPU, memory, network) with configurable
//! limits and monitoring.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use crate::error::{CoreError, CoreResult};

/// Resource types
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceType {
    /// CPU resources
    Cpu,
    /// Memory resources
    Memory,
    /// Network bandwidth
    Network,
    /// Disk space
    Disk,
    /// File descriptors
    FileDescriptors,
    /// Custom resource
    Custom(String),
}

/// Resource limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimits {
    /// Maximum CPU usage (percentage)
    pub max_cpu_percent: Option<f64>,
    /// Maximum memory usage (bytes)
    pub max_memory_bytes: Option<u64>,
    /// Maximum network bandwidth (bytes/sec)
    pub max_network_bps: Option<u64>,
    /// Maximum disk space (bytes)
    pub max_disk_bytes: Option<u64>,
    /// Maximum file descriptors
    pub max_file_descriptors: Option<u64>,
    /// Custom limits
    pub custom_limits: HashMap<String, u64>,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_cpu_percent: Some(80.0),
            max_memory_bytes: Some(1024 * 1024 * 1024), // 1GB
            max_network_bps: Some(100 * 1024 * 1024), // 100MB/s
            max_disk_bytes: Some(10 * 1024 * 1024 * 1024), // 10GB
            max_file_descriptors: Some(1024),
            custom_limits: HashMap::new(),
        }
    }
}

/// Current resource usage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
    /// Current CPU usage (percentage)
    pub cpu_percent: f64,
    /// Current memory usage (bytes)
    pub memory_bytes: u64,
    /// Current network bandwidth (bytes/sec)
    pub network_bps: u64,
    /// Current disk usage (bytes)
    pub disk_bytes: u64,
    /// Current file descriptors
    pub file_descriptors: u64,
    /// Custom usage
    pub custom_usage: HashMap<String, u64>,
}

impl Default for ResourceUsage {
    fn default() -> Self {
        Self {
            cpu_percent: 0.0,
            memory_bytes: 0,
            network_bps: 0,
            disk_bytes: 0,
            file_descriptors: 0,
            custom_usage: HashMap::new(),
        }
    }
}

/// A resource that can be allocated
#[derive(Debug, Clone)]
pub struct Resource {
    pub resource_type: ResourceType,
    pub amount: u64,
    pub allocated: bool,
}

/// Resource manager
pub struct ResourceManager {
    limits: Arc<RwLock<ResourceLimits>>,
    usage: Arc<RwLock<ResourceUsage>>,
    allocations: Arc<RwLock<HashMap<String, Vec<Resource>>>>,
}

impl ResourceManager {
    /// Create a new resource manager
    pub async fn new() -> CoreResult<Self> {
        tracing::info!("Creating resource manager");
        
        Ok(Self {
            limits: Arc::new(RwLock::new(ResourceLimits::default())),
            usage: Arc::new(RwLock::new(ResourceUsage::default())),
            allocations: Arc::new(RwLock::new(HashMap::new())),
        })
    }
    
    /// Get current resource limits
    pub async fn limits(&self) -> ResourceLimits {
        self.limits.read().await.clone()
    }
    
    /// Set resource limits
    pub async fn set_limits(&self, limits: ResourceLimits) -> CoreResult<()> {
        let mut current_limits = self.limits.write().await;
        *current_limits = limits;
        Ok(())
    }
    
    /// Get current resource usage
    pub async fn usage(&self) -> ResourceUsage {
        self.usage.read().await.clone()
    }
    
    /// Update resource usage
    pub async fn update_usage(&self, usage: ResourceUsage) -> CoreResult<()> {
        let mut current_usage = self.usage.write().await;
        *current_usage = usage;
        Ok(())
    }
    
    /// Check if resources are available
    pub async fn check_available(&self, resource_type: &ResourceType, amount: u64) -> CoreResult<bool> {
        let limits = self.limits.read().await;
        let usage = self.usage.read().await;
        
        match resource_type {
            ResourceType::Cpu => {
                if let Some(max) = limits.max_cpu_percent {
                    Ok(usage.cpu_percent + (amount as f64) <= max)
                } else {
                    Ok(true)
                }
            }
            ResourceType::Memory => {
                if let Some(max) = limits.max_memory_bytes {
                    Ok(usage.memory_bytes + amount <= max)
                } else {
                    Ok(true)
                }
            }
            ResourceType::Network => {
                if let Some(max) = limits.max_network_bps {
                    Ok(usage.network_bps + amount <= max)
                } else {
                    Ok(true)
                }
            }
            ResourceType::Disk => {
                if let Some(max) = limits.max_disk_bytes {
                    Ok(usage.disk_bytes + amount <= max)
                } else {
                    Ok(true)
                }
            }
            ResourceType::FileDescriptors => {
                if let Some(max) = limits.max_file_descriptors {
                    Ok(usage.file_descriptors + amount <= max)
                } else {
                    Ok(true)
                }
            }
            ResourceType::Custom(name) => {
                if let Some(max) = limits.custom_limits.get(name) {
                    let current = usage.custom_usage.get(name).unwrap_or(&0);
                    Ok(current + amount <= *max)
                } else {
                    Ok(true)
                }
            }
        }
    }
    
    /// Allocate resources
    pub async fn allocate(&self, owner: &str, resource: Resource) -> CoreResult<()> {
        if !self.check_available(&resource.resource_type, resource.amount).await? {
            return Err(CoreError::resource(format!(
                "Insufficient {:?} resources: requested {}",
                resource.resource_type, resource.amount
            )));
        }
        
        let mut allocations = self.allocations.write().await;
        allocations.entry(owner.to_string()).or_insert_with(Vec::new).push(resource);
        
        Ok(())
    }
    
    /// Release resources
    pub async fn release(&self, owner: &str) -> CoreResult<()> {
        let mut allocations = self.allocations.write().await;
        allocations.remove(owner);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_resource_manager() {
        let manager = ResourceManager::new().await.unwrap();
        let limits = manager.limits().await;
        assert!(limits.max_cpu_percent.is_some());
    }
}
