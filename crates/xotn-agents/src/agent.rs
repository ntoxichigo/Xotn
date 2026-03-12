//! Agent Implementation
//!
//! Core agent implementation with LLM integration, state management,
//! and tool execution capabilities.

use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use xotn_core::actor::{Actor, ActorId, ActorMessage, ActorResponse};
use xotn_core::error::CoreResult;
use crate::error::{AgentError, AgentResult};

/// Agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Agent name
    pub name: String,
    /// Agent description
    pub description: String,
    /// LLM model to use
    pub model: String,
    /// System prompt
    pub system_prompt: String,
    /// Maximum tokens per response
    pub max_tokens: u32,
    /// Temperature for LLM
    pub temperature: f32,
    /// Enable proactive mode
    pub proactive_mode: bool,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            name: "Xotn Agent".to_string(),
            description: "A helpful AI assistant".to_string(),
            model: "gpt-4".to_string(),
            system_prompt: "You are a helpful AI assistant.".to_string(),
            max_tokens: 4096,
            temperature: 0.7,
            proactive_mode: false,
        }
    }
}

/// Agent state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentState {
    /// Agent is idle
    Idle,
    /// Agent is processing
    Processing,
    /// Agent is waiting for input
    Waiting,
    /// Agent has encountered an error
    Error(String),
}

/// Core agent implementation
pub struct Agent {
    id: ActorId,
    config: AgentConfig,
    state: Arc<RwLock<AgentState>>,
    memory: Arc<RwLock<Vec<String>>>,
}

impl Agent {
    /// Create a new agent
    pub fn new(config: AgentConfig) -> Self {
        Self {
            id: Uuid::new_v4(),
            config,
            state: Arc::new(RwLock::new(AgentState::Idle)),
            memory: Arc::new(RwLock::new(Vec::new())),
        }
    }
    
    /// Get agent ID
    pub fn id(&self) -> ActorId {
        self.id
    }
    
    /// Get agent configuration
    pub fn config(&self) -> &AgentConfig {
        &self.config
    }
    
    /// Get current state
    pub async fn state(&self) -> AgentState {
        self.state.read().await.clone()
    }
    
    /// Process a message
    pub async fn process(&self, message: String) -> AgentResult<String> {
        // Update state to processing
        {
            let mut state = self.state.write().await;
            *state = AgentState::Processing;
        }
        
        // Add to memory
        {
            let mut memory = self.memory.write().await;
            memory.push(message.clone());
        }
        
        // Simulate LLM processing
        // In a real implementation, this would call the LLM API
        let response = format!("Processed: {}", message);
        
        // Update state back to idle
        {
            let mut state = self.state.write().await;
            *state = AgentState::Idle;
        }
        
        Ok(response)
    }
    
    /// Get memory
    pub async fn memory(&self) -> Vec<String> {
        self.memory.read().await.clone()
    }
    
    /// Clear memory
    pub async fn clear_memory(&self) {
        let mut memory = self.memory.write().await;
        memory.clear();
    }
}

#[async_trait::async_trait]
impl Actor for Agent {
    async fn handle_message(&mut self, message: ActorMessage) -> CoreResult<Option<ActorResponse>> {
        match message {
            ActorMessage::Custom(msg_type, payload) => {
                if msg_type == "process" {
                    if let Some(text) = payload.as_str() {
                        let response = self.process(text.to_string()).await.map_err(|e| {
                            xotn_core::error::CoreError::actor(format!("Agent processing failed: {}", e))
                        })?;
                        
                        Ok(Some(ActorResponse {
                            success: true,
                            data: Some(serde_json::json!({"response": response})),
                            error: None,
                        }))
                    } else {
                        Ok(Some(ActorResponse {
                            success: false,
                            data: None,
                            error: Some("Invalid payload".to_string()),
                        }))
                    }
                } else {
                    Ok(None)
                }
            }
            _ => Ok(None),
        }
    }
    
    fn id(&self) -> ActorId {
        self.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_agent_creation() {
        let config = AgentConfig::default();
        let agent = Agent::new(config);
        assert_eq!(agent.state().await, AgentState::Idle);
    }

    #[tokio::test]
    async fn test_agent_process() {
        let config = AgentConfig::default();
        let agent = Agent::new(config);
        let response = agent.process("Hello".to_string()).await.unwrap();
        assert!(response.contains("Processed: Hello"));
    }
}
