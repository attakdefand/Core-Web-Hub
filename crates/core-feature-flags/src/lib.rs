//! Core Feature Flags
//!
//! This crate provides functionality for managing feature flags in the core-web application.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::fs;

/// Feature flag definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub rollout_percentage: u8, // 0-100
    pub tags: Vec<String>,
}

/// Feature flag store
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlagStore {
    pub flags: HashMap<String, FeatureFlag>,
}

impl FeatureFlagStore {
    /// Create a new empty feature flag store
    pub fn new() -> Self {
        Self {
            flags: HashMap::new(),
        }
    }
    
    /// Add a feature flag
    pub fn add_flag(&mut self, flag: FeatureFlag) {
        self.flags.insert(flag.name.clone(), flag);
    }
    
    /// Remove a feature flag
    pub fn remove_flag(&mut self, name: &str) -> Option<FeatureFlag> {
        self.flags.remove(name)
    }
    
    /// Get a feature flag by name
    pub fn get_flag(&self, name: &str) -> Option<&FeatureFlag> {
        self.flags.get(name)
    }
    
    /// Check if a feature flag is enabled
    pub fn is_enabled(&self, name: &str) -> bool {
        self.flags.get(name).map(|f| f.enabled).unwrap_or(false)
    }
    
    /// Enable a feature flag
    pub fn enable_flag(&mut self, name: &str) -> Result<()> {
        if let Some(flag) = self.flags.get_mut(name) {
            flag.enabled = true;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Feature flag not found: {}", name))
        }
    }
    
    /// Disable a feature flag
    pub fn disable_flag(&mut self, name: &str) -> Result<()> {
        if let Some(flag) = self.flags.get_mut(name) {
            flag.enabled = false;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Feature flag not found: {}", name))
        }
    }
    
    /// List all feature flags
    pub fn list_flags(&self) -> Vec<&FeatureFlag> {
        self.flags.values().collect()
    }
    
    /// Save feature flags to a file
    pub async fn save_to_file(&self, path: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json).await?;
        Ok(())
    }
    
    /// Load feature flags from a file
    pub async fn load_from_file(path: &str) -> Result<Self> {
        let json = fs::read_to_string(path).await?;
        let store = serde_json::from_str(&json)?;
        Ok(store)
    }
}

impl Default for FeatureFlagStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Feature flag manager
pub struct FeatureFlagManager {
    store: FeatureFlagStore,
}

impl FeatureFlagManager {
    /// Create a new feature flag manager
    pub fn new() -> Self {
        Self {
            store: FeatureFlagStore::new(),
        }
    }
    
    /// Create a feature flag manager with an existing store
    pub fn with_store(store: FeatureFlagStore) -> Self {
        Self { store }
    }
    
    /// Add a feature flag
    pub fn add_flag(&mut self, flag: FeatureFlag) {
        self.store.add_flag(flag);
    }
    
    /// Remove a feature flag
    pub fn remove_flag(&mut self, name: &str) -> Option<FeatureFlag> {
        self.store.remove_flag(name)
    }
    
    /// Check if a feature flag is enabled
    pub fn is_enabled(&self, name: &str) -> bool {
        self.store.is_enabled(name)
    }
    
    /// Enable a feature flag
    pub fn enable_flag(&mut self, name: &str) -> Result<()> {
        self.store.enable_flag(name)
    }
    
    /// Disable a feature flag
    pub fn disable_flag(&mut self, name: &str) -> Result<()> {
        self.store.disable_flag(name)
    }
    
    /// List all feature flags
    pub fn list_flags(&self) -> Vec<&FeatureFlag> {
        self.store.list_flags()
    }
    
    /// Save feature flags to a file
    pub async fn save_to_file(&self, path: &str) -> Result<()> {
        self.store.save_to_file(path).await
    }
    
    /// Load feature flags from a file
    pub async fn load_from_file(path: &str) -> Result<Self> {
        let store = FeatureFlagStore::load_from_file(path).await?;
        Ok(Self { store })
    }
}

impl Default for FeatureFlagManager {
    fn default() -> Self {
        Self::new()
    }
}