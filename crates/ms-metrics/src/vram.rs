//! Best-effort, panic-free GPU VRAM usage probe.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const PROBE_TIMEOUT: Duration = Duration::from_millis(500);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Set once `nvidia-smi` is found to be missing so subsequent ticks avoid PATH lookups.
static NVIDIA_SMI_UNAVAILABLE: AtomicBool = AtomicBool::new(false);

/// Parses the stdout of `nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits`.
///
/// Multi-GPU systems report one value per line; valid finite, non-negative values are summed
/// to represent total GPU VRAM used in megabytes (MiB). Empty lines, `N/A`, `[Not Supported]`,
/// negative numbers, non-finite values, and arbitrary garbage are ignored. Returns `None` if no
/// valid numeric reading is present.
pub fn parse_nvidia_smi_used_mb(output: &str) -> Option<f64> {
    let mut sum = 0.0;
    let mut found = false;

    for raw in output.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("n/a") || lower.contains("not supported") {
            continue;
        }
        let Ok(mb) = trimmed.parse::<f64>() else {
            continue;
        };
        if !mb.is_finite() || mb < 0.0 {
            continue;
        }
        sum += mb;
        found = true;
    }

    found.then_some(sum)
}

/// Best-effort probe for currently used GPU VRAM in megabytes.
///
/// Queries `nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits` with a short
/// timeout. Returns `None` cleanly on headless/non-NVIDIA/unsupported systems without panicking
/// or blocking indefinitely.
pub fn probe_used_vram_mb() -> Option<f64> {
    if NVIDIA_SMI_UNAVAILABLE.load(Ordering::Relaxed) {
        return None;
    }

    let mut cmd = Command::new("nvidia-smi");
    cmd.args(["--query-gpu=memory.used", "--format=csv,noheader,nounits"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            if err.kind() == std::io::ErrorKind::NotFound {
                NVIDIA_SMI_UNAVAILABLE.store(true, Ordering::Relaxed);
            }
            return None;
        }
    };

    let deadline = Instant::now() + PROBE_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                thread::sleep(POLL_INTERVAL);
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };

    if !status.success() {
        return None;
    }

    let mut stdout = child.stdout.take()?;
    let mut output = String::new();
    if stdout.read_to_string(&mut output).is_err() {
        return None;
    }
    parse_nvidia_smi_used_mb(&output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_gpu_integer_and_float() {
        assert_eq!(parse_nvidia_smi_used_mb("2048\n"), Some(2048.0));
        assert_eq!(parse_nvidia_smi_used_mb("  1536.5  \r\n"), Some(1536.5));
        assert_eq!(parse_nvidia_smi_used_mb("0\n"), Some(0.0));
    }

    #[test]
    fn sums_multiple_gpus() {
        assert_eq!(parse_nvidia_smi_used_mb("1024\n2048\n"), Some(3072.0));
        assert_eq!(
            parse_nvidia_smi_used_mb("512\r\n128\r\n256\r\n"),
            Some(896.0)
        );
    }

    #[test]
    fn ignores_na_and_unsupported_lines() {
        assert_eq!(parse_nvidia_smi_used_mb("N/A\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("[N/A]\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("[Not Supported]\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("1024\nN/A\n"), Some(1024.0));
    }

    #[test]
    fn rejects_empty_garbage_negative_and_non_finite() {
        assert_eq!(parse_nvidia_smi_used_mb(""), None);
        assert_eq!(parse_nvidia_smi_used_mb("   \n\t\r\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("error: driver failed\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("-512\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("NaN\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("inf\n"), None);
        assert_eq!(parse_nvidia_smi_used_mb("garbage\n256\n-10\n"), Some(256.0));
    }

    #[test]
    fn probe_never_panics() {
        if let Some(mb) = probe_used_vram_mb() {
            assert!(mb.is_finite() && mb >= 0.0);
        }
    }
}
