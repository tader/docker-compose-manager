use anyhow::Result;

use crate::config::Config;
use crate::commands::{start, stop};

pub async fn run(config: &Config, service: Option<&str>) -> Result<()> {
    stop::run(config, service).await?;
    start::run(config, service).await?;
    Ok(())
}
