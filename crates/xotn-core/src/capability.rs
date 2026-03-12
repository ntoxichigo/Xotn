//! Capability-based Security Model
//!
//! Implements capability-based access control for Xotn, ensuring
//! that components can only access resources they have been granted.

use std::collections::HashSet;
use serde::{Deserialize, Serialize};

/// A capability represents a permission to perform an action
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    /// Access to filesystem
    FileSystem(FileSystemCapability),
    /// Access to network
    Network(NetworkCapability),
    /// Access to system resources
    System(SystemCapability),
    /// Access to agent capabilities
    Agent(AgentCapability),
    /// Custom capability
    Custom(String),
}

/// Filesystem capabilities
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileSystemCapability {
    /// Read files
    Read,
    /// Write files
    Write,
    /// Execute files
    Execute,
    /// List directory contents
    List,
}

/// Network capabilities
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NetworkCapability {
    /// Make HTTP requests
    Http,
    /// Connect to WebSocket
    WebSocket,
    /// Listen on a port
    Listen,
    /// Access local network
    LocalNetwork,
}

/// System capabilities
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SystemCapability {
    /// Access environment variables
    Environment,
    /// Execute shell commands
    Shell,
    /// Access system information
    SystemInfo,
    /// Manage processes
    ProcessManagement,
}

/// Agent capabilities
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AgentCapability {
    /// Spawn new agents
    Spawn,
    /// Communicate with other agents
    Communicate,
    /// Access agent memory
    Memory,
    /// Modify agent behavior
    Modify,
}

/// A set of capabilities
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CapabilitySet {
    capabilities: HashSet<Capability>,
}

impl CapabilitySet {
    /// Create a new empty capability set
    pub fn new() -> Self {
        Self {
            capabilities: HashSet::new(),
        }
    }
    
    /// Grant a capability
    pub fn grant(&mut self, capability: Capability) {
        self.capabilities.insert(capability);
    }
    
    /// Revoke a capability
    pub fn revoke(&mut self, capability: &Capability) {
        self.capabilities.remove(capability);
    }
    
    /// Check if a capability is granted
    pub fn has(&self, capability: &Capability) -> bool {
        self.capabilities.contains(capability)
    }
    
    /// Check if all capabilities are granted
    pub fn has_all(&self, capabilities: &[Capability]) -> bool {
        capabilities.iter().all(|c| self.has(c))
    }
    
    /// Check if any capability is granted
    pub fn has_any(&self, capabilities: &[Capability]) -> bool {
        capabilities.iter().any(|c| self.has(c))
    }
    
    /// Get all capabilities
    pub fn all(&self) -> &HashSet<Capability> {
        &self.capabilities
    }
    
    /// Create a default capability set with basic permissions
    pub fn default_basic() -> Self {
        let mut set = Self::new();
        set.grant(Capability::FileSystem(FileSystemCapability::Read));
        set.grant(Capability::FileSystem(FileSystemCapability::List));
        set.grant(Capability::Network(NetworkCapability::Http));
        set
    }
    
    /// Create a full capability set (for trusted components)
    pub fn default_full() -> Self {
        let mut set = Self::new();
        // Grant all filesystem capabilities
        set.grant(Capability::FileSystem(FileSystemCapability::Read));
        set.grant(Capability::FileSystem(FileSystemCapability::Write));
        set.grant(Capability::FileSystem(FileSystemCapability::Execute));
        set.grant(Capability::FileSystem(FileSystemCapability::List));
        
        // Grant all network capabilities
        set.grant(Capability::Network(NetworkCapability::Http));
        set.grant(Capability::Network(NetworkCapability::WebSocket));
        set.grant(Capability::Network(NetworkCapability::Listen));
        set.grant(Capability::Network(NetworkCapability::LocalNetwork));
        
        // Grant all system capabilities
        set.grant(Capability::System(SystemCapability::Environment));
        set.grant(Capability::System(SystemCapability::Shell));
        set.grant(Capability::System(SystemCapability::SystemInfo));
        set.grant(Capability::System(SystemCapability::ProcessManagement));
        
        // Grant all agent capabilities
        set.grant(Capability::Agent(AgentCapability::Spawn));
        set.grant(Capability::Agent(AgentCapability::Communicate));
        set.grant(Capability::Agent(AgentCapability::Memory));
        set.grant(Capability::Agent(AgentCapability::Modify));
        
        set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capability_set() {
        let mut set = CapabilitySet::new();
        let cap = Capability::FileSystem(FileSystemCapability::Read);
        
        assert!(!set.has(&cap));
        set.grant(cap.clone());
        assert!(set.has(&cap));
        set.revoke(&cap);
        assert!(!set.has(&cap));
    }

    #[test]
    fn test_default_basic() {
        let set = CapabilitySet::default_basic();
        assert!(set.has(&Capability::FileSystem(FileSystemCapability::Read)));
        assert!(!set.has(&Capability::FileSystem(FileSystemCapability::Write)));
    }
}
