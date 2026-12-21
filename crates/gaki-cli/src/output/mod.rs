//! CLI output/input routing.
//!
//! In normal (standalone) runs the `cli_*` macros and `read_line` go straight to
//! the process's real stdout/stderr/stdin — identical to `println!`/`eprintln!`.
//!
//! Inside the **daemon**, each forwarded command runs within an `OutputCtx` scope
//! (`scoped`). There, output is captured into a channel (relayed over the socket to
//! the requesting client) and stdin is sourced from the client instead of the
//! daemon's own stdin. This lets one long-lived daemon process execute commands on
//! behalf of many thin-client invocations while each still sees its own streams.

pub mod style;

#[cfg(feature = "authentication")]
use std::future::Future;
#[cfg(feature = "authentication")]
use std::sync::Arc;

#[cfg(feature = "authentication")]
use tokio::sync::{Mutex, mpsc};

/// Which output stream a chunk belongs to.
#[derive(Clone, Copy, Debug)]
pub enum Stream {
    Stdout,
    Stderr,
}

/// A chunk of captured output, tagged with its stream.
#[cfg(feature = "authentication")]
pub struct OutChunk {
    pub stream: Stream,
    pub bytes: Vec<u8>,
}

/// Per-request IO context installed while the daemon runs a command.
#[cfg(feature = "authentication")]
#[derive(Clone)]
pub struct OutputCtx {
    out: mpsc::UnboundedSender<OutChunk>,
    stdin: Arc<Mutex<DaemonStdin>>,
    /// The client's working directory.
    #[cfg_attr(
        not(feature = "library"),
        expect(dead_code, reason = "only `library` commands take path arguments")
    )]
    cwd: Option<std::path::PathBuf>,
}

#[cfg(feature = "authentication")]
impl OutputCtx {
    /// Build a context that sends captured output to `out`, reads stdin lines
    /// from `stdin_rx` (fed with the client's stdin bytes), and resolves relative
    /// paths against `cwd`, the client's working directory.
    pub fn new(
        out: mpsc::UnboundedSender<OutChunk>,
        stdin_rx: mpsc::UnboundedReceiver<Vec<u8>>,
        cwd: Option<std::path::PathBuf>,
    ) -> Self {
        Self {
            out,
            cwd,
            stdin: Arc::new(Mutex::new(DaemonStdin {
                rx: stdin_rx,
                buf: Vec::new(),
                eof: false,
            })),
        }
    }
}

#[cfg(feature = "authentication")]
tokio::task_local! {
    static CTX: OutputCtx;
}

/// A path argument, made absolute against the directory the command was run
/// from: the client's when the daemon runs it, which has its own.
#[cfg(feature = "library")]
pub fn user_path(path: &std::path::Path) -> std::path::PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    #[cfg(feature = "authentication")]
    if let Ok(Some(cwd)) = CTX.try_with(|ctx| ctx.cwd.clone()) {
        return cwd.join(path);
    }
    std::env::current_dir().map_or_else(|_| path.to_path_buf(), |cwd| cwd.join(path))
}

/// [`user_path`] for a directory given as text.
#[cfg(feature = "install")]
pub fn user_dir(dir: String) -> String {
    user_path(std::path::Path::new(&dir))
        .to_string_lossy()
        .into_owned()
}

/// Run `fut` with `ctx` installed as the current output/input context. Any
/// `cli_*` output or [`read_line`] call made while `fut` runs is routed through it.
#[cfg(feature = "authentication")]
pub async fn scoped<F: Future>(ctx: OutputCtx, fut: F) -> F::Output {
    CTX.scope(ctx, fut).await
}

/// Whether this runs inside a daemon request, whose output goes to a client.
pub fn in_daemon() -> bool {
    #[cfg(feature = "authentication")]
    return CTX.try_with(|_| ()).is_ok();
    #[cfg(not(feature = "authentication"))]
    false
}

/// Write `s` to the given stream — to the captured channel if inside a daemon
/// `scoped` context, otherwise to the real process stream.
pub fn write(stream: Stream, s: &str) {
    let s = &*style::terminal_safe(s);
    #[cfg(feature = "authentication")]
    let routed = CTX
        .try_with(|ctx| {
            let _ = ctx.out.send(OutChunk {
                stream,
                bytes: s.as_bytes().to_vec(),
            });
        })
        .is_ok();
    // Without `authentication` there is no daemon to route to.
    #[cfg(not(feature = "authentication"))]
    let routed = false;
    if !routed {
        use std::io::Write as _;
        // In the daemon, this is its own output: pass it to any request watching it.
        let relay_stream = match stream {
            Stream::Stdout => gaki_core::infra::logging::relay::RelayStream::Stdout,
            Stream::Stderr => gaki_core::infra::logging::relay::RelayStream::Stderr,
        };
        gaki_core::infra::logging::relay::broadcast_daemon_output(relay_stream, s.as_bytes());
        match stream {
            // stdout is line-buffered, so the trailing '\n' from cli_println! flushes.
            Stream::Stdout => {
                let _ = std::io::stdout().write_all(s.as_bytes());
            }
            Stream::Stderr => {
                let _ = std::io::stderr().write_all(s.as_bytes());
            }
        }
    }
}

/// Read one line — from the client's forwarded stdin when inside a daemon context,
/// otherwise from the real process stdin. The trailing newline is stripped.
#[cfg(feature = "authentication")]
pub async fn read_line() -> std::io::Result<String> {
    Ok(read_line_opt().await?.unwrap_or_default())
}

/// Like [`read_line`] but distinguishes end-of-input (`Ok(None)`) from an empty
/// line (`Ok(Some(String::new()))`). Interactive loops use this to stop when the
/// input stream closes (client disconnect / Ctrl-D / Ctrl-Z) instead of spinning
/// on a stream of empty strings.
#[cfg(feature = "authentication")]
pub async fn read_line_opt() -> std::io::Result<Option<String>> {
    if let Ok(stdin) = CTX.try_with(|ctx| ctx.stdin.clone()) {
        let mut guard = stdin.lock().await;
        return guard.read_line_opt().await;
    }
    read_real_stdin_line().await
}

/// Read one line from the daemon's *own* process stdin, returning `Ok(None)` on EOF.
/// Shared by [`read_line`]/[`read_line_opt`] for the non-daemon (standalone) path.
///
/// One reader is shared by every call: a fresh `BufReader` per line would drop
/// whatever it buffered past the first newline (e.g. a Guard code piped right
/// after a `--password-stdin` line).
#[cfg(feature = "authentication")]
async fn read_real_stdin_line() -> std::io::Result<Option<String>> {
    use tokio::io::AsyncBufReadExt;
    static READER: std::sync::OnceLock<tokio::sync::Mutex<tokio::io::BufReader<tokio::io::Stdin>>> =
        std::sync::OnceLock::new();
    let reader = READER
        .get_or_init(|| tokio::sync::Mutex::new(tokio::io::BufReader::new(tokio::io::stdin())));
    let mut line = String::new();
    let n = reader.lock().await.read_line(&mut line).await?;
    if n == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim_end_matches(['\n', '\r']).to_string()))
}

/// Buffers the client's forwarded stdin bytes and yields whole lines.
#[cfg(feature = "authentication")]
struct DaemonStdin {
    rx: mpsc::UnboundedReceiver<Vec<u8>>,
    buf: Vec<u8>,
    eof: bool,
}

#[cfg(feature = "authentication")]
impl DaemonStdin {
    /// Yields the next whole line, returning `Ok(None)` once the client's stdin is
    /// closed and fully consumed so callers can detect EOF.
    async fn read_line_opt(&mut self) -> std::io::Result<Option<String>> {
        loop {
            if let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = self.buf.drain(..=pos).collect();
                return Ok(Some(
                    String::from_utf8_lossy(&line)
                        .trim_end_matches(['\n', '\r'])
                        .to_string(),
                ));
            }
            if self.eof {
                if self.buf.is_empty() {
                    return Ok(None);
                }
                let rest = String::from_utf8_lossy(&self.buf).trim().to_string();
                self.buf.clear();
                return Ok(Some(rest));
            }
            match self.rx.recv().await {
                Some(chunk) => self.buf.extend_from_slice(&chunk),
                None => self.eof = true,
            }
        }
    }
}

/// `println!`-alike that routes through the active output context.
#[macro_export]
macro_rules! cli_println {
    () => { $crate::output::write($crate::output::Stream::Stdout, "\n") };
    ($($arg:tt)*) => {
        $crate::output::write($crate::output::Stream::Stdout, &format!("{}\n", format_args!($($arg)*)))
    };
}

/// `print!`-alike that routes through the active output context.
#[macro_export]
macro_rules! cli_print {
    ($($arg:tt)*) => {
        $crate::output::write($crate::output::Stream::Stdout, &format!("{}", format_args!($($arg)*)))
    };
}

/// `eprintln!`-alike that routes through the active output context.
#[macro_export]
macro_rules! cli_eprintln {
    () => { $crate::output::write($crate::output::Stream::Stderr, "\n") };
    ($($arg:tt)*) => {
        $crate::output::write($crate::output::Stream::Stderr, &format!("{}\n", format_args!($($arg)*)))
    };
}

/// `eprint!`-alike that routes through the active output context.
#[macro_export]
macro_rules! cli_eprint {
    ($($arg:tt)*) => {
        $crate::output::write($crate::output::Stream::Stderr, &format!("{}", format_args!($($arg)*)))
    };
}

#[cfg(test)]
mod tests;
