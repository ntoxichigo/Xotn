//! Proactive Mode
//!
//! Enables agents to learn from user habits and act autonomously
//! based on learned patterns.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use crate::error::{AgentError, AgentResult};

/// Habit pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitPattern {
    /// Pattern ID
    pub id: String,
    /// Pattern description
    pub description: String,
    /// Trigger conditions
    pub triggers: Vec<Trigger>,
    /// Actions to take
    pub actions: Vec<Action>,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f64,
    /// Number of times observed
    pub observation_count: u32,
}

/// Trigger condition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Trigger {
    /// Time-based trigger
    Time {
        hour: u32,
        minute: u32,
        days: Vec<String>,
    },
    /// Event-based trigger
    Event {
        event_type: String,
        conditions: HashMap<String, String>,
    },
    /// Pattern-based trigger
    Pattern {
        pattern: String,
        threshold: f64,
    },
}

/// Action to take
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    /// Send a message
    SendMessage {
        recipient: String,
        message: String,
    },
    /// Execute a command
    ExecuteCommand {
        command: String,
        args: Vec<String>,
    },
    /// Schedule a task
    ScheduleTask {
        task: String,
        delay_secs: u64,
    },
    /// Custom action
    Custom {
        action_type: String,
        data: serde_json::Value,
    },
}

/// Habit learner
pub struct HabitLearner {
    patterns: Arc<RwLock<Vec<HabitPattern>>>,
    observations: Arc<RwLock<Vec<Observation>>>,
    learning_enabled: Arc<RwLock<bool>>,
}

/// Observation of user behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Action observed
    pub action: String,
    /// Context
    pub context: HashMap<String, String>,
}

impl HabitLearner {
    /// Create a new habit learner
    pub fn new() -> Self {
        Self {
            patterns: Arc::new(RwLock::new(Vec::new())),
            observations: Arc::new(RwLock::new(Vec::new())),
            learning_enabled: Arc::new(RwLock::new(true)),
        }
    }
    
    /// Record an observation
    pub async fn observe(&self, observation: Observation) -> AgentResult<()> {
        let mut observations = self.observations.write().await;
        observations.push(observation);
        
        // Trigger learning if enabled
        let learning_enabled = self.learning_enabled.read().await;
        if *learning_enabled {
            self.learn().await?;
        }
        
        Ok(())
    }
    
    /// Learn from observations
    async fn learn(&self) -> AgentResult<()> {
        let observations = self.observations.read().await;
        
        // Simple pattern detection: look for repeated actions at similar times
        let mut action_times: HashMap<String, Vec<u32>> = HashMap::new();
        
        for obs in observations.iter() {
            let hour = obs.timestamp.hour();
            action_times.entry(obs.action.clone()).or_insert_with(Vec::new).push(hour);
        }
        
        // Create patterns for actions that occur frequently
        let mut patterns = self.patterns.write().await;
        for (action, times) in action_times {
            if times.len() >= 3 {
                // Calculate average hour
                let avg_hour = times.iter().sum::<u32>() / times.len() as u32;
                
                let pattern = HabitPattern {
                    id: uuid::Uuid::new_v4().to_string(),
                    description: format!("User typically {} around {}:00", action, avg_hour),
                    triggers: vec![Trigger::Time {
                        hour: avg_hour,
                        minute: 0,
                        days: vec!["Monday".to_string(), "Tuesday".to_string(), "Wednesday".to_string(), "Thursday".to_string(), "Friday".to_string()],
                    }],
                    actions: vec![Action::SendMessage {
                        recipient: "user".to_string(),
                        message: format!("I noticed you usually {} around this time. Would you like me to help?", action),
                    }],
                    confidence: 0.7,
                    observation_count: times.len() as u32,
                };
                
                patterns.push(pattern);
            }
        }
        
        Ok(())
    }
    
    /// Get all learned patterns
    pub async fn patterns(&self) -> Vec<HabitPattern> {
        let patterns = self.patterns.read().await;
        patterns.clone()
    }
    
    /// Get patterns with confidence above threshold
    pub async fn patterns_above_confidence(&self, threshold: f64) -> Vec<HabitPattern> {
        let patterns = self.patterns.read().await;
        patterns.iter().filter(|p| p.confidence >= threshold).cloned().collect()
    }
    
    /// Enable/disable learning
    pub async fn set_learning_enabled(&self, enabled: bool) {
        let mut learning_enabled = self.learning_enabled.write().await;
        *learning_enabled = enabled;
    }
    
    /// Clear all patterns
    pub async fn clear_patterns(&self) {
        let mut patterns = self.patterns.write().await;
        patterns.clear();
    }
}

/// Proactive mode
pub struct ProactiveMode {
    habit_learner: HabitLearner,
    enabled: Arc<RwLock<bool>>,
}

impl ProactiveMode {
    /// Create a new proactive mode
    pub fn new() -> Self {
        Self {
            habit_learner: HabitLearner::new(),
            enabled: Arc::new(RwLock::new(false)),
        }
    }
    
    /// Enable proactive mode
    pub async fn enable(&self) {
        let mut enabled = self.enabled.write().await;
        *enabled = true;
    }
    
    /// Disable proactive mode
    pub async fn disable(&self) {
        let mut enabled = self.enabled.write().await;
        *enabled = false;
    }
    
    /// Check if proactive mode is enabled
    pub async fn is_enabled(&self) -> bool {
        let enabled = self.enabled.read().await;
        *enabled
    }
    
    /// Get habit learner
    pub fn habit_learner(&self) -> &HabitLearner {
        &self.habit_learner
    }
    
    /// Check for proactive actions
    pub async fn check_proactive_actions(&self) -> AgentResult<Vec<Action>> {
        let enabled = self.enabled.read().await;
        if !*enabled {
            return Ok(Vec::new());
        }
        
        let patterns = self.habit_learner.patterns_above_confidence(0.6).await;
        let mut actions = Vec::new();
        
        for pattern in patterns {
            // Check if triggers are met
            for trigger in &pattern.triggers {
                if self.check_trigger(trigger).await {
                    actions.extend(pattern.actions.clone());
                }
            }
        }
        
        Ok(actions)
    }
    
    /// Check if a trigger is met
    async fn check_trigger(&self, trigger: &Trigger) -> bool {
        match trigger {
            Trigger::Time { hour, minute, days } => {
                let now = chrono::Utc::now();
                let current_hour = now.hour();
                let current_minute = now.minute();
                let current_day = now.format("%A").to_string();
                
                current_hour == *hour && current_minute == *minute && days.contains(&current_day)
            }
            Trigger::Event { .. } => {
                // Event-based triggers would need integration with event system
                false
            }
            Trigger::Pattern { .. } => {
                // Pattern-based triggers would need more sophisticated analysis
                false
            }
        }
    }
}

impl Default for ProactiveMode {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_habit_learner() {
        let learner = HabitLearner::new();
        assert_eq!(learner.patterns().await.len(), 0);
    }

    #[tokio::test]
    async fn test_proactive_mode() {
        let proactive = ProactiveMode::new();
        assert!(!proactive.is_enabled().await);
        proactive.enable().await;
        assert!(proactive.is_enabled().await);
    }
}
