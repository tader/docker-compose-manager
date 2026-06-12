use anyhow::Result;
use colored::Colorize;
use std::process::Stdio;
use tokio::process::Command;

use crate::config::Config;
use crate::docker;
use crate::project::{self, StackStatus};

pub async fn run(config: &Config) -> Result<()> {
    let projects = project::discover(&config.base_dir)?;

    let docker = docker::connect()?;
    let statuses = docker::get_all_project_statuses(&docker, &projects).await?;

    let enabled: Vec<_> = projects.iter().filter(|p| p.enabled).collect();
    let disabled: Vec<_> = projects.iter().filter(|p| !p.enabled).collect();

    println!("{}", "Docker Compose Projects".bold());
    println!("{}", "=======================".bold());

    if enabled.is_empty() {
        println!("  (none)");
    } else {
        for project in &enabled {
            let status = statuses
                .get(&project.name)
                .unwrap_or(&StackStatus::NotCreated);
            let (icon, colored_status) = format_status(status);
            println!("  {:<32} {} {}", project.name, icon, colored_status);
        }
    }

    if !disabled.is_empty() {
        println!();
        println!("{}", "Disabled Projects".bold());
        println!("{}", "=================".bold());
        for project in &disabled {
            println!(
                "  {:<32} {} {}",
                project.name,
                "🔒",
                "disabled".dimmed()
            );
        }
    }

    // Print disk usage
    println!();
    println!("{}", "Disk Usage".bold());
    println!("{}", "==========".bold());

    let output = Command::new("docker")
        .args(["system", "df"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(out) if out.status.success() => {
            print!("{}", String::from_utf8_lossy(&out.stdout));
        }
        _ => {
            println!("  (could not retrieve disk usage)");
        }
    }

    Ok(())
}

fn format_status(status: &StackStatus) -> (&'static str, colored::ColoredString) {
    match status {
        StackStatus::Running => ("✅", "running".green()),
        StackStatus::Stopped => ("⛔", "stopped".red()),
        StackStatus::NotCreated => ("⭕", "not created".yellow()),
        StackStatus::PartiallyRunning { running, total } => (
            "⚠️ ",
            format!("partial ({}/{})", running, total)
                .truecolor(255, 165, 0)
                .into(),
        ),
        StackStatus::Disabled => ("🔒", "disabled".dimmed()),
    }
}
