//! wslfile-shell — Frontend D: in-process COM handler for the Win11 top-level context menu.
//!
//! Packaged as a self-signed sparse MSIX, it appears at the "first level" of the
//! Win11 modern (streamlined) context menu.
//! One CLSID per context (file / folder / background); each returns the flat leaf list for that context.
//! On Invoke we merely `CreateProcessW` to launch `wslfile-gui.exe <op> <path...>`; no heavy work inside explorer.
//!
//! WARNING: this DLL is loaded into explorer.exe. It is compiled with panic="unwind"
//!   (see Cargo.toml standalone workspace), and every COM boundary wraps catch_unwind to convert
//!   into an HRESULT, ensuring a panic cannot kill explorer.
//!   The code is also written on a "no-panic path" principle (no unwrap/expect/out-of-bounds indexing).

#![allow(non_snake_case, non_upper_case_globals)]

mod i18n;
mod menu;

use core::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;

use menu::Node;

// ── CLSIDs for the three contexts (must match AppxManifest.xml com:Class Id / desktop5:Verb Clsid) ──
const CLSID_FILES: GUID = GUID::from_u128(0x4e3730c5_2e93_4298_99a0_61a0385c0e59);
const CLSID_DIR: GUID = GUID::from_u128(0x71ebc8d3_ea03_4e99_813c_176724e0f079);
const CLSID_BG: GUID = GUID::from_u128(0x7a084eb9_0521_4383_93de_b73b8ff20439);

// ── catch_unwind boundary guard (effective under panic="unwind"; converts to E_FAIL, explorer survives) ──
#[inline]
fn guard<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err(E_FAIL.into()))
}

// ===========================================================================
//  IExplorerCommand: one Command wraps one menu::Node (root or leaf).
// ===========================================================================
#[windows_implement::implement(IExplorerCommand)]
struct Command {
    node: Node,
}

impl IExplorerCommand_Impl for Command_Impl {
    fn GetTitle(&self, _items: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        guard(|| {
            let lang = i18n::current_lang();
            let text = i18n::menu_label(lang, self.node.key);
            let wide: Vec<u16> = text.encode_utf16().chain(core::iter::once(0)).collect();
            // SHStrDupW copies the string via CoTaskMemAlloc; the shell is responsible for freeing it.
            unsafe { SHStrDupW(PCWSTR(wide.as_ptr())) }
        })
    }

    fn GetIcon(&self, _items: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        guard(|| {
            // Return the matching icon resource string "<dir>\<name>.ico,0" next to the DLL, per operation.
            let ico = match self.node.op {
                "tarzstfast" | "tarzst" | "tarzstmax" | "targz" | "tarxz" => "tar.ico,0",
                "extract" | "extractto" => "untar.ico,0",
                _ => "wslFile.ico,0",
            };
            let s = sibling_wide(ico)?;
            unsafe { SHStrDupW(PCWSTR(s.as_ptr())) }
        })
    }

    fn GetToolTip(&self, _items: Ref<'_, IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(GUID::zeroed())
    }

    fn GetState(&self, _items: Ref<'_, IShellItemArray>, _slow: BOOL) -> Result<u32> {
        Ok(ECS_ENABLED.0 as u32)
    }

    fn GetFlags(&self) -> Result<u32> {
        if !self.node.children.is_empty() {
            Ok(ECF_HASSUBCOMMANDS.0 as u32) // root: expand submenu
        } else {
            let mut f = ECF_DEFAULT.0;
            if self.node.sep_before {
                f |= ECF_SEPARATORBEFORE.0;
            }
            Ok(f as u32)
        }
    }

    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        guard(|| {
            if self.node.children.is_empty() {
                return Err(E_NOTIMPL.into());
            }
            let items: Vec<IExplorerCommand> = self
                .node
                .children
                .iter()
                .map(|c| Command { node: *c }.into())
                .collect();
            let e: IEnumExplorerCommand = SubEnum { items, idx: AtomicUsize::new(0) }.into();
            Ok(e)
        })
    }

    fn Invoke(&self, items: Ref<'_, IShellItemArray>, _ctx: Ref<'_, IBindCtx>) -> Result<()> {
        guard(|| {
            if self.node.op.is_empty() {
                return Ok(()); // pure root, nothing to execute
            }
            let paths = collect_paths(items.as_ref());
            launch_gui(self.node.op, &paths)
        })
    }
}

// ===========================================================================
//  IEnumExplorerCommand: enumerate subcommands (custom implementation).
// ===========================================================================
#[windows_implement::implement(IEnumExplorerCommand)]
struct SubEnum {
    items: Vec<IExplorerCommand>,
    idx: AtomicUsize,
}

impl IEnumExplorerCommand_Impl for SubEnum_Impl {
    // Next returns a "raw" HRESULT (not Result); parameters are raw pointers.
    fn Next(&self, celt: u32, puicommand: *mut Option<IExplorerCommand>, pcelt: *mut u32) -> HRESULT {
        let res = catch_unwind(AssertUnwindSafe(|| {
            let mut written = 0u32;
            let mut i = self.idx.load(Ordering::SeqCst);
            unsafe {
                while written < celt && i < self.items.len() {
                    *puicommand.add(written as usize) = Some(self.items[i].clone());
                    written += 1;
                    i += 1;
                }
            }
            self.idx.store(i, Ordering::SeqCst);
            written
        }));
        match res {
            Ok(written) => {
                if !pcelt.is_null() {
                    unsafe { *pcelt = written };
                }
                if written == celt {
                    S_OK
                } else {
                    S_FALSE
                }
            }
            Err(_) => E_FAIL,
        }
    }

    fn Skip(&self, celt: u32) -> Result<()> {
        self.idx.fetch_add(celt as usize, Ordering::SeqCst);
        Ok(())
    }

    fn Reset(&self) -> Result<()> {
        self.idx.store(0, Ordering::SeqCst);
        Ok(())
    }

    fn Clone(&self) -> Result<IEnumExplorerCommand> {
        guard(|| {
            let e: IEnumExplorerCommand = SubEnum {
                items: self.items.clone(),
                idx: AtomicUsize::new(self.idx.load(Ordering::SeqCst)),
            }
            .into();
            Ok(e)
        })
    }
}

// ===========================================================================
//  Helpers: IShellItemArray → paths; launch GUI.
// ===========================================================================
fn collect_paths(items: Option<&IShellItemArray>) -> Vec<String> {
    let mut out = Vec::new();
    let Some(arr) = items else { return out };
    unsafe {
        let Ok(count) = arr.GetCount() else { return out };
        for i in 0..count {
            let Ok(item) = arr.GetItemAt(i) else { continue };
            let Ok(pw) = item.GetDisplayName(SIGDN_FILESYSPATH) else { continue };
            if !pw.is_null() {
                if let Ok(s) = pw.to_string() {
                    out.push(s);
                }
                CoTaskMemFree(Some(pw.0 as *const c_void)); // we own this PWSTR
            }
        }
    }
    out
}

// Use the address of a function within this DLL to look up the HMODULE, deriving the absolute path of wslfile-gui.exe next to the DLL.
extern "system" fn module_anchor() {}

/// Directory containing this DLL (with trailing backslash), without NUL.
fn module_dir_wide() -> Result<Vec<u16>> {
    unsafe {
        let mut hmod = HMODULE::default();
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(module_anchor as *const u16),
            &mut hmod,
        )?;
        let mut cap = MAX_PATH as usize;
        loop {
            let mut buf = vec![0u16; cap];
            let len = GetModuleFileNameW(Some(hmod), &mut buf) as usize;
            if len == 0 {
                return Err(Error::from_thread());
            }
            if len == cap && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
                cap *= 2;
                continue;
            }
            buf.truncate(len);
            match buf.iter().rposition(|&c| c == b'\\' as u16) {
                Some(slash) => buf.truncate(slash + 1), // keep trailing backslash
                None => buf.clear(),
            }
            return Ok(buf);
        }
    }
}

/// DLL directory + name, NUL-terminated (for use as a PCWSTR).
fn sibling_wide(name: &str) -> Result<Vec<u16>> {
    let mut buf = module_dir_wide()?;
    buf.extend(name.encode_utf16());
    buf.push(0);
    Ok(buf)
}

fn gui_exe_path() -> Result<Vec<u16>> {
    sibling_wide("wslfile-gui.exe")
}

/// Quote a single argument per CommandLineToArgvW rules (panic-free).
fn append_quoted(cmd: &mut Vec<u16>, arg: &str) {
    let needs = arg.is_empty() || arg.chars().any(|c| c == ' ' || c == '\t' || c == '"');
    if !needs {
        cmd.extend(arg.encode_utf16());
        return;
    }
    cmd.push(b'"' as u16);
    let mut backslashes = 0usize;
    for c in arg.chars() {
        match c {
            '\\' => {
                backslashes += 1;
                cmd.push(b'\\' as u16);
            }
            '"' => {
                for _ in 0..backslashes {
                    cmd.push(b'\\' as u16);
                }
                backslashes = 0;
                cmd.push(b'\\' as u16);
                cmd.push(b'"' as u16);
            }
            _ => {
                backslashes = 0;
                let mut b = [0u16; 2];
                cmd.extend_from_slice(c.encode_utf16(&mut b));
            }
        }
    }
    for _ in 0..backslashes {
        cmd.push(b'\\' as u16);
    }
    cmd.push(b'"' as u16);
}

fn launch_gui(op: &str, paths: &[String]) -> Result<()> {
    let exe = gui_exe_path()?; // NUL-terminated wide string

    let mut cmd: Vec<u16> = Vec::with_capacity(256);
    // argv[0] = quoted exe path (drop the trailing NUL before quoting)
    append_quoted(&mut cmd, &String::from_utf16_lossy(&exe[..exe.len().saturating_sub(1)]));
    cmd.push(b' ' as u16);
    append_quoted(&mut cmd, op);
    for p in paths {
        cmd.push(b' ' as u16);
        append_quoted(&mut cmd, p);
    }
    cmd.push(0); // CreateProcessW's lpCommandLine must be writable and NUL-terminated

    unsafe {
        let si = STARTUPINFOW {
            cb: core::mem::size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut pi = PROCESS_INFORMATION::default();
        CreateProcessW(
            PCWSTR(exe.as_ptr()),          // lpApplicationName (full path, most robust)
            Some(PWSTR(cmd.as_mut_ptr())), // lpCommandLine (writable)
            None,                          // lpProcessAttributes
            None,                          // lpThreadAttributes
            false,                         // bInheritHandles
            PROCESS_CREATION_FLAGS(0),     // dwCreationFlags
            None,                          // lpEnvironment
            PCWSTR::null(),                // lpCurrentDirectory
            &si,
            &mut pi,
        )?;
        if !pi.hThread.is_invalid() {
            let _ = CloseHandle(pi.hThread);
        }
        if !pi.hProcess.is_invalid() {
            let _ = CloseHandle(pi.hProcess);
        }
    }
    Ok(())
}

// ===========================================================================
//  Class factory + DLL exports.
// ===========================================================================
#[windows_implement::implement(IClassFactory)]
struct Factory {
    root: Node,
}

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<'_, IUnknown>,
        iid: *const GUID,
        object: *mut *mut c_void,
    ) -> Result<()> {
        guard(|| {
            if object.is_null() {
                return Err(E_POINTER.into());
            }
            unsafe { *object = core::ptr::null_mut() };
            if !outer.is_null() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            let cmd: IExplorerCommand = Command { node: self.root }.into();
            // QueryInterface writes into object (AddRef); cmd releases its own ref when it goes out of scope.
            unsafe { cmd.query(iid, object).ok() }
        })
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}

#[no_mangle]
extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let res = catch_unwind(|| unsafe {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = core::ptr::null_mut();
        let clsid = match rclsid.as_ref() {
            Some(g) => *g,
            None => return E_POINTER,
        };
        let root = if clsid == CLSID_FILES {
            menu::ROOT_FILES
        } else if clsid == CLSID_DIR {
            menu::ROOT_DIR
        } else if clsid == CLSID_BG {
            menu::ROOT_BG
        } else {
            return CLASS_E_CLASSNOTAVAILABLE;
        };
        let factory: IClassFactory = Factory { root }.into();
        // QI to the caller (AddRef); factory releases the ref from construction when it goes out of scope.
        factory.query(riid, ppv)
    });
    res.unwrap_or(E_FAIL)
}

#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    // shell context-menu handler: return S_FALSE (never unload on our own); managed by the explorer process lifecycle.
    // Restart explorer before rebuilding the DLL to release the file lock (build-msix.ps1 handles this).
    S_FALSE
}
