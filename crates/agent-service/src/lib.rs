//! Loopback daemon discovery, raw HTTP/1.1 health and shutdown probing,
//! cross-process auto-start coordination, and cross-platform OS user-service
//! registration for Runvil.
//!
//! ## Invariants
//!
//! - Depends on zero workspace crates, zero HTTP client libraries, and zero TLS
//!   stacks; loopback probes communicate strictly over `127.0.0.1` using raw
//!   `tokio::net::TcpStream`.
//! - `daemon.json` is written atomically via sibling temp file and rename with
//!   owner-only permissions on Unix, and removal verifies `expected_pid` when
//!   supplied so an exiting daemon never deletes a successor's record.
//! - Auto-start reuses daemons with active jobs or a newer version. Service
//!   installation refuses to replace them.

mod discovery;
mod error;
mod lifecycle;
mod os;
mod probe;

pub use crate::discovery::DEFAULT_IDLE_TIMEOUT_SECS;
pub use crate::discovery::DEFAULT_PORT;
pub use crate::discovery::DaemonInfo;
pub use crate::discovery::ServiceConfig;
pub use crate::discovery::current_build_id;
pub use crate::discovery::default_port;
pub use crate::discovery::remove_daemon_file;
pub use crate::discovery::run_dir;
pub use crate::discovery::write_daemon_file;
pub use crate::error::ServiceError;
pub use crate::lifecycle::ensure_running;
pub use crate::lifecycle::read_live_daemon;
pub use crate::lifecycle::stop_daemon;

/// Wait until the discovered daemon loses ownership of its run directory.
pub async fn wait_for_replacement(dir: &std::path::Path, daemon: &DaemonInfo) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        if let Ok(current) = discovery::read_daemon_file(dir)
            && current.as_ref() != Some(daemon)
        {
            return;
        }
        if !process_running(daemon.pid) {
            return;
        }
    }
}

fn process_running(id: u32) -> bool {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
    let pid = Pid::from_u32(id);
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    system
        .process(pid)
        .is_some_and(|p| p.status() != sysinfo::ProcessStatus::Zombie)
}

/// Force-stop local server and bridge processes from this executable.
pub async fn kill_local_processes() -> std::io::Result<usize> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let exe = std::env::current_exe()?.canonicalize()?;
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always),
    );
    let mut targets = Vec::new();
    for (pid, process) in system.processes() {
        let args = process.cmd();
        if pid.as_u32() == std::process::id()
            || !is_local_target(args)
            || process
                .exe()
                .and_then(|path| path.canonicalize().ok())
                .as_ref()
                != Some(&exe)
        {
            continue;
        }
        process.kill();
        targets.push(pid.as_u32());
    }
    let count = targets.len();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        targets.retain(|id| process_running(*id));
        if targets.is_empty() {
            return Ok(count);
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(std::io::Error::other(format!("still running: {targets:?}")));
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}

fn is_local_target(args: &[std::ffi::OsString]) -> bool {
    match args.get(1).and_then(|arg| arg.to_str()) {
        Some("serve") => true,
        Some("mcp") => !args
            .iter()
            .any(|arg| arg == "--url" || arg.to_string_lossy().starts_with("--url=")),
        _ => false,
    }
}

#[test]
fn local_kill_scope() {
    let matches =
        |line: &str| is_local_target(&line.split_whitespace().map(Into::into).collect::<Vec<_>>());
    assert!(matches("runvil serve --port 8190"));
    assert!(matches("runvil mcp"));
    assert!(!matches("runvil mcp --url=http://localhost"));
    assert!(!matches("runvil mcp --url http://localhost"));
    assert!(!matches("runvil service kill"));
    assert!(!matches("runvil run serve"));
}
pub use crate::os::ServiceStatus;
pub use crate::os::cursor_http_mcp_snippet;
pub use crate::os::install_service;
pub use crate::os::service_status;
pub use crate::os::uninstall_service;
pub use crate::probe::HealthSnapshot;
pub use crate::probe::probe_health;
pub use crate::probe::request_shutdown;
