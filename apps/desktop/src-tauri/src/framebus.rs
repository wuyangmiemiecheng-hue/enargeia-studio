//! Read a complete RGBA frame from the paired Blender process on Windows.
//! Python is the only producer. The mutex protects both header and pixels.
//! None asks native::frame to use the atomic-file fallback.
use anyhow::{ensure, Result};
use std::path::Path;
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::{CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::{
            Memory::{
                MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_READ,
                MEMORY_MAPPED_VIEW_ADDRESS,
            },
            Threading::{
                OpenMutexW, ReleaseMutex, WaitForSingleObject, MUTEX_MODIFY_STATE,
                SYNCHRONIZATION_ACCESS_RIGHTS,
            },
        },
    },
};

const CAPACITY: usize = 64 * 1024 * 1024;
pub const HEADER: usize = 648;
const SYNCHRONIZE: SYNCHRONIZATION_ACCESS_RIGHTS = SYNCHRONIZATION_ACCESS_RIGHTS(0x00100000);

struct AutoClose(HANDLE);
impl Drop for AutoClose {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

struct MutexGuard(HANDLE);
impl Drop for MutexGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.0);
        }
    }
}

struct ReadView(MEMORY_MAPPED_VIEW_ADDRESS);
impl Drop for ReadView {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.0);
        }
    }
}

pub fn read(dir: &Path, view: &str, generation: u32) -> Result<Option<Vec<u8>>> {
    ensure!(matches!(view, "scene" | "camera"), "Invalid view");
    let Some(session) = dir.file_name().and_then(|x| x.to_str()) else {
        return Ok(None);
    };
    if !session
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Ok(None);
    }
    let name = format!(r"Local\WB.{session}.{view}");
    // SAFETY: session and view are constrained, handles come from Open*,
    // mapped length is requested from the OS, access is read-only while
    // holding the cross-process mutex. No mapped references escape this scope.
    unsafe {
        let Ok(raw) = OpenMutexW(
            SYNCHRONIZE | MUTEX_MODIFY_STATE,
            false,
            &HSTRING::from(format!("{name}.lock")),
        ) else {
            return Ok(None);
        };
        let lock = AutoClose(raw);
        let wait = WaitForSingleObject(lock.0, 4);
        if wait == WAIT_TIMEOUT {
            return Ok(Some(Vec::new()));
        }
        ensure!(
            wait == WAIT_OBJECT_0 || wait == WAIT_ABANDONED,
            "Cannot read viewport"
        );
        let _guard = MutexGuard(lock.0);
        if wait == WAIT_ABANDONED {
            return Ok(None);
        }
        let Ok(raw) = OpenFileMappingW(FILE_MAP_READ.0, false, &HSTRING::from(name)) else {
            return Ok(None);
        };
        let mapping = AutoClose(raw);
        let address = MapViewOfFile(mapping.0, FILE_MAP_READ, 0, 0, CAPACITY);
        ensure!(!address.Value.is_null(), "Invalid shared viewport size");
        let ptr = address.Value.cast::<u8>();
        let _mapped = ReadView(address);
        let header = std::slice::from_raw_parts(ptr, HEADER);
        let word = |offset| u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap());
        let sequence = word(0);
        if sequence <= generation {
            return Ok(Some(Vec::new()));
        }
        ensure!(&header[16..20] == b"WB03", "Viewport protocol mismatch");
        let (w, h) = (word(4), word(8));
        ensure!(
            (1..=16384).contains(&w) && (1..=16384).contains(&h),
            "Bad viewport header"
        );
        let length = HEADER + 4 * w as usize * h as usize;
        ensure!(length <= CAPACITY, "Viewport exceeds mapped frame");
        Ok(Some(std::slice::from_raw_parts(ptr, length).to_vec()))
    }
}

/// An auto-reset event from Blender reduces Windows timer jitter. The event is
/// only a wake-up hint. The caller still verifies the response and packet.
pub fn wait_ready(session: &str, fallback_ms: u64) {
    use windows::Win32::System::Threading::OpenEventW;
    let name = HSTRING::from(format!(r"Local\WB.{session}.ready"));
    // SAFETY: access is SYNCHRONIZE only and AutoClose owns the handle.
    unsafe {
        if let Ok(event) = OpenEventW(SYNCHRONIZE, false, &name) {
            let handle = AutoClose(event);
            let _ = WaitForSingleObject(handle.0, 8);
            return;
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(fallback_ms));
}
