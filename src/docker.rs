use anyhow::Result;
use bollard::container::ListContainersOptions;
use bollard::Docker;
use std::collections::HashMap;

use crate::project::{Project, StackStatus};

pub fn connect() -> Result<Docker> {
    Docker::connect_with_local_defaults().map_err(|e| anyhow::anyhow!("Docker connection failed: {}", e))
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ContainerInfo {
    pub name: String,
    pub state: String,
    pub status: String,
}

/// Get all containers belonging to a compose project (by label).
#[allow(dead_code)]
pub async fn get_project_containers(
    docker: &Docker,
    project_name: &str,
) -> Result<Vec<ContainerInfo>> {
    let mut filters = HashMap::new();
    filters.insert(
        "label".to_string(),
        vec![format!("com.docker.compose.project={}", project_name)],
    );

    let options = ListContainersOptions {
        all: true,
        filters,
        ..Default::default()
    };

    let containers = docker.list_containers(Some(options)).await?;
    let infos = containers
        .into_iter()
        .map(|c| {
            let name = c
                .names
                .unwrap_or_default()
                .first()
                .cloned()
                .unwrap_or_default()
                .trim_start_matches('/')
                .to_string();
            ContainerInfo {
                name,
                state: c.state.unwrap_or_default(),
                status: c.status.unwrap_or_default(),
            }
        })
        .collect();

    Ok(infos)
}

/// Fetch all containers at once and map each project to its StackStatus.
pub async fn get_all_project_statuses(
    docker: &Docker,
    projects: &[Project],
) -> Result<HashMap<String, StackStatus>> {
    // Single list_containers call with all=true
    let options = ListContainersOptions::<String> {
        all: true,
        ..Default::default()
    };

    let all_containers = docker.list_containers(Some(options)).await?;

    // Group containers by compose project label
    let mut by_project: HashMap<String, Vec<String>> = HashMap::new();
    for c in &all_containers {
        if let Some(labels) = &c.labels {
            if let Some(project) = labels.get("com.docker.compose.project") {
                let state = c.state.clone().unwrap_or_default();
                by_project
                    .entry(project.clone())
                    .or_default()
                    .push(state);
            }
        }
    }

    let mut statuses = HashMap::new();
    for project in projects {
        if !project.enabled {
            statuses.insert(project.name.clone(), StackStatus::Disabled);
            continue;
        }

        let status = match by_project.get(&project.name) {
            None => StackStatus::NotCreated,
            Some(states) => {
                let total = states.len();
                let running = states.iter().filter(|s| s.as_str() == "running").count();
                if running == 0 {
                    StackStatus::Stopped
                } else if running == total {
                    StackStatus::Running
                } else {
                    StackStatus::PartiallyRunning { running, total }
                }
            }
        };
        statuses.insert(project.name.clone(), status);
    }

    Ok(statuses)
}

/// Determine the StackStatus for a single project.
#[allow(dead_code)]
pub fn containers_to_status(containers: &[ContainerInfo]) -> StackStatus {
    if containers.is_empty() {
        return StackStatus::NotCreated;
    }
    let total = containers.len();
    let running = containers
        .iter()
        .filter(|c| c.state == "running")
        .count();
    if running == total {
        StackStatus::Running
    } else if running == 0 {
        StackStatus::Stopped
    } else {
        StackStatus::PartiallyRunning { running, total }
    }
}
