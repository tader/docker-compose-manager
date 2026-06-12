use anyhow::Result;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: Option<&str>) -> Result<()> {
    match service {
        Some(name) => {
            let project = project::find_project(&config.base_dir, name)?;
            if !project.enabled {
                anyhow::bail!("Project '{}' is disabled. Use `dm enable {}` first.", name, name);
            }
            println!("Starting {}...", name);
            compose::run(&project.compose_file, project.override_file(), &["up", "-d"]).await?;
            println!("✅ {} started", name);
        }
        None => {
            let projects = project::discover(&config.base_dir)?;
            let enabled: Vec<_> = projects.iter().filter(|p| p.enabled).collect();

            if enabled.is_empty() {
                println!("No enabled projects found.");
                return Ok(());
            }

            for project in enabled {
                println!("Starting {}...", project.name);
                match compose::run(&project.compose_file, project.override_file(), &["up", "-d"]).await {
                    Ok(_) => println!("✅ {} started", project.name),
                    Err(e) => eprintln!("❌ {}: {}", project.name, e),
                }
            }
        }
    }
    Ok(())
}
