//! The login Keychain, which macOS keeps sealed under the user's login password. Items are made
//! and read through `/usr/bin/security`: the Keychain's partition list pins an item to the code
//! identity that made it, and an ad-hoc signed build gets a new identity at every update, so an
//! item Vector made itself would ask for the login password after each one. Apple's own tool
//! keeps one identity across Vector's updates; secrets cross its stdin and stdout, never argv.

use std::io::Write;
use std::process::{Command, Stdio};

use zeroize::Zeroizing;

const TOOL: &str = "/usr/bin/security";
/// `security`'s exit status for an item that is not there.
const NOT_FOUND: i32 = 44;

pub struct Keychain;

fn run(args: &[&str]) -> Result<std::process::Output, String> {
    Command::new(TOOL).args(args).stdin(Stdio::null()).output().map_err(|e| format!("{TOOL}: {e}")) // i18n-exempt: logged
}

impl super::SecretStore for Keychain {
    const NAME: &'static str = "keychain";

    fn get(&self, id: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
        let out = run(&["find-generic-password", "-s", super::SERVICE, "-a", id, "-w"])?;
        let stdout = Zeroizing::new(out.stdout);
        match out.status.code() {
            Some(0) => {}
            Some(NOT_FOUND) => return Ok(None),
            code => return Err(format!("find-generic-password: {code:?} {}", String::from_utf8_lossy(&out.stderr).trim())), // i18n-exempt: logged
        }
        let hex = std::str::from_utf8(&stdout).map_err(|_| "keychain secret is not text".to_string())?.trim(); // i18n-exempt: logged
        let bytes = vector_core::simd::hex::hex_string_to_bytes_checked(hex).ok_or("keychain secret is not hex")?; // i18n-exempt: logged
        Ok(Some(Zeroizing::new(bytes)))
    }

    fn put(&self, id: &str, secret: &[u8]) -> Result<bool, String> {
        let hex = Zeroizing::new(vector_core::simd::hex::bytes_to_hex_string(secret));
        // Interactive mode reads the command from stdin, keeping the secret out of the process list.
        let line = Zeroizing::new(format!(
            "add-generic-password -A -s \"{}\" -a \"{id}\" -l \"{}\" -w {}\n", // i18n-exempt: a security(1) command
            super::SERVICE,
            super::label(id),
            hex.as_str()
        ));
        let mut child = Command::new(TOOL)
            .arg("-i")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{TOOL}: {e}"))?; // i18n-exempt: logged
        let wrote = child.stdin.take().map(|mut s| s.write_all(line.as_bytes()));
        let out = child.wait_with_output().map_err(|e| format!("{TOOL}: {e}"))?; // i18n-exempt: logged
        if let Some(Err(e)) = wrote {
            return Err(format!("{TOOL} stdin: {e}")); // i18n-exempt: logged
        }
        // `-i` exits 0 whatever the command did: read back to learn which secret stands.
        match self.get(id)? {
            Some(stored) => Ok(stored.as_slice() == secret),
            None => Err(format!("add-generic-password: {}", String::from_utf8_lossy(&out.stderr).trim())), // i18n-exempt: logged
        }
    }

    fn delete(&self, id: &str) {
        match run(&["delete-generic-password", "-s", super::SERVICE, "-a", id]) {
            Ok(out) if out.status.success() || out.status.code() == Some(NOT_FOUND) => {}
            Ok(out) => vector_core::log_warn!("[Device protection] Keychain item not removed: {:?}", out.status.code()),
            Err(e) => vector_core::log_warn!("[Device protection] Keychain item not removed: {e}"),
        }
    }
}
