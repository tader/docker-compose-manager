use anyhow::Result;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: Option<&str>) -> Result<()> {
    match service {
        Some(name) => {
            let project = project::find_project(&config.base_dir, name)?;
            println!("Stopping {}...", name);
            compose::run(
                &project.compose_file,
                project.override_file(),
                &["down", "--remove-orphans"],
            )
            .await?;
            println!("✅ {} stopped", name);
        }
        None => {
            let projects = project::discover(&config.base_dir)?;
            let enabled: Vec<_> = projects.iter().filter(|p| p.enabled).collect();

            if enabled.is_empty() {
                println!("No enabled projects found.");
                return Ok(());
            }

            for project in enabled {
                println!("Stopping {}...", project.name);
                match compose::run(
                    &project.compose_file,
                    project.override_file(),
                    &["down", "--remove-orphans"],
                )
                .await
                {
                    Ok(_) => println!("✅ {} stopped", project.name),
                    Err(e) => eprintln!("❌ {}: {}", project.name, e),
                }
            }
        }
    }
    Ok(())
}
