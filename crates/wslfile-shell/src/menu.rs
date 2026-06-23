//! Menu data model (pure data, no Windows dependency).
//!
//! WARNING: hard limit (verified on Win11 24H2): IExplorerCommand supports only **one** level of cascade.
//! A second-level submenu (a subcommand that itself has subcommands) is **dropped entirely** by Explorer
//! (even the item itself is not shown) — it does not appear-but-fail-to-expand. Official docs: IExplorerCommand::EnumSubCommands Remarks
//! "Subcommands which themselves have subcommands are not supported by Windows Explorer."
//! → therefore the 5 compression levels **must be flattened** into the first level (only Frontend A's registry menu can nest).
//! Group them with the `sep_before` flag, placing the 5 compression items at the top as one group (labels already include the word "compress").
//!
//! Each context (file / folder / folder background) has a different leaf list, mapped to a different CLSID by the manifest.

/// Menu node: root (non-empty children, empty op) or leaf (empty children, op is a verb).
/// Note: due to the single-level limit, a leaf must never have children.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// i18n menu key (see i18n.rs / the menu.* section of the locales JSON).
    pub key: &'static str,
    /// argv[1] verb passed to `wslfile-gui.exe`; root is "" (expand only, do not execute).
    pub op: &'static str,
    /// Whether to insert a separator before this item (ECF_SEPARATORBEFORE).
    pub sep_before: bool,
    /// Child nodes; only root is non-empty.
    pub children: &'static [Node],
}

const fn leaf(key: &'static str, op: &'static str, sep_before: bool) -> Node {
    Node { key, op, sep_before, children: &[] }
}

// The 5 compression levels (flattened to the top as one group).
const C_FAST: Node = leaf("zstFast", "tarzstfast", false);
const C_NORM: Node = leaf("zstNormal", "tarzst", false);
const C_MAX: Node = leaf("zstMax", "tarzstmax", false);
const C_GZ: Node = leaf("gz", "targz", false);
const C_XZ: Node = leaf("xz", "tarxz", false);

/// Files (item type `*`): 5 compress → extract / extract to… / shell / cppath → copy / cut → chmodx / rmforce.
const FILES_LEAVES: &[Node] = &[
    C_FAST, C_NORM, C_MAX, C_GZ, C_XZ,
    leaf("extract", "extract", true),
    leaf("extractTo", "extractto", false),
    leaf("shell", "shell", false),
    leaf("cppath", "cppath", false),
    leaf("copy", "copy", true),
    leaf("cut", "cut", false),
    leaf("chmodx", "chmodx", true),
    leaf("rmforce", "rmforce", false),
];

/// Folder (`Directory`): same as files, plus paste.
const DIR_LEAVES: &[Node] = &[
    C_FAST, C_NORM, C_MAX, C_GZ, C_XZ,
    leaf("extract", "extract", true),
    leaf("extractTo", "extractto", false),
    leaf("shell", "shell", false),
    leaf("cppath", "cppath", false),
    leaf("copy", "copy", true),
    leaf("cut", "cut", false),
    leaf("paste", "paste", false),
    leaf("chmodx", "chmodx", true),
    leaf("rmforce", "rmforce", false),
];

/// Folder background (`Directory\Background`): 5 compress (compress the current folder) / shell / cppath / paste.
const BG_LEAVES: &[Node] = &[
    C_FAST, C_NORM, C_MAX, C_GZ, C_XZ,
    leaf("shell", "shell", true),
    leaf("cppath", "cppath", false),
    leaf("paste", "paste", true),
];

/// Root nodes for the three contexts (title is always menu.root = "wslFile").
pub const ROOT_FILES: Node = Node { key: "root", op: "", sep_before: false, children: FILES_LEAVES };
pub const ROOT_DIR: Node = Node { key: "root", op: "", sep_before: false, children: DIR_LEAVES };
pub const ROOT_BG: Node = Node { key: "root", op: "", sep_before: false, children: BG_LEAVES };

#[cfg(test)]
mod tests {
    use super::*;

    fn ops(n: &Node) -> Vec<&str> {
        n.children.iter().map(|c| c.op).collect()
    }

    #[test]
    fn single_level_only() {
        // Due to Explorer's single-level limit: everything under root is a leaf, and a leaf must not have children.
        for root in [ROOT_FILES, ROOT_DIR, ROOT_BG] {
            assert!(root.op.is_empty() && !root.children.is_empty());
            for leaf in root.children {
                assert!(leaf.children.is_empty(), "leaf {} must not have children (2nd-level cascade is dropped by Explorer)", leaf.key);
                assert!(!leaf.op.is_empty(), "leaf {} needs an op", leaf.key);
            }
        }
    }

    #[test]
    fn compress_five_flat_in_all_contexts() {
        for root in [ROOT_FILES, ROOT_DIR, ROOT_BG] {
            for op in ["tarzstfast", "tarzst", "tarzstmax", "targz", "tarxz"] {
                assert!(ops(&root).contains(&op), "missing {op}");
            }
        }
    }

    #[test]
    fn files_has_extract_and_extractto_no_paste() {
        let o = ops(&ROOT_FILES);
        assert!(o.contains(&"extract") && o.contains(&"extractto"));
        assert!(!o.contains(&"paste"));
    }

    #[test]
    fn dir_has_paste_and_extractto() {
        let o = ops(&ROOT_DIR);
        assert!(o.contains(&"paste") && o.contains(&"extractto"));
    }

    #[test]
    fn background_is_reduced() {
        let o = ops(&ROOT_BG);
        assert!(o.contains(&"shell") && o.contains(&"paste") && o.contains(&"cppath"));
        for forbidden in ["extract", "extractto", "copy", "cut", "chmodx", "rmforce"] {
            assert!(!o.contains(&forbidden), "background must not have {forbidden}");
        }
    }
}
