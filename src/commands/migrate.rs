use anyhow::Result;

use crate::config::Config;
use crate::project;

/// Legacy compose file names that should be migrated.
const LEGACY_NAMES: &[&str] = &[
    "docker-compose.yml",
    "docker-compose.yaml",
];

pub async fn run(config: &Config, service: &str) -> Result<()> {
    let project_dir = config.base_dir.join(service);
    if !project_dir.exists() {
        anyhow::bail!("Project directory not found: {}", project_dir.display());
    }

    // Check if compose.yaml already exists
    let target = project_dir.join("compose.yaml");
    if target.exists() {
        println!("'compose.yaml' already exists in '{}', nothing to migrate.", service);
        return Ok(());
    }

    // Find a legacy file
    let legacy = LEGACY_NAMES
        .iter()
        .map(|n| project_dir.join(n))
        .find(|p| p.exists());

    match legacy {
        Some(src) => {
            std::fs::rename(&src, &target).map_err(|e| {
                anyhow::anyhow!(
                    "Failed to rename {} → {}: {}",
                    src.display(),
                    target.display(),
                    e
                )
            })?;
            println!(
                "✅ Migrated: {} → compose.yaml",
                src.file_name().unwrap().to_string_lossy()
            );
        }
        None => {
            // Check if there's any active compose file (non-legacy)
            if project::find_compose_file(&project_dir).is_some() {
                println!(
                    "'{}' already uses a modern compose file name, nothing to migrate.",
                    service
                );
            } else {
                anyhow::bail!(
                    "No legacy docker-compose.yml/yaml found in '{}'",
                    service
                );
            }
        }
    }

    Ok(())
}
