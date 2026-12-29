//! One desktop instance per user.
//!
//! The first instance listens under $XDG_RUNTIME_DIR. Subsequent launches ask it to show the window and
//! exit.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Mutex;

/// Listening socket until listen takes ownership.
static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);
/// Path to remove on exit if we own the socket.
static OWNED: Mutex<Option<PathBuf>> = Mutex::new(None);

pub enum Instance {
    /// This instance owns the socket.
    Primary,
    /// Another instance is running. A show request was sent if needed.
    Secondary,
}

/// Set show to bring the existing window to the foreground.
pub fn acquire(show: bool) -> Instance {
    // Skip single-instance enforcement without XDG_RUNTIME_DIR.
    let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") else { return Instance::Primary };
    let path = PathBuf::from(dir).join("openrevo-gui.sock");
    for _ in 0..2 {
        match UnixListener::bind(&path) {
            Ok(l) => {
                *LISTENER.lock().unwrap() = Some(l);
                *OWNED.lock().unwrap() = Some(path);
                return Instance::Primary;
            }
            Err(e) if e.kind() == ErrorKind::AddrInUse => match UnixStream::connect(&path) {
                Ok(mut s) => {
                    if show {
                        let _ = s.write_all(b"show\n");
                    }
                    return Instance::Secondary;
                }
                // Stale socket left by a crashed process.
                Err(_) => {
                    let _ = std::fs::remove_file(&path);
                }
            },
            Err(_) => return Instance::Primary,
        }
    }
    Instance::Primary
}

/// Wait for subsequent launches. The callback runs on a background thread.
pub fn listen(on_show: impl Fn() + Send + 'static) {
    let Some(listener) = LISTENER.lock().unwrap().take() else { return };
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = String::new();
            let _ = stream.read_to_string(&mut buf);
            if buf.trim() == "show" {
                on_show();
            }
        }
    });
}

/// Remove our socket on exit.
pub fn release() {
    if let Some(path) = OWNED.lock().unwrap().take() {
        let _ = std::fs::remove_file(path);
    }
}
