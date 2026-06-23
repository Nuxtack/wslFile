//! Path classification and Windows→Linux conversion.
//!
//! Hard rules (from design report §3.1):
//! - WSL-UNC (`\\wsl.localhost\<distro>\...` or `\\wsl$\<distro>\...`):
//!   **parse out the distro ourselves**, then convert the remaining string
//!   to a Linux path. **Never** use `wslpath` to resolve WSL-UNC paths
//!   (cross-distro it silently returns the wrong path).
//! - Drive paths (`C:\...`): manually map to `/mnt/<drive>/...` (default
//!   automountRoot=/mnt).

use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// Inside some WSL distro's filesystem (\\wsl.localhost\<distro>\...).
    WslFs,
    /// On a regular Windows drive (C:\...), mapped to /mnt/<drive> via drvfs.
    Drive,
}

#[derive(Debug, Clone)]
pub struct Resolved {
    /// Which distro to run in; None = use the WSL default distro (drive paths use this, decision 2).
    pub distro: Option<String>,
    /// Absolute Linux path (trailing slash stripped, except the root directory).
    pub linux_path: String,
    pub origin: Origin,
    /// Original Windows path (for display/debugging).
    pub original: String,
}

/// Classify a Windows path into a `Resolved`.
pub fn classify(win_path: &str) -> Result<Resolved> {
    let p = win_path.trim();
    if p.is_empty() {
        return Err("Empty path".into());
    }
    if let Some(r) = parse_wsl_unc(p) {
        return Ok(r);
    }
    if let Some(r) = parse_drive(p) {
        return Ok(r);
    }
    Err(format!("Unrecognized path (neither a WSL UNC nor a drive path): {p}").into())
}

/// Parse `\\wsl.localhost\<distro>\<rest>` or `\\wsl$\<distro>\<rest>` (accepts forward/back slashes).
fn parse_wsl_unc(p: &str) -> Option<Resolved> {
    // Always convert to backslashes to make prefix matching easier.
    let s = p.replace('/', "\\");
    let lower = s.to_ascii_lowercase();
    let prefix_len = if lower.starts_with("\\\\wsl.localhost\\") {
        "\\\\wsl.localhost\\".len()
    } else if lower.starts_with("\\\\wsl$\\") {
        "\\\\wsl$\\".len()
    } else {
        return None;
    };
    let rest = &s[prefix_len..]; // "<distro>\<remainder...>"
    let mut it = rest.splitn(2, '\\');
    let distro = it.next()?.to_string();
    if distro.is_empty() {
        return None;
    }
    let remainder = it.next().unwrap_or("");
    let linux_path = if remainder.is_empty() {
        "/".to_string()
    } else {
        let mut lp = String::from("/");
        lp.push_str(&remainder.replace('\\', "/"));
        normalize_trailing(&lp)
    };
    Some(Resolved {
        distro: Some(distro),
        linux_path,
        origin: Origin::WslFs,
        original: p.to_string(),
    })
}

/// Parse `C:\...` → `/mnt/c/...`.
fn parse_drive(p: &str) -> Option<Resolved> {
    let b = p.as_bytes();
    if b.len() >= 2 && b[1] == b':' && (b[0] as char).is_ascii_alphabetic() {
        let drive = (b[0] as char).to_ascii_lowercase();
        let rest = &p[2..];
        let rest = rest.trim_start_matches(['\\', '/']);
        let linux_path = if rest.is_empty() {
            format!("/mnt/{drive}")
        } else {
            normalize_trailing(&format!("/mnt/{drive}/{}", rest.replace('\\', "/")))
        };
        return Some(Resolved {
            distro: None,
            linux_path,
            origin: Origin::Drive,
            original: p.to_string(),
        });
    }
    None
}

/// Strip the trailing slash (the root "/" is preserved).
fn normalize_trailing(p: &str) -> String {
    let t = p.trim_end_matches('/');
    if t.is_empty() {
        "/".to_string()
    } else {
        t.to_string()
    }
}

/// Split an absolute Linux path into (parent directory, base name).
pub fn split_parent_base(linux: &str) -> (String, String) {
    let trimmed = linux.trim_end_matches('/');
    if trimmed.is_empty() {
        return ("/".into(), "/".into());
    }
    match trimmed.rfind('/') {
        Some(0) => ("/".into(), trimmed[1..].into()),
        Some(i) => (trimmed[..i].into(), trimmed[i + 1..].into()),
        None => (".".into(), trimmed.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wsl_localhost() {
        let r = classify(r"\\wsl.localhost\Ubuntu\home\yuan\x").unwrap();
        assert_eq!(r.distro.as_deref(), Some("Ubuntu"));
        assert_eq!(r.linux_path, "/home/yuan/x");
        assert_eq!(r.origin, Origin::WslFs);
    }

    #[test]
    fn wsl_dollar_legacy() {
        let r = classify(r"\\wsl$\kali-linux\tmp\a b").unwrap();
        assert_eq!(r.distro.as_deref(), Some("kali-linux"));
        assert_eq!(r.linux_path, "/tmp/a b");
    }

    #[test]
    fn wsl_root() {
        let r = classify(r"\\wsl.localhost\Ubuntu-26.04").unwrap();
        assert_eq!(r.distro.as_deref(), Some("Ubuntu-26.04"));
        assert_eq!(r.linux_path, "/");
    }

    #[test]
    fn drive_path() {
        let r = classify(r"C:\Users\Yuanpro\a.txt").unwrap();
        assert_eq!(r.distro, None);
        assert_eq!(r.linux_path, "/mnt/c/Users/Yuanpro/a.txt");
        assert_eq!(r.origin, Origin::Drive);
    }

    #[test]
    fn drive_root() {
        let r = classify(r"E:\").unwrap();
        assert_eq!(r.linux_path, "/mnt/e");
    }

    #[test]
    fn forward_slash_unc() {
        let r = classify("//wsl.localhost/Ubuntu/home/x/").unwrap();
        assert_eq!(r.distro.as_deref(), Some("Ubuntu"));
        assert_eq!(r.linux_path, "/home/x");
    }

    #[test]
    fn split() {
        assert_eq!(split_parent_base("/home/yuan/x"), ("/home/yuan".into(), "x".into()));
        assert_eq!(split_parent_base("/home"), ("/".into(), "home".into()));
        assert_eq!(split_parent_base("/tmp/wsltest/real"), ("/tmp/wsltest".into(), "real".into()));
    }

    #[test]
    fn reject_garbage() {
        assert!(classify(r"\\server\share\x").is_err());
    }
}
