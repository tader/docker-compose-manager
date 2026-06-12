use anyhow::Result;
use indicatif::MultiProgress;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::compose;
use crate::config::Config;
use crate::project::{self, Project};

pub async fn run(config: &Config, service: Option<&str>, concurrency: usize) -> Result<()> {
    let projects: Vec<Project> = match service {
        Some(name) => {
            let p = project::find_project(&config.base_dir, name)?;
            if !p.enabled {
                anyhow::bail!("Project '{}' is disabled.", name);
            }
            vec![p]
        }
        None => {
            let all = project::discover(&config.base_dir)?;
            all.into_iter().filter(|p| p.enabled).collect()
        }
    };

    if projects.is_empty() {
        println!("No enabled projects found.");
        return Ok(());
    }

    println!("Updating {} project(s) (concurrency: {})...", projects.len(), concurrency);

    let mp = Arc::new(MultiProgress::new());
    let sem = Arc::new(Semaphore::new(concurrency));
    let mut set = JoinSet::new();

    for project in projects {
        let mp = Arc::clone(&mp);
        let sem = Arc::clone(&sem);

        set.spawn(async move {
            let _permit = sem.acquire().await.expect("semaphore closed");
            update_project(&project, &mp).await
        });
    }

    let mut success = 0usize;
    let mut failed = 0usize;

    while let Some(result) = set.join_next().await {
        match result {
            Ok(Ok(_)) => success += 1,
            Ok(Err(_)) => failed += 1,
            Err(e) => {
                eprintln!("❌ Task panicked: {}", e);
                failed += 1;
            }
        }
    }

    println!();
    println!("Update complete: {} succeeded, {} failed", success, failed);

    Ok(())
}

async fn update_project(project: &Project, mp: &MultiProgress) -> Result<()> {
    // Step 1: pull
    let pull_label = format!("{}: pulling images...", project.name);
    compose::run_streaming(
        &project.compose_file,
        project.override_file(),
        &["pull"],
        &pull_label,
        mp,
    )
    .await?;

    // Step 2: up -d
    let up_label = format!("{}: restarting...", project.name);
    compose::run_streaming(
        &project.compose_file,
        project.override_file(),
        &["up", "-d"],
        &up_label,
        mp,
    )
    .await?;

    Ok(())
}
