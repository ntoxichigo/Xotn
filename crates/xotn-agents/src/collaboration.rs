//! Agent Collaboration Protocols
//!
//! Defines protocols for agents to communicate and collaborate
//! on complex tasks.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::error::{AgentError, AgentResult};

/// Message types for agent collaboration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    /// Request for help
    Request,
    /// Response to a request
    Response,
    /// Broadcast to all agents
    Broadcast,
    /// Task delegation
    Delegate,
    /// Status update
    Status,
    /// Custom message
    Custom(String),
}

/// Collaboration message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Message ID
    pub id: String,
    /// Sender agent ID
    pub sender: String,
    /// Recipient agent ID (None for broadcast)
    pub recipient: Option<String>,
    /// Message type
    pub message_type: MessageType,
    /// Message payload
    pub payload: serde_json::Value,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Collaboration protocol
pub struct CollaborationProtocol {
    agents: Arc<RwLock<HashMap<String, mpsc::Sender<Message>>>>,
    message_history: Arc<RwLock<Vec<Message>>>,
}

impl CollaborationProtocol {
    /// Create a new collaboration protocol
    pub fn new() -> Self {
        Self {
            agents: Arc::new(RwLock::new(HashMap::new())),
            message_history: Arc::new(RwLock::new(Vec::new())),
        }
    }
    
    /// Register an agent for collaboration
    pub async fn register_agent(&self, agent_id: String, sender: mpsc::Sender<Message>) -> AgentResult<()> {
        let mut agents = self.agents.write().await;
        agents.insert(agent_id, sender);
        Ok(())
    }
    
    /// Unregister an agent
    pub async fn unregister_agent(&self, agent_id: &str) -> AgentResult<()> {
        let mut agents = self.agents.write().await;
        agents.remove(agent_id);
        Ok(())
    }
    
    /// Send a message to a specific agent
    pub async fn send(&self, message: Message) -> AgentResult<()> {
        // Store in history
        {
            let mut history = self.message_history.write().await;
            history.push(message.clone());
        }
        
        // Send to recipient
        if let Some(recipient) = &message.recipient {
            let agents = self.agents.read().await;
            if let Some(sender) = agents.get(recipient) {
                sender.send(message).await.map_err(|e| {
                    AgentError::collaboration(format!("Failed to send message: {}", e))
                })?;
            } else {
                return Err(AgentError::not_found(format!("Agent not found: {}", recipient)));
            }
        }
        
        Ok(())
    }
    
    /// Broadcast a message to all agents
    pub async fn broadcast(&self, message: Message) -> AgentResult<()> {
        // Store in history
        {
            let mut history = self.message_history.write().await;
            history.push(message.clone());
        }
        
        // Send to all agents
        let agents = self.agents.read().await;
        for sender in agents.values() {
            let _ = sender.send(message.clone()).await;
        }
        
        Ok(())
    }
    
    /// Get message history
    pub async fn history(&self) -> Vec<Message> {
        let history = self.message_history.read().await;
        history.clone()
    }
    
    /// Get registered agent count
    pub async fn agent_count(&self) -> usize {
        let agents = self.agents.read().await;
        agents.len()
    }
}

impl Default for CollaborationProtocol {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_collaboration_protocol() {
        let protocol = CollaborationProtocol::new();
        assert_eq!(protocol.agent_count().await, 0);
    }
}
