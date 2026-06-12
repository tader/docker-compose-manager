use anyhow::Result;
use std::path::{Path, PathBuf};

/// Active compose file names, in priority order
const COMPOSE_NAMES: &[&str] = &[
    "compose.yaml",
    "compose.yml",
    "docker-compose.yaml",
    "docker-compose.yml",
];

/// Disabled compose file names (same with .disabled suffix)
const COMPOSE_DISABLED_NAMES: &[&str] = &[
    "compose.yaml.disabled",
    "compose.yml.disabled",
    "docker-compose.yaml.disabled",
    "docker-compose.yml.disabled",
];

/// Override file name
const OVERRIDE_NAME: &str = "compose.override.yaml";

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub dir: PathBuf,
    pub compose_file: PathBuf,
    pub override_file: Option<PathBuf>,
    pub enabled: bool,
}

impl Project {
    pub fn override_file(&self) -> Option<&Path> {
        self.override_file.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum StackStatus {
    NotCreated,
    Running,
    PartiallyRunning { running: usize, total: usize },
    Stopped,
    Disabled,
}

/// Discover all projects under `base_dir`.
/// Returns both enabled and disabled projects.
pub fn discover(base_dir: &Path) -> Result<Vec<Project>> {
    let mut projects = Vec::new();

    let entries = match std::fs::read_dir(base_dir) {
        Ok(e) => e,
        Err(e) => {
            anyhow::bail!("Cannot read base directory {}: {}", base_dir.display(), e);
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };

        // Skip hidden directories
        if name.starts_with('.') {
            continue;
        }

        // Check for active compose file
        if let Some(compose_file) = find_compose_file(&path) {
            let override_file = find_override_file(&path);
            projects.push(Project {
                name,
                dir: path,
                compose_file,
                override_file,
                enabled: true,
            });
            continue;
        }

        // Check for disabled compose file
        if let Some(compose_file) = find_disabled_compose_file(&path) {
            projects.push(Project {
                name,
                dir: path,
                compose_file,
                override_file: None,
                enabled: false,
            });
        }
    }

    projects.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(projects)
}

/// Find the active compose file in a directory (highest-priority wins).
pub fn find_compose_file(dir: &Path) -> Option<PathBuf> {
    for name in COMPOSE_NAMES {
        let path = dir.join(name);
        if path.exists() {
            return Some(path);
        }
    }
    None
}

/// Find the disabled compose file in a directory.
fn find_disabled_compose_file(dir: &Path) -> Option<PathBuf> {
    for name in COMPOSE_DISABLED_NAMES {
        let path = dir.join(name);
        if path.exists() {
            return Some(path);
        }
    }
    None
}

/// Find override file if present.
fn find_override_file(dir: &Path) -> Option<PathBuf> {
    let path = dir.join(OVERRIDE_NAME);
    if path.exists() {
        Some(path)
    } else {
        None
    }
}

/// Find a single project by name, searching base_dir.
pub fn find_project(base_dir: &Path, name: &str) -> Result<Project> {
    let dir = base_dir.join(name);
    if !dir.exists() {
        anyhow::bail!("Project directory not found: {}", dir.display());
    }

    // Active?
    if let Some(compose_file) = find_compose_file(&dir) {
        let override_file = find_override_file(&dir);
        return Ok(Project {
            name: name.to_string(),
            dir,
            compose_file,
            override_file,
            enabled: true,
        });
    }

    // Disabled?
    if let Some(compose_file) = find_disabled_compose_file(&dir) {
        return Ok(Project {
            name: name.to_string(),
            dir,
            compose_file,
            override_file: None,
            enabled: false,
        });
    }

    anyhow::bail!(
        "No compose file found in project directory: {}",
        dir.display()
    );
}

/// Public helper: find override file for a given directory (used by enable command).
pub fn find_override_file_for(dir: &Path) -> Option<PathBuf> {
    let path = dir.join(OVERRIDE_NAME);
    if path.exists() {
        Some(path)
    } else {
        None
    }
}
