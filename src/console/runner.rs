//! The bundled runner: polls the runner API with its runner token, checks out the job's commit
//! with that token over Git HTTP, and runs the workflow job's shell command in a bubblewrap
//! sandbox (or a scrubbed environment when `--no-sandbox` is given for local development).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use laravel::console::{Console, command};
use laravel::http::client;
use laravel::prelude::*;

struct Job {
    id: u64,
    run_id: u64,
    name: String,
    command: String,
    sha: String,
    reference: String,
    owner: String,
    repository: String,
}

fn sandbox_available() -> bool {
    Command::new("bwrap")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn base_env(builder: &mut Command, job: &Job, home: &Path) {
    builder
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("HOME", home)
        .env("CI", "true")
        .env("GITFERRUM_JOB", &job.name)
        .env("GITFERRUM_SHA", &job.sha)
        .env("GITFERRUM_REF", &job.reference);
}

fn checkout(git_bin: &str, job_dir: &Path, server: &str, token: &str, job: &Job) -> Result<(), String> {
    let origin = format!("{}/{}/{}.git", server.trim_end_matches('/'), job.owner, job.repository);
    let run = |args: &[&str]| -> Result<(), String> {
        let output = Command::new(git_bin)
            .args(args)
            .current_dir(job_dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|error| format!("could not run git: {error}"))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    };
    run(&["init", "-q"])?;
    run(&["remote", "add", "origin", &origin])?;
    run(&[
        "-c",
        &format!("http.extraHeader=Authorization: Bearer {token}"),
        "fetch",
        "-q",
        "origin",
    ])?;
    run(&["checkout", "-q", "--detach", &job.sha])
}

fn execute(
    job: &Job,
    job_dir: &Path,
    server: &str,
    token: &str,
    sandbox: bool,
    network: bool,
) -> Result<(bool, String), String> {
    let mut builder = if sandbox {
        let mut builder = Command::new("bwrap");
        builder
            .arg("--die-with-parent")
            .arg("--new-session")
            .arg("--unshare-pid")
            .arg("--unshare-ipc")
            .arg("--unshare-uts")
            .arg("--ro-bind")
            .arg("/")
            .arg("/")
            .arg("--bind")
            .arg(job_dir)
            .arg(job_dir)
            .arg("--chdir")
            .arg(job_dir)
            .arg("--tmpfs")
            .arg("/tmp")
            .arg("--dev-bind")
            .arg("/dev")
            .arg("/dev")
            .arg("--proc")
            .arg("/proc");
        if !network {
            builder.arg("--unshare-net");
        }
        base_env(&mut builder, job, Path::new("/tmp"));
        builder
    } else {
        let mut builder = Command::new("/bin/sh");
        builder.arg("-c").arg(&job.command).current_dir(job_dir);
        base_env(&mut builder, job, job_dir);
        builder
    };
    if sandbox {
        builder.arg("--").arg("/bin/sh").arg("-c").arg(&job.command);
    }
    let output = builder
        .output()
        .map_err(|error| format!("could not start the job command: {error}"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let _ = (server, token);

    Ok((output.status.success(), text))
}

async fn post_logs(server: &str, token: &str, job: &Job, text: &str) -> Result<(), String> {
    let bytes = text.as_bytes();
    for chunk in bytes.chunks(32 * 1024) {
        let chunk = String::from_utf8_lossy(chunk).into_owned();
        client::post(format!(
            "{}/api/runner/jobs/{}/logs",
            server.trim_end_matches('/'),
            job.id
        ))
        .header("authorization", format!("Bearer {token}"))
        .timeout(30.seconds())
        .body(chunk, "text/plain")
        .await
        .map_err(|error| error.to_string())?;
    }

    Ok(())
}

async fn report_result(server: &str, token: &str, job: &Job, success: bool) -> Result<(), String> {
    let body = if success {
        r#"{"result":"success"}"#
    } else {
        r#"{"result":"failure"}"#
    };
    client::post(format!(
        "{}/api/runner/jobs/{}/complete",
        server.trim_end_matches('/'),
        job.id
    ))
    .header("authorization", format!("Bearer {token}"))
    .header("content-type", "application/json")
    .timeout(30.seconds())
    .body(body.to_owned(), "application/json")
    .await
    .map_err(|error| error.to_string())?;

    Ok(())
}

/// Runs one claimed job: checkout, sandboxed command, logs and completion report.
async fn run_job(git_bin: &str, server: &str, token: &str, workspace: &Path, job: &Job, sandbox: bool, network: bool) {
    let job_dir = workspace
        .join(format!("run_{}", job.run_id))
        .join(format!("job_{}", job.id));
    let _ = std::fs::remove_dir_all(&job_dir);
    let prepared = std::fs::create_dir_all(&job_dir)
        .map_err(|error| error.to_string())
        .and_then(|_| checkout(git_bin, &job_dir, server, token, job));
    let (success, text) = match prepared {
        Ok(()) if job.command.trim().is_empty() => (
            false,
            "GitFerrum runner: this job has no command; add a `run` to its job object in the workflow file.\n"
                .to_owned(),
        ),
        Ok(()) => execute(job, &job_dir, server, token, sandbox, network)
            .unwrap_or_else(|error| (false, format!("GitFerrum runner: {error}\n"))),
        Err(error) => (false, format!("GitFerrum runner: {error}\n")),
    };
    let _ = post_logs(server, token, job, &text).await;
    let _ = report_result(server, token, job, success).await;
    eprintln!(
        "runner: job {} ({}) {}",
        job.name,
        job.id,
        if success { "succeeded" } else { "failed" }
    );
}

fn parse_job(text: &str) -> Result<Job, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let job = value.get("job").ok_or_else(|| "claim response has no job".to_owned())?;
    let string = |key: &str| {
        job.get(key)
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_owned()
    };
    Ok(Job {
        id: job
            .get("id")
            .and_then(|value| value.as_u64())
            .ok_or_else(|| "job has no id".to_owned())?,
        run_id: job.get("run_id").and_then(|value| value.as_u64()).unwrap_or_default(),
        name: string("name"),
        command: string("command"),
        sha: string("sha"),
        reference: string("ref"),
        owner: string("owner"),
        repository: string("repository"),
    })
}

/// Polls the runner API for queued jobs of this runner's repository and executes them in a
/// bubblewrap sandbox. Run it as a separate unprivileged OS user, not inside the web process.
#[command("runner:work")]
async fn runner_work(
    /// Base URL of the GitFerrum server.
    #[arg(long, default_value = "http://127.0.0.1:8000")]
    server: String,
    /// Runner token from the repository Actions setup instructions.
    #[arg(long)]
    token: String,
    /// Directory where run/job checkouts are placed.
    #[arg(long, default_value = "storage/runner")]
    workspace: String,
    /// Seconds to wait between empty polls.
    #[arg(long, default_value = "2")]
    poll: u64,
    /// Claim at most one job and exit (useful for cron and tests).
    #[arg(long)]
    once: bool,
    /// Run commands without bubblewrap (local development only; no isolation).
    #[arg(long)]
    no_sandbox: bool,
    /// Remove network access from the sandbox.
    #[arg(long)]
    no_network: bool,
    /// Git executable used for checkout.
    #[arg(long, default_value = "git")]
    git: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let sandbox = !no_sandbox;
    if sandbox && !sandbox_available() {
        console.error("bwrap (bubblewrap) is not installed; install it or pass --no-sandbox for local runs.");

        return Ok(1);
    }
    let workspace = PathBuf::from(workspace);
    let base = server.trim_end_matches('/').to_owned();
    loop {
        let claim = client::post(format!("{base}/api/runner/jobs/claim"))
            .header("authorization", format!("Bearer {token}"))
            .timeout(30.seconds())
            .body("{}".to_owned(), "application/json")
            .await;
        let response = match claim {
            Ok(response) => response,
            Err(error) => {
                console.error(format!("claim failed: {error}"));

                return Ok(1);
            }
        };
        if response.status().as_u16() == 204 {
            if once {
                return Ok(0);
            }
            tokio::time::sleep(Duration::from_secs(poll.max(1))).await;
            continue;
        }
        if !response.status().is_success() {
            console.error(format!("claim failed with HTTP {}", response.status().as_u16()));

            return Ok(1);
        }
        let text = response.text();
        let job = match parse_job(&text) {
            Ok(job) => job,
            Err(error) => {
                console.error(format!("claim response could not be read: {error}"));

                return Ok(1);
            }
        };
        console.info(format!("runner: running job {} ({})", job.name, job.id));
        run_job(&git, &base, &token, &workspace, &job, sandbox, !no_network).await;
        if once {
            return Ok(0);
        }
    }
}
