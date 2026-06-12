use anyhow::Result;
use colored::Colorize;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config) -> Result<()> {
    let projects = project::discover(&config.base_dir)?;
    let enabled: Vec<_> = projects.iter().filter(|p| p.enabled).collect();

    if enabled.is_empty() {
        println!("No enabled projects found.");
        return Ok(());
    }

    for project in enabled {
        println!("{}", format!("── {} ──", project.name).bold().cyan());
        match compose::run_with_output(
            &project.compose_file,
            project.override_file(),
            &["ps"],
        )
        .await
        {
            Ok(output) => {
                if output.trim().is_empty() {
                    println!("  (no containers)\n");
                } else {
                    println!("{}\n", output.trim_end());
                }
            }
            Err(e) => {
                eprintln!("  ❌ Error: {}\n", e);
            }
        }
    }

    Ok(())
}
