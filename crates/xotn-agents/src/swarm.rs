//! Multi-Agent Swarm
//!
//! Manages multiple agents working together in a swarm architecture,
//! enabling parallel task execution and collaboration.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::agent::{Agent, AgentConfig};
use crate::error::{AgentError, AgentResult};

/// Swarm configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmConfig {
    /// Maximum number of agents
    pub max_agents: usize,
    /// Enable agent collaboration
    pub enable_collaboration: bool,
    /// Enable proactive mode
    pub enable_proactive: bool,
    /// Default agent configuration
    pub default_agent_config: AgentConfig,
}

impl Default for SwarmConfig {
    fn default() -> Self {
        Self {
            max_agents: 100,
            enable_collaboration: true,
            enable_proactive: false,
            default_agent_config: AgentConfig::default(),
        }
    }
}

/// Multi-agent swarm
pub struct Swarm {
    config: SwarmConfig,
    agents: Arc<RwLock<HashMap<Uuid, Agent>>>,
    running: Arc<RwLock<bool>>,
}

impl Swarm {
    /// Create a new swarm
    pub async fn new() -> AgentResult<Self> {
        tracing::info!("Creating new agent swarm");
        
        Ok(Self {
            config: SwarmConfig::default(),
            agents: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Create a swarm with custom configuration
    pub async fn with_config(config: SwarmConfig) -> AgentResult<Self> {
        tracing::info!("Creating new agent swarm with custom config");
        
        Ok(Self {
            config,
            agents: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Spawn a new agent
    pub async fn spawn(&self, config: Option<AgentConfig>) -> AgentResult<Uuid> {
        let agent_config = config.unwrap_or_else(|| self.config.default_agent_config.clone());
        
        // Check if we've reached the maximum number of agents
        {
            let agents = self.agents.read().await;
            if agents.len() >= self.config.max_agents {
                return Err(AgentError::swarm(format!(
                    "Maximum number of agents reached: {}",
                    self.config.max_agents
                )));
            }
        }
        
        let agent = Agent::new(agent_config);
        let agent_id = agent.id();
        
        {
            let mut agents = self.agents.write().await;
            agents.insert(agent_id, agent);
        }
        
        tracing::info!("Spawned agent: {}", agent_id);
        Ok(agent_id)
    }
    
    /// Get an agent by ID
    pub async fn get(&self, id: Uuid) -> Option<Agent> {
        let agents = self.agents.read().await;
        agents.get(&id).cloned()
    }
    
    /// Get the number of agents
    pub async fn agent_count(&self) -> usize {
        let agents = self.agents.read().await;
        agents.len()
    }
    
    /// Remove an agent
    pub async fn remove(&self, id: Uuid) -> AgentResult<()> {
        let mut agents = self.agents.write().await;
        agents.remove(&id).ok_or_else(|| AgentError::not_found(format!("Agent not found: {}", id)))?;
        Ok(())
    }
    
    /// List all agent IDs
    pub async fn list_agents(&self) -> Vec<Uuid> {
        let agents = self.agents.read().await;
        agents.keys().copied().collect()
    }
    
    /// Broadcast a message to all agents
    pub async fn broadcast(&self, message: String) -> AgentResult<Vec<String>> {
        let agents = self.agents.read().await;
        let mut responses = Vec::new();
        
        for agent in agents.values() {
            let response = agent.process(message.clone()).await?;
            responses.push(response);
        }
        
        Ok(responses)
    }
    
    /// Shutdown the swarm
    pub async fn shutdown(&self) -> AgentResult<()> {
        tracing::info!("Shutting down agent swarm");
        let mut running = self.running.write().await;
        *running = false;
        Ok(())
    }
}

impl Clone for Swarm {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            agents: self.agents.clone(),
            running: self.running.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_swarm_creation() {
        let swarm = Swarm::new().await.unwrap();
        assert_eq!(swarm.agent_count().await, 0);
    }

    #[tokio::test]
    async fn test_swarm_spawn() {
        let swarm = Swarm::new().await.unwrap();
        let agent_id = swarm.spawn(None).await.unwrap();
        assert_eq!(swarm.agent_count().await, 1);
        assert!(swarm.get(agent_id).await.is_some());
    }
}
