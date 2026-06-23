//! wslfile-core — core logic for WSL file operations.
//!
//! Responsibility: classify paths selected on the Windows side into
//! (distro + Linux path), then dispatch commands via
//! `wsl.exe -d <distro> -e bash -lc '<script>' _ <args...>`.
//! All the "hard parts" (path/distro/quoting/missing-package handling/safe
//! deletion/streaming progress) are centralized here, shared by the CLI /
//! Tauri GUI / future COM DLL.

pub mod ops;
pub mod path;
pub mod run;
pub mod wsl;

/// Unified error type (zero external dependencies).
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub use path::{classify, split_parent_base, Origin, Resolved};
pub use run::{execute, OpEvent, Plan};
