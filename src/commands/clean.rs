use anyhow::Result;
use tokio::process::Command;

use crate::config::Config;

pub async fn run(_config: &Config) -> Result<()> {
    run_docker_cmd(&["volume", "prune", "-f"], "Pruning volumes").await?;
    run_docker_cmd(&["image", "prune", "-af"], "Pruning images").await?;
    run_docker_cmd(&["builder", "prune", "-af"], "Pruning builder cache").await?;
    println!("✅ Clean complete");
    Ok(())
}

async fn run_docker_cmd(args: &[&str], description: &str) -> Result<()> {
    println!("{}...", description);
    let status = Command::new("docker")
        .args(args)
        .status()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to spawn docker: {}", e))?;

    if !status.success() {
        anyhow::bail!("{} failed (exit status {})", description, status);
    }
    Ok(())
}
