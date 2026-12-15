//! SIGTERM stops lux-node cleanly wherever it waits before it holds a
//! connection: inside the token refresh and inside the reconnect backoff. A
//! local stand-in for Cognito, reached through `AWS_ENDPOINT_URL`, puts the node
//! in each state, so the test needs no network and no account. sACN egresses
//! loopback, so nothing reaches the LAN.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
enum Cognito {
    /// Takes the request and never answers: the node waits in the refresh.
    Hangs,
    /// Rejects the refresh token: the node backs off and retries.
    Rejects,
}

/// A stand-in for Cognito's InitiateAuth on a local port. Each request it
/// receives is reported on the returned channel.
fn cognito(mode: Cognito) -> (u16, mpsc::Receiver<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind the Cognito stand-in");
    let port = listener.local_addr().expect("stand-in address").port();
    let (seen, requests) = mpsc::channel();
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let seen = seen.clone();
            thread::spawn(move || {
                let mut request = [0u8; 8192];
                let _ = stream.read(&mut request);
                let _ = seen.send(());
                match mode {
                    Cognito::Hangs => thread::sleep(Duration::from_secs(600)),
                    Cognito::Rejects => {
                        let body = r#"{"__type":"NotAuthorizedException","message":"Invalid Refresh Token"}"#;
                        let _ = write!(
                            stream,
                            "HTTP/1.1 400 Bad Request\r\nContent-Type: application/x-amz-json-1.1\r\n\
                             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                    }
                }
            });
        }
    });
    (port, requests)
}

/// A node with a stored (bogus) session and a binding, pointed at the stand-in.
struct Node {
    child: Child,
    log: Arc<Mutex<String>>,
    dir: PathBuf,
}

impl Node {
    fn start(name: &str, port: u16) -> Node {
        let dir =
            std::env::temp_dir().join(format!("lux-node-shutdown-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("xdg/lux-node")).expect("config dir");
        fs::write(
            dir.join("xdg/lux-node/session.json"),
            r#"{"email":"node@example.invalid","refreshToken":"not-a-real-token"}"#,
        )
        .expect("session");
        fs::write(
            dir.join("config.json"),
            r#"{"setupId":"00000000-0000-0000-0000-000000000000","universe":63999,"interface":"127.0.0.1"}"#,
        )
        .expect("binding");
        let mut child = Command::new(env!("CARGO_BIN_EXE_lux-node"))
            .arg("run")
            .arg("--config")
            .arg(dir.join("config.json"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &dir)
            .env("XDG_CONFIG_HOME", dir.join("xdg"))
            .env("AWS_ENDPOINT_URL", format!("http://127.0.0.1:{port}"))
            .env("AWS_EC2_METADATA_DISABLED", "true")
            .env("RUST_LOG", "info")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("lux-node starts");
        let log = Arc::new(Mutex::new(String::new()));
        let stderr = child.stderr.take().expect("piped stderr");
        let sink = Arc::clone(&log);
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let mut log = sink.lock().unwrap_or_else(|e| e.into_inner());
                log.push_str(&line);
                log.push('\n');
            }
        });
        Node { child, log, dir }
    }

    fn log(&self) -> String {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn wait_for_log(&self, needle: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !self.log().contains(needle) {
            assert!(
                Instant::now() < deadline,
                "lux-node never logged {needle:?}; log:\n{}",
                self.log()
            );
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Send SIGTERM and require exit status 0 within five seconds.
    fn terminate_cleanly(mut self) {
        let pid = self.child.id().to_string();
        let sent = Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .expect("kill runs");
        assert!(sent.success(), "kill -TERM {pid} failed");
        let deadline = Instant::now() + Duration::from_secs(5);
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("wait for lux-node") {
                break status;
            }
            if Instant::now() > deadline {
                let _ = self.child.kill();
                panic!(
                    "lux-node still running 5 s after SIGTERM; log:\n{}",
                    self.log()
                );
            }
            thread::sleep(Duration::from_millis(25));
        };
        assert!(
            status.success(),
            "lux-node exited with {status} after SIGTERM; log:\n{}",
            self.log()
        );
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn sigterm_during_the_token_refresh_exits_cleanly() {
    let (port, requests) = cognito(Cognito::Hangs);
    let node = Node::start("refresh", port);
    requests
        .recv_timeout(Duration::from_secs(30))
        .unwrap_or_else(|_| {
            panic!(
                "lux-node never asked Cognito for tokens; log:\n{}",
                node.log()
            )
        });
    thread::sleep(Duration::from_millis(300));
    node.terminate_cleanly();
}

#[test]
fn sigterm_during_the_reconnect_backoff_exits_cleanly() {
    let (port, _requests) = cognito(Cognito::Rejects);
    let node = Node::start("backoff", port);
    node.wait_for_log("retrying in");
    node.terminate_cleanly();
}
