//! SigmaOS build-manager — build system management.
//!
//! Manages build systems (make, cmake, meson, cargo, etc.), build profiles,
//! parallel job configuration, and build history with JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Build profile not found: {0}")]
    ProfileNotFound(String),
}

/// Build system type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BuildSystem {
    Make,
    CMake,
    Meson,
    Cargo,
    Gradle,
    Maven,
    Autotools,
    Ninja,
    Other,
}

/// Build profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildProfile {
    /// Profile ID.
    pub id: String,
    /// Profile name.
    pub name: String,
    /// Build type (debug/release/relwithdebinfo).
    pub build_type: String,
    /// Optimization level.
    pub optimization: String,
    /// Debug symbols.
    pub debug_symbols: bool,
    /// Parallel jobs.
    pub parallel_jobs: u32,
    /// Additional flags.
    pub flags: Vec<String>,
}

/// Build history entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildEntry {
    /// Entry ID.
    pub id: String,
    /// Project path.
    pub project_path: PathBuf,
    /// Build system.
    pub build_system: BuildSystem,
    /// Profile used.
    pub profile_id: String,
    /// Start time.
    pub started_at: DateTime<Utc>,
    /// End time.
    pub completed_at: Option<DateTime<Utc>>,
    /// Success.
    pub success: bool,
    /// Error message.
    pub error: Option<String>,
}

/// Build manager state.
pub struct BuildManager {
    /// Build profiles.
    pub profiles: HashMap<String, BuildProfile>,
    /// Default profile ID.
    pub default_profile: Option<String>,
    /// Build history.
    pub history: Vec<BuildEntry>,
    /// Default parallel jobs.
    pub default_parallel_jobs: u32,
    /// State file path.
    pub state_path: PathBuf,
}

impl BuildManager {
    pub fn new(state_path: PathBuf) -> Result<Self, BuildError> {
        let mut profiles = HashMap::new();
        let mut default_profile = None;
        let mut history = Vec::new();
        let mut default_parallel_jobs = 4;

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                profiles: Vec<BuildProfile>,
                default_profile: Option<String>,
                history: Vec<BuildEntry>,
                default_parallel_jobs: u32,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for pr in p.profiles {
                    profiles.insert(pr.id.clone(), pr);
                }
                default_profile = p.default_profile;
                history = p.history;
                default_parallel_jobs = p.default_parallel_jobs;
            }
        }

        Ok(Self {
            profiles,
            default_profile,
            history,
            default_parallel_jobs,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), BuildError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            profiles: Vec<&'a BuildProfile>,
            default_profile: &'a Option<String>,
            history: &'a [BuildEntry],
            default_parallel_jobs: u32,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            profiles: self.profiles.values().collect(),
            default_profile: &self.default_profile,
            history: &self.history,
            default_parallel_jobs: self.default_parallel_jobs,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_profile(&mut self, profile: BuildProfile) {
        self.profiles.insert(profile.id.clone(), profile);
    }

    pub fn remove_profile(&mut self, id: &str) -> Result<(), BuildError> {
        self.profiles
            .remove(id)
            .ok_or_else(|| BuildError::ProfileNotFound(id.to_string()))?;
        if self.default_profile.as_ref() == Some(&id.to_string()) {
            self.default_profile = None;
        }
        Ok(())
    }

    pub fn set_default_profile(&mut self, id: &str) -> Result<(), BuildError> {
        if !self.profiles.contains_key(id) {
            return Err(BuildError::ProfileNotFound(id.to_string()));
        }
        self.default_profile = Some(id.to_string());
        Ok(())
    }

    pub fn record_build(&mut self, entry: BuildEntry) {
        self.history.push(entry);
    }

    pub fn get_profile(&self, id: &str) -> Option<&BuildProfile> {
        self.profiles.get(id)
    }

    pub fn successful_builds(&self) -> usize {
        self.history.iter().filter(|e| e.success).count()
    }

    pub fn failed_builds(&self) -> usize {
        self.history.iter().filter(|e| !e.success).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("build-manager.json");
        let mgr = BuildManager::new(path).unwrap();
        assert_eq!(mgr.profiles.len(), 0);
    }

    #[test]
    fn test_add_profile() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("build-manager.json");
        let mut mgr = BuildManager::new(path).unwrap();
        let profile = BuildProfile {
            id: "release".to_string(),
            name: "Release".to_string(),
            build_type: "release".to_string(),
            optimization: "3".to_string(),
            debug_symbols: false,
            parallel_jobs: 4,
            flags: vec![],
        };
        mgr.add_profile(profile);
        assert_eq!(mgr.profiles.len(), 1);
    }

    #[test]
    fn test_set_default() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("build-manager.json");
        let mut mgr = BuildManager::new(path).unwrap();
        mgr.add_profile(BuildProfile {
            id: "release".to_string(),
            name: "Release".to_string(),
            build_type: "release".to_string(),
            optimization: "3".to_string(),
            debug_symbols: false,
            parallel_jobs: 4,
            flags: vec![],
        });
        mgr.set_default_profile("release").unwrap();
        assert_eq!(mgr.default_profile, Some("release".to_string()));
    }

    #[test]
    fn test_record_build() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("build-manager.json");
        let mut mgr = BuildManager::new(path).unwrap();
        mgr.record_build(BuildEntry {
            id: "build1".to_string(),
            project_path: PathBuf::from("/project"),
            build_system: BuildSystem::Cargo,
            profile_id: "release".to_string(),
            started_at: Utc::now(),
            completed_at: Some(Utc::now()),
            success: true,
            error: None,
        });
        assert_eq!(mgr.history.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("build-manager.json");
        let mut mgr = BuildManager::new(path.clone()).unwrap();
        mgr.add_profile(BuildProfile {
            id: "release".to_string(),
            name: "Release".to_string(),
            build_type: "release".to_string(),
            optimization: "3".to_string(),
            debug_symbols: false,
            parallel_jobs: 4,
            flags: vec![],
        });
        mgr.save().unwrap();
        let loaded = BuildManager::new(path).unwrap();
        assert_eq!(loaded.profiles.len(), 1);
    }
}
