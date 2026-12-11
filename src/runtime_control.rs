use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum ControlRequest {
    Reload { set_path: String },
    Status,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ControlResponse {
    pub ok: bool,
    pub message: String,
    pub song: Option<usize>,
    pub page: Option<usize>,
}

pub struct RuntimeControlListener {
    path: PathBuf,
    listener: UnixListener,
}

impl RuntimeControlListener {
    pub fn bind(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("creating runtime control directory {}", parent.display())
            })?;
        }
        if path.exists() {
            if request(&path, &ControlRequest::Status).is_ok() {
                bail!("another Battlestations TUI is already using the runtime control socket");
            }
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error).context("removing stale runtime control socket"),
            }
        }
        let listener = UnixListener::bind(&path)
            .with_context(|| format!("binding runtime control socket {}", path.display()))?;
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
                .context("securing runtime control socket permissions")?;
        }
        listener
            .set_nonblocking(true)
            .context("making runtime control listener nonblocking")?;
        Ok(Self { path, listener })
    }

    pub fn accept(&self) -> Result<Option<UnixStream>> {
        match self.listener.accept() {
            Ok((stream, _)) => Ok(Some(stream)),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(error) => Err(error).context("accepting runtime control connection"),
        }
    }
}

impl Drop for RuntimeControlListener {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub fn default_socket_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("battlestations/runtime.sock")
}

pub fn receive(stream: &UnixStream) -> Result<ControlRequest> {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .context("setting runtime control read timeout")?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .context("reading runtime control request")?;
    ensure!(
        !line.is_empty(),
        "runtime control connection closed without a request"
    );
    serde_json::from_str(&line).context("parsing runtime control request")
}

pub fn respond(mut stream: UnixStream, response: &ControlResponse) -> Result<()> {
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .context("setting runtime control write timeout")?;
    serde_json::to_writer(&mut stream, response)?;
    writeln!(stream)?;
    stream.flush().context("flushing runtime control response")
}

pub fn request(path: &Path, request: &ControlRequest) -> Result<ControlResponse> {
    let mut stream = UnixStream::connect(path)
        .with_context(|| format!("connecting to TUI runtime control at {}", path.display()))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .context("setting runtime control write timeout")?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .context("setting runtime control read timeout")?;
    serde_json::to_writer(&mut stream, request)?;
    writeln!(stream)?;
    stream.flush()?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .context("reading runtime control response")?;
    ensure!(
        !line.is_empty(),
        "runtime control closed without a response"
    );
    serde_json::from_str(&line).context("parsing runtime control response")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn control_protocol_round_trips() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("runtime.sock");
        let listener = RuntimeControlListener::bind(&path).unwrap();
        let worker = thread::spawn(move || {
            request(
                &path,
                &ControlRequest::Reload {
                    set_path: "config/sets/set.yaml".into(),
                },
            )
            .unwrap()
        });
        let mut accepted = None;
        for _ in 0..100 {
            if let Some(stream) = listener.accept().unwrap() {
                accepted = Some(stream);
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let stream = accepted.expect("control request accepted");
        assert!(matches!(
            receive(&stream).unwrap(),
            ControlRequest::Reload { .. }
        ));
        respond(
            stream,
            &ControlResponse {
                ok: true,
                message: "reloaded".into(),
                song: Some(1),
                page: Some(2),
            },
        )
        .unwrap();
        let response = worker.join().unwrap();
        assert!(response.ok);
        assert_eq!(response.page, Some(2));
    }

    #[test]
    fn rejects_second_owner_of_live_socket() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("runtime.sock");
        let first = RuntimeControlListener::bind(&path).unwrap();
        let duplicate = thread::spawn(move || RuntimeControlListener::bind(&path).is_err());
        for _ in 0..100 {
            if let Ok(Some(stream)) = first.accept() {
                let _ = receive(&stream);
                respond(
                    stream,
                    &ControlResponse {
                        ok: true,
                        message: "running".into(),
                        song: None,
                        page: None,
                    },
                )
                .unwrap();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        assert!(duplicate.join().unwrap());
    }
}
