use std::env;
use std::path::PathBuf;
use std::process::{Command, exit};

fn main() {
    let script = project_root().join("scripts/perf_test.py");
    if !script.exists() {
        eprintln!("perf_test.py not found at {}", script.display());
        exit(1);
    }

    let mut cmd = Command::new("python3");
    cmd.arg(script);
    cmd.args(env::args().skip(1));

    match cmd.status() {
        Ok(status) if status.success() => {}
        Ok(status) => exit(status.code().unwrap_or(1)),
        Err(err) => {
            eprintln!("Failed to spawn python3: {err}");
            exit(1);
        }
    }
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
