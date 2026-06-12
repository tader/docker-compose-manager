use anyhow::{Context, Result};
use std::io::{self, Write};
use tokio::process::Command;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: &str) -> Result<()> {
    let project = project::find_project(&config.base_dir, service)?;
    if !project.enabled {
        anyhow::bail!("Project '{}' is disabled.", service);
    }

    // Get list of services
    let services_output = compose::run_with_output(
        &project.compose_file,
        project.override_file(),
        &["ps", "--services"],
    )
    .await?;

    let services: Vec<&str> = services_output
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    let target_service = if services.len() == 1 {
        services[0].to_string()
    } else if services.is_empty() {
        anyhow::bail!("No running services found in project '{}'", service);
    } else {
        // Prompt user
        println!("Available services:");
        for (i, svc) in services.iter().enumerate() {
            println!("  [{}] {}", i + 1, svc);
        }
        print!("Select service [1-{}]: ", services.len());
        io::stdout().flush().context("flush stdout")?;

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .context("read stdin")?;
        let choice: usize = input
            .trim()
            .parse()
            .context("Invalid selection — enter a number")?;

        if choice < 1 || choice > services.len() {
            anyhow::bail!("Selection out of range");
        }
        services[choice - 1].to_string()
    };

    // Try bash first, fall back to sh
    for shell in &["/bin/bash", "/bin/sh"] {
        let status = Command::new("docker")
            .args([
                "compose",
                "-f",
                project.compose_file.to_str().unwrap_or_default(),
                "exec",
                &target_service,
                shell,
            ])
            .status()
            .await;

        match status {
            Ok(s) if s.success() => return Ok(()),
            Ok(_) => {
                // Non-zero exit could mean shell not found; try next
            }
            Err(e) => return Err(anyhow::anyhow!("Failed to exec: {}", e)),
        }
    }

    anyhow::bail!("Could not find a usable shell in container")
}
