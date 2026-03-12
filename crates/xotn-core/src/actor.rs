//! Actor Model Implementation
//!
//! Provides the actor model for Xotn, enabling concurrent, isolated
//! execution of agents and system components.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;
use crate::error::{CoreError, CoreResult};

/// Unique identifier for an actor
pub type ActorId = Uuid;

/// Reference to an actor
pub struct ActorRef {
    id: ActorId,
    sender: mpsc::Sender<ActorMessage>,
}

impl ActorRef {
    /// Send a message to the actor
    pub async fn send(&self, message: ActorMessage) -> CoreResult<()> {
        self.sender.send(message).await.map_err(|e| {
            CoreError::ActorError(format!("Failed to send message: {}", e))
        })
    }
    
    /// Get the actor ID
    pub fn id(&self) -> ActorId {
        self.id
    }
}

/// Messages that can be sent to actors
#[derive(Debug, Clone)]
pub enum ActorMessage {
    /// Start the actor
    Start,
    /// Stop the actor
    Stop,
    /// Custom message with payload
    Custom(String, serde_json::Value),
    /// Request-response pattern
    Request(String, serde_json::Value, mpsc::Sender<ActorResponse>),
}

/// Response from an actor
#[derive(Debug, Clone)]
pub struct ActorResponse {
    pub success: bool,
    pub data: Option<serde_json::Value>,
    pub error: Option<String>,
}

/// Trait for implementing actors
#[async_trait::async_trait]
pub trait Actor: Send + Sync {
    /// Called when the actor starts
    async fn on_start(&mut self) -> CoreResult<()> {
        Ok(())
    }
    
    /// Called when the actor stops
    async fn on_stop(&mut self) -> CoreResult<()> {
        Ok(())
    }
    
    /// Handle an incoming message
    async fn handle_message(&mut self, message: ActorMessage) -> CoreResult<Option<ActorResponse>>;
    
    /// Get the actor's ID
    fn id(&self) -> ActorId;
}

/// The actor system manages all actors
pub struct ActorSystem {
    actors: Arc<RwLock<HashMap<ActorId, ActorRef>>>,
    running: Arc<RwLock<bool>>,
}

impl ActorSystem {
    /// Create a new actor system
    pub async fn new() -> CoreResult<Self> {
        tracing::info!("Creating new actor system");
        
        Ok(Self {
            actors: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Spawn a new actor
    pub async fn spawn<A: Actor + 'static>(&self, mut actor: A) -> CoreResult<ActorRef> {
        let id = actor.id();
        let (tx, mut rx) = mpsc::channel(100);
        
        let actor_ref = ActorRef {
            id,
            sender: tx,
        };
        
        // Store the actor reference
        {
            let mut actors = self.actors.write().await;
            actors.insert(id, actor_ref.clone());
        }
        
        // Spawn the actor task
        tokio::spawn(async move {
            // Start the actor
            if let Err(e) = actor.on_start().await {
                tracing::error!("Actor {} failed to start: {}", id, e);
                return;
            }
            
            // Process messages
            while let Some(message) = rx.recv().await {
                match message {
                    ActorMessage::Stop => {
                        if let Err(e) = actor.on_stop().await {
                            tracing::error!("Actor {} failed to stop: {}", id, e);
                        }
                        break;
                    }
                    _ => {
                        if let Err(e) = actor.handle_message(message).await {
                            tracing::error!("Actor {} failed to handle message: {}", id, e);
                        }
                    }
                }
            }
        });
        
        Ok(actor_ref)
    }
    
    /// Get an actor by ID
    pub async fn get(&self, id: ActorId) -> Option<ActorRef> {
        let actors = self.actors.read().await;
        actors.get(&id).cloned()
    }
    
    /// Stop all actors
    pub async fn shutdown(&self) -> CoreResult<()> {
        tracing::info!("Shutting down actor system");
        
        let mut running = self.running.write().await;
        *running = false;
        
        // Stop all actors
        let actors = self.actors.read().await;
        for actor_ref in actors.values() {
            let _ = actor_ref.send(ActorMessage::Stop).await;
        }
        
        Ok(())
    }
}

impl Clone for ActorRef {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            sender: self.sender.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestActor {
        id: ActorId,
    }

    #[async_trait::async_trait]
    impl Actor for TestActor {
        async fn handle_message(&mut self, message: ActorMessage) -> CoreResult<Option<ActorResponse>> {
            match message {
                ActorMessage::Custom(_, _) => {
                    Ok(Some(ActorResponse {
                        success: true,
                        data: Some(serde_json::json!({"status": "ok"})),
                        error: None,
                    }))
                }
                _ => Ok(None),
            }
        }
        
        fn id(&self) -> ActorId {
            self.id
        }
    }

    #[tokio::test]
    async fn test_actor_system() {
        let system = ActorSystem::new().await.unwrap();
        let actor = TestActor { id: Uuid::new_v4() };
        let actor_ref = system.spawn(actor).await.unwrap();
        
        assert!(system.get(actor_ref.id()).await.is_some());
    }
}
