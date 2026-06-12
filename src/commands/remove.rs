use anyhow::Result;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: &str) -> Result<()> {
    let project = project::find_project(&config.base_dir, service)?;

    println!("Stopping and removing {}...", service);

    // down --remove-orphans
    match compose::run(
        &project.compose_file,
        project.override_file(),
        &["down", "--remove-orphans"],
    )
    .await
    {
        Ok(_) => {}
        Err(e) => eprintln!("Warning: down failed: {}", e),
    }

    // rm -f (for stopped containers that weren't removed)
    match compose::run(
        &project.compose_file,
        project.override_file(),
        &["rm", "-f"],
    )
    .await
    {
        Ok(_) => {}
        Err(e) => eprintln!("Warning: rm failed: {}", e),
    }

    println!("✅ Removed containers for '{}'", service);
    Ok(())
}
