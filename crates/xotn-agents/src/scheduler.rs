//! LLM Scheduler
//!
//! Schedules and manages LLM requests across multiple agents,
//! optimizing for throughput and latency.

use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use serde::{Deserialize, Serialize};
use crate::error::{AgentError, AgentResult};

/// Scheduler configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerConfig {
    /// Maximum concurrent LLM requests
    pub max_concurrent: usize,
    /// Request timeout (seconds)
    pub timeout_secs: u64,
    /// Enable priority queue
    pub enable_priority: bool,
    /// Rate limit (requests per second)
    pub rate_limit: Option<f64>,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 10,
            timeout_secs: 30,
            enable_priority: true,
            rate_limit: None,
        }
    }
}

/// LLM request priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    /// Low priority
    Low = 0,
    /// Normal priority
    Normal = 1,
    /// High priority
    High = 2,
    /// Critical priority
    Critical = 3,
}

/// LLM request
#[derive(Debug, Clone)]
pub struct LlmRequest {
    /// Request ID
    pub id: String,
    /// Agent ID
    pub agent_id: String,
    /// Prompt
    pub prompt: String,
    /// Priority
    pub priority: Priority,
    /// Response channel
    pub response_tx: mpsc::Sender<AgentResult<String>>,
}

/// LLM Scheduler
pub struct Scheduler {
    config: SchedulerConfig,
    queue: Arc<RwLock<VecDeque<LlmRequest>>>,
    active_requests: Arc<RwLock<usize>>,
    running: Arc<RwLock<bool>>,
}

impl Scheduler {
    /// Create a new scheduler
    pub async fn new() -> AgentResult<Self> {
        tracing::info!("Creating LLM scheduler");
        
        Ok(Self {
            config: SchedulerConfig::default(),
            queue: Arc::new(RwLock::new(VecDeque::new())),
            active_requests: Arc::new(RwLock::new(0)),
            running: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Create a scheduler with custom configuration
    pub async fn with_config(config: SchedulerConfig) -> AgentResult<Self> {
        tracing::info!("Creating LLM scheduler with custom config");
        
        Ok(Self {
            config,
            queue: Arc::new(RwLock::new(VecDeque::new())),
            active_requests: Arc::new(RwLock::new(0)),
            running: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Submit a request to the scheduler
    pub async fn submit(&self, request: LlmRequest) -> AgentResult<()> {
        let mut queue = self.queue.write().await;
        
        if self.config.enable_priority {
            // Insert based on priority
            let pos = queue.iter().position(|r| r.priority < request.priority).unwrap_or(queue.len());
            queue.insert(pos, request);
        } else {
            queue.push_back(request);
        }
        
        Ok(())
    }
    
    /// Process the next request in the queue
    pub async fn process_next(&self) -> AgentResult<Option<LlmRequest>> {
        // Check if we can process more requests
        {
            let active = self.active_requests.read().await;
            if *active >= self.config.max_concurrent {
                return Ok(None);
            }
        }
        
        // Get next request from queue
        let request = {
            let mut queue = self.queue.write().await;
            queue.pop_front()
        };
        
        if let Some(request) = request {
            // Increment active requests
            {
                let mut active = self.active_requests.write().await;
                *active += 1;
            }
            
            Ok(Some(request))
        } else {
            Ok(None)
        }
    }
    
    /// Complete a request
    pub async fn complete(&self) -> AgentResult<()> {
        let mut active = self.active_requests.write().await;
        if *active > 0 {
            *active -= 1;
        }
        Ok(())
    }
    
    /// Get queue length
    pub async fn queue_length(&self) -> usize {
        let queue = self.queue.read().await;
        queue.len()
    }
    
    /// Get active request count
    pub async fn active_count(&self) -> usize {
        let active = self.active_requests.read().await;
        *active
    }
    
    /// Shutdown the scheduler
    pub async fn shutdown(&self) -> AgentResult<()> {
        tracing::info!("Shutting down LLM scheduler");
        let mut running = self.running.write().await;
        *running = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_scheduler_creation() {
        let scheduler = Scheduler::new().await.unwrap();
        assert_eq!(scheduler.queue_length().await, 0);
    }
}
