use std::os::unix::fs::PermissionsExt;

use laravel::http::client as http_client;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn bundled_runner_claims_executes_and_completes_one_job(_app: Application) -> laravel::Result<()> {
    let root = std::env::temp_dir().join(format!("gitferrum-runner-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let bin = root.join("bin");
    let workspace = root.join("workspace");
    std::fs::create_dir_all(&bin).expect("bin dir");
    let git = bin.join("fake-git");
    std::fs::write(&git, "#!/bin/sh\nexit 0\n").expect("fake git");
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).expect("executable");

    let _http = http_client::fake()
        .with(
            "runner.test/api/runner/jobs/claim",
            http_client::response().status(200).json(json!({
                "job": {
                    "id": 7,
                    "name": "build",
                    "command": "printf 'hello from the job' > artifact.txt && cat artifact.txt",
                    "run_id": 3,
                    "workflow_name": "CI",
                    "workflow_path": ".gitferrum/workflows/ci.json",
                    "ref": "main",
                    "sha": "0000000000000000000000000000000000000001",
                    "owner": "alice",
                    "repository": "forge"
                }
            })),
        )
        .with(
            "runner.test/api/runner/jobs/7/logs",
            http_client::response().status(200).json(json!({ "appended": 17 })),
        )
        .with(
            "runner.test/api/runner/jobs/7/complete",
            http_client::response().status(200).json(json!({ "ok": true })),
        );

    let command = format!(
        "runner:work --once --no-sandbox --token t0ken --server http://runner.test --workspace {} --git {}",
        workspace.display(),
        git.display()
    );
    _app.command(&command)
        .await
        .assert_successful()
        .assert_error_output_contains("runner: running job build (7)");

    assert_eq!(
        std::fs::read_to_string(workspace.join("run_3/job_7/artifact.txt")).expect("command output file"),
        "hello from the job"
    );
    std::fs::remove_dir_all(&root).ok();

    Ok(())
}
