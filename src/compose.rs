use anyhow::{Context, Result};
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::path::Path;
use std::process::Stdio;
use tokio::io::AsyncBufReadExt;
use tokio::process::Command;

fn build_command(compose_file: &Path, override_file: Option<&Path>, args: &[&str]) -> Command {
    let mut cmd = Command::new("docker");
    cmd.arg("compose").arg("-f").arg(compose_file);
    if let Some(ovf) = override_file {
        cmd.arg("-f").arg(ovf);
    }
    for arg in args {
        cmd.arg(arg);
    }
    cmd
}

/// Run docker compose command, inheriting stdio (for interactive use).
pub async fn run_interactive(
    compose_file: &Path,
    override_file: Option<&Path>,
    args: &[&str],
) -> Result<()> {
    let status = build_command(compose_file, override_file, args)
        .status()
        .await
        .context("Failed to spawn docker compose")?;

    if !status.success() {
        anyhow::bail!("docker compose exited with status {}", status);
    }
    Ok(())
}

/// Run docker compose command, capturing combined output.
pub async fn run(
    compose_file: &Path,
    override_file: Option<&Path>,
    args: &[&str],
) -> Result<()> {
    let output = build_command(compose_file, override_file, args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .context("Failed to spawn docker compose")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let last_line = stderr.lines().last().unwrap_or("(no output)").to_string();
        anyhow::bail!("docker compose failed: {}", last_line);
    }
    Ok(())
}

/// Run docker compose command and return combined stdout as a String.
pub async fn run_with_output(
    compose_file: &Path,
    override_file: Option<&Path>,
    args: &[&str],
) -> Result<String> {
    let output = build_command(compose_file, override_file, args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .context("Failed to spawn docker compose")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let last_line = stderr.lines().last().unwrap_or("(no output)").to_string();
        anyhow::bail!("docker compose failed: {}", last_line);
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Run docker compose with a spinner on a MultiProgress.
/// Suppresses raw output, shows operation status per progress bar.
pub async fn run_streaming(
    compose_file: &Path,
    override_file: Option<&Path>,
    args: &[&str],
    label: &str,
    mp: &MultiProgress,
) -> Result<()> {
    let spinner_style = ProgressStyle::with_template("{spinner:.cyan} {msg}")
        .unwrap()
        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]);

    let pb = mp.add(ProgressBar::new_spinner());
    pb.set_style(spinner_style);
    pb.enable_steady_tick(std::time::Duration::from_millis(80));
    pb.set_message(label.to_string());

    let mut cmd = build_command(compose_file, override_file, args);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().context("Failed to spawn docker compose")?;

    // Drain stderr line by line so we can capture the last line for error reporting
    let stderr = child.stderr.take().expect("stderr piped");
    let mut stderr_lines: Vec<String> = Vec::new();
    let mut reader = tokio::io::BufReader::new(stderr).lines();

    // Drain stdout too (we don't display it)
    let stdout = child.stdout.take().expect("stdout piped");
    let _stdout_drain = tokio::spawn(async move {
        let mut r = tokio::io::BufReader::new(stdout).lines();
        while let Ok(Some(_)) = r.next_line().await {}
    });

    while let Ok(Some(line)) = reader.next_line().await {
        stderr_lines.push(line);
    }

    let status = child.wait().await.context("docker compose wait failed")?;

    if status.success() {
        pb.finish_with_message(format!("✅ {}", label));
        Ok(())
    } else {
        let last = stderr_lines.last().map(|s| s.as_str()).unwrap_or("(no output)");
        pb.finish_with_message(format!("❌ {}: {}", label, last));
        anyhow::bail!("docker compose failed for {}", label);
    }
}
