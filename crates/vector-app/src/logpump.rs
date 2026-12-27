//! A desktop or a shell may keep stdout and stderr in a file with no size limit, and a library
//! stuck in a loop writes there by the gigabyte. Such a file is fed through a second process of
//! ours which rations it (see `loglimit`): it outlives a crash, so the last lines still land,
//! and serves whatever inherited the streams.

use crate::loglimit::{Limiter, Limits};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::process::{Command, Stdio};
use std::time::Instant;

const FLAG: &str = "--log-pump";

const LIMITS: Limits = Limits { burst: 4 << 20, rate: 4 << 10, total: 32 << 20, line: 4 << 10 };

/// Whether this process was started as the pump; if so it has done its work on return.
pub fn run_if_asked() -> bool {
    if std::env::args_os().nth(1).is_none_or(|a| a != FLAG) {
        return false;
    }
    // A logout or Ctrl+C reaches the pump with the app: it leaves once the writers have.
    // SAFETY: ignoring a signal installs no handler; the name is a NUL-terminated literal.
    unsafe {
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            libc::signal(signal, libc::SIG_IGN);
        }
        #[cfg(target_os = "linux")]
        libc::prctl(libc::PR_SET_NAME, c"vector-log".as_ptr());
    }
    pump(std::io::stdin().lock(), std::io::stderr().lock());
    true
}

/// Lines from `from` to `to` until every writer is gone.
fn pump(mut from: impl Read, mut to: impl Write) {
    let mut limiter = Limiter::new(LIMITS, Instant::now());
    let (mut chunk, mut line, mut out) = (vec![0; 64 << 10], Vec::new(), Vec::new());
    loop {
        let read = match from.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        let now = Instant::now();
        for piece in chunk[..read].split_inclusive(|&b| b == b'\n') {
            let (text, ended) = match piece.split_last() {
                Some((b'\n', text)) => (text, true),
                _ => (piece, false),
            };
            // A writer that never ends its line must not grow this one.
            line.extend_from_slice(&text[..text.len().min(LIMITS.line.saturating_sub(line.len()))]);
            if ended {
                limiter.push(&line, now, &mut out);
                line.clear();
            }
        }
        // A full disk fails the write: the pipe is still drained, so no writer ever blocks.
        let _ = to.write_all(&out);
        out.clear();
    }
    if !line.is_empty() {
        limiter.push(&line, Instant::now(), &mut out);
    }
    limiter.finish(&mut out);
    let _ = to.write_all(&out);
}

/// The file behind `fd`, if it is one.
fn file_of(fd: i32) -> Option<(u64, u64)> {
    // SAFETY: fstat only fills the zeroed struct it is given.
    let mut stat: libc::stat = unsafe { std::mem::zeroed() };
    let found = unsafe { libc::fstat(fd, &mut stat) } == 0;
    #[allow(clippy::unnecessary_cast)] // the field types differ between targets
    (found && stat.st_mode & libc::S_IFMT == libc::S_IFREG).then_some((stat.st_dev as u64, stat.st_ino as u64))
}

/// Starts a pump into what `fd` points at now, and returns the pipe to it.
fn start(fd: i32) -> Option<std::process::ChildStdin> {
    // SAFETY: a fresh duplicate, owned by the command from here on.
    let target = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 3) };
    if target < 0 {
        return None;
    }
    let target = unsafe { std::fs::File::from_raw_fd(target) };
    let mut child = Command::new(std::env::current_exe().ok()?)
        .arg(FLAG)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(target)
        .spawn()
        .ok()?;
    child.stdin.take()
}

/// Puts a pump between this process and any file its stdout or stderr go to. A terminal, the
/// journal (which limits itself) and /dev/null are left alone.
pub fn guard() {
    let (err, out) = (file_of(2), file_of(1));
    let mut shared = None;
    if let Some(file) = err {
        let Some(pipe) = start(2) else { return };
        // SAFETY: both descriptors are open; fd 2 takes its own copy of the pipe.
        unsafe { libc::dup2(pipe.as_raw_fd(), 2) };
        shared = Some((file, pipe));
    }
    let Some(file) = out else { return };
    let pipe = match shared {
        Some((err, pipe)) if err == file => Some(pipe),
        _ => start(1),
    };
    if let Some(pipe) = pipe {
        // SAFETY: as above, for fd 1.
        unsafe { libc::dup2(pipe.as_raw_fd(), 1) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same line without end, cut wherever a read falls.
    struct Flood {
        left: usize,
        at: usize,
    }

    impl Read for Flood {
        fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
            let line = b"[1 ERROR gpui_linux] Protocol error on object @0\n";
            let n = into.len().min(self.left);
            for to in &mut into[..n] {
                *to = line[self.at];
                self.at = (self.at + 1) % line.len();
            }
            self.left -= n;
            Ok(n)
        }
    }

    #[test]
    fn a_flood_of_one_error_leaves_a_few_lines() {
        let mut to = Vec::new();
        pump(Flood { left: 64 << 20, at: 0 }, &mut to);
        assert!(to.len() < 1024, "{} bytes", to.len());
    }

    #[test]
    fn lines_split_across_reads_and_one_without_an_end_arrive() {
        let mut to = Vec::new();
        pump(b"one\nt".chain(&b"wo\nlast"[..]), &mut to);
        assert_eq!(to, b"one\ntwo\nlast\n");
    }
}
