use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dm", about = "Docker Compose manager", version)]
pub struct Cli {
    /// Base directory containing docker compose projects
    #[arg(long, env = "DOCKER_BASE", default_value = "/rpool/docker", global = true)]
    pub base_dir: PathBuf,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all projects with status
    #[command(alias = "ls")]
    List,

    /// Start one or all services
    Start {
        /// Service name (omit for all)
        service: Option<String>,
    },

    /// Stop one or all services
    Stop {
        /// Service name (omit for all)
        service: Option<String>,
    },

    /// Restart one or all services
    Restart {
        /// Service name (omit for all)
        service: Option<String>,
    },

    /// Pull and restart with progress bars
    Update {
        /// Service name (omit for all)
        service: Option<String>,

        /// Number of concurrent updates
        #[arg(long, short = 'j', default_value_t = 4)]
        concurrency: usize,
    },

    /// Follow logs for a service
    Tail {
        /// Service name
        service: String,
    },

    /// Exec into a container
    Shell {
        /// Service name
        service: String,
    },

    /// Detailed status of all projects
    Status,

    /// Prune volumes, images, and builder cache
    Clean,

    /// Rename legacy docker-compose.yml to compose.yaml
    Migrate {
        /// Project name
        service: String,
    },

    /// Stop a project and disable its compose file
    Disable {
        /// Project name
        service: String,
    },

    /// Re-enable a disabled project and start it
    Enable {
        /// Project name
        service: String,
    },

    /// Stop and remove containers for a project
    Remove {
        /// Project name
        service: String,
    },
}
