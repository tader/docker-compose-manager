use anyhow::Result;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: &str) -> Result<()> {
    let project = project::find_project(&config.base_dir, service)?;

    if !project.enabled {
        println!("Project '{}' is already disabled.", service);
        return Ok(());
    }

    // Stop the project
    println!("Stopping {}...", service);
    match compose::run(
        &project.compose_file,
        project.override_file(),
        &["down", "--remove-orphans"],
    )
    .await
    {
        Ok(_) => println!("Stopped."),
        Err(e) => eprintln!("Warning: stop failed: {}", e),
    }

    // Rename compose file to .disabled
    let disabled_path = {
        let mut p = project.compose_file.clone();
        let new_name = format!(
            "{}.disabled",
            p.file_name().unwrap().to_string_lossy()
        );
        p.set_file_name(new_name);
        p
    };

    std::fs::rename(&project.compose_file, &disabled_path).map_err(|e| {
        anyhow::anyhow!(
            "Failed to rename {} → {}: {}",
            project.compose_file.display(),
            disabled_path.display(),
            e
        )
    })?;

    println!(
        "✅ Disabled '{}': renamed {} → {}",
        service,
        project.compose_file.file_name().unwrap().to_string_lossy(),
        disabled_path.file_name().unwrap().to_string_lossy()
    );

    Ok(())
}
