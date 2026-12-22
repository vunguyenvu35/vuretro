//! macOS only (ADR-011): the one place with `unsafe` in Play. Which Wine server a process holds
//! open is read from its descriptor list (`proc_pidinfo(PROC_PIDLISTFDS)`) and, for each file
//! descriptor, its path (`proc_pidfdinfo(PROC_PIDFDVNODEPATHINFO)`). Paths only: no file is
//! opened and nothing is read from one. Every failure gives `None` (not ours, fail closed).
//!
//! Sockets are not read: on the G-1 prefix (Sikarugir 10.0) `lsof` shows every Wine process's
//! server directory as regular files (`tmpmap-*`, type REG), and its Unix sockets carry no path
//! (`->0x...`). A process whose only tie is a socket would be "not ours".

use super::ServerDir;
use std::ffi::CStr;
use std::mem::size_of;
use std::os::raw::{c_char, c_int, c_void};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// `PROC_PIDFDVNODEPATHINFO` of `<sys/proc_info.h>` (not in the `libc` crate).
const PROC_PIDFDVNODEPATHINFO: c_int = 2;

// The layout of `struct vnode_fdinfowithpath` (`<sys/proc_info.h>`), 1200 bytes.
#[repr(C)]
struct ProcFileInfo {
    fi_openflags: u32,
    fi_status: u32,
    fi_offset: i64,
    fi_type: i32,
    fi_guardflags: u32,
}

#[repr(C)]
struct VinfoStat {
    vst_dev: u32,
    vst_mode: u16,
    vst_nlink: u16,
    vst_ino: u64,
    vst_uid: u32,
    vst_gid: u32,
    vst_times: [i64; 8],
    vst_size: i64,
    vst_blocks: i64,
    vst_blksize: i32,
    vst_flags: u32,
    vst_gen: u32,
    vst_rdev: u32,
    vst_qspare: [i64; 2],
}

#[repr(C)]
struct VnodeInfo {
    vi_stat: VinfoStat,
    vi_type: c_int,
    vi_pad: c_int,
    vi_fsid: [i32; 2],
}

#[repr(C)]
struct VnodeInfoPath {
    vip_vi: VnodeInfo,
    vip_path: [c_char; 1024],
}

#[repr(C)]
struct VnodeFdInfoWithPath {
    pfi: ProcFileInfo,
    pvip: VnodeInfoPath,
}

const _: () = assert!(size_of::<VnodeFdInfoWithPath>() == 1200);

/// The Wine server directory of `prefix`: `stat` of the folder and this user's ID.
pub(super) fn server_dir(prefix: &Path) -> Option<ServerDir> {
    let meta = std::fs::metadata(prefix).ok()?;
    // SAFETY: getuid has no preconditions and cannot fail.
    let uid = unsafe { libc::getuid() };
    Some(ServerDir::new(uid, meta.dev(), meta.ino()))
}

/// The paths of the files process `pid` holds open; `None` when its descriptor list cannot be read
/// (gone, or not this user's). A descriptor that closes while it is read is skipped.
pub(super) fn descriptor_paths(pid: u32) -> Option<Vec<PathBuf>> {
    let pid = c_int::try_from(pid).ok()?;
    let entry = size_of::<libc::proc_fdinfo>();
    // SAFETY: a null buffer of size 0 asks only for the size needed.
    let needed =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };
    if needed <= 0 {
        return None;
    }
    // room for descriptors opened since
    let count = needed as usize / entry + 32;
    let mut fds: Vec<libc::proc_fdinfo> = Vec::with_capacity(count);
    let bytes = c_int::try_from(count * entry).ok()?;
    // SAFETY: the buffer holds `count` entries, `bytes` long; the call writes at most that.
    let got = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDLISTFDS,
            0,
            fds.as_mut_ptr() as *mut c_void,
            bytes,
        )
    };
    if got <= 0 {
        return None;
    }
    // SAFETY: the call wrote `got` bytes of whole entries.
    unsafe { fds.set_len((got as usize / entry).min(count)) };
    let mut paths = Vec::new();
    for fd in fds
        .iter()
        .filter(|f| f.proc_fdtype as c_int == libc::PROX_FDTYPE_VNODE)
    {
        // SAFETY: an all-zero struct of plain integers is valid.
        let mut info: VnodeFdInfoWithPath = unsafe { std::mem::zeroed() };
        let size = size_of::<VnodeFdInfoWithPath>() as c_int;
        // SAFETY: `info` is `size` bytes; the call writes at most that.
        let n = unsafe {
            libc::proc_pidfdinfo(
                pid,
                fd.proc_fd,
                PROC_PIDFDVNODEPATHINFO,
                &mut info as *mut VnodeFdInfoWithPath as *mut c_void,
                size,
            )
        };
        if n != size {
            continue;
        }
        let raw = &info.pvip.vip_path;
        if !raw.contains(&0) {
            continue;
        }
        // SAFETY: the array holds a NUL (checked above), so the C string ends inside it.
        let text = unsafe { CStr::from_ptr(raw.as_ptr()) };
        if let Ok(t) = text.to_str() {
            if !t.is_empty() {
                paths.push(PathBuf::from(t));
            }
        }
    }
    Some(paths)
}
