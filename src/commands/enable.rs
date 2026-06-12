use anyhow::Result;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: &str) -> Result<()> {
    let project = project::find_project(&config.base_dir, service)?;

    if project.enabled {
        println!("Project '{}' is already enabled.", service);
        return Ok(());
    }

    // The disabled path is project.compose_file (which ends in .disabled)
    // We rename it: strip the .disabled suffix → target name
    let disabled_path = &project.compose_file;
    let original_name = disabled_path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();

    // Strip ".disabled" suffix to get the original filename
    let enabled_name = if let Some(stripped) = original_name.strip_suffix(".disabled") {
        stripped.to_string()
    } else {
        // Fallback: always use compose.yaml
        "compose.yaml".to_string()
    };

    let enabled_path = project.dir.join(&enabled_name);

    std::fs::rename(disabled_path, &enabled_path).map_err(|e| {
        anyhow::anyhow!(
            "Failed to rename {} → {}: {}",
            disabled_path.display(),
            enabled_path.display(),
            e
        )
    })?;

    println!("Renamed {} → {}", original_name, enabled_name);

    // Start the project
    println!("Starting {}...", service);
    let override_file = project::find_override_file_for(&project.dir);
    compose::run(&enabled_path, override_file.as_deref(), &["up", "-d"]).await?;
    println!("✅ Enabled and started '{}'", service);

    Ok(())
}
