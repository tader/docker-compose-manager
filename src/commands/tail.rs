use anyhow::Result;

use crate::compose;
use crate::config::Config;
use crate::project;

pub async fn run(config: &Config, service: &str) -> Result<()> {
    let project = project::find_project(&config.base_dir, service)?;
    if !project.enabled {
        anyhow::bail!("Project '{}' is disabled.", service);
    }

    compose::run_interactive(
        &project.compose_file,
        project.override_file(),
        &["logs", "-f"],
    )
    .await
}
