//! macOS only (ADR-011): the one place with `unsafe` in Play. Which Wine server a process holds
//! open is read from its descriptor list (`proc_pidinfo(PROC_PIDLISTFDS)`) and, for each file
//! descriptor, its path (`proc_pidfdinfo(PROC_PIDFDVNODEPATHINFO)`). Paths only: no file is
//! opened and nothing is read from one. Every failure gives `None` (not ours, fail closed).
//!
//! A process that holds its server's files only as mappings (no descriptor) is found by the
//! region pass, `region_paths`: `proc_pidinfo(PROC_PIDREGIONPATHINFO)` region by region (the SDK
//! has no vnode-only flavour), from a cursor within a time budget, stopping at the first hit.
//!
//! Sockets are not read: on the G-1 prefix (Sikarugir 10.0) `lsof` shows every Wine process's
//! server directory as regular files (`tmpmap-*`, type REG), and its Unix sockets carry no path
//! (`->0x...`). A process whose only tie is a socket would be "not ours".

use super::matching::LOADERS;
use super::{ServerDir, WalkEnd, WalkStep};
use std::ffi::CStr;
use std::mem::size_of;
use std::os::raw::{c_char, c_int, c_void};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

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

/// `PROC_PIDREGIONPATHINFO` of `<sys/proc_info.h>`.
const PROC_PIDREGIONPATHINFO: c_int = 8;

// The layout of `struct proc_regionwithpathinfo` (`<sys/proc_info.h>`), 1272 bytes.
#[repr(C)]
struct ProcRegionInfo {
    pri_protection: u32,
    pri_max_protection: u32,
    pri_inheritance: u32,
    pri_flags: u32,
    pri_offset: u64,
    pri_behavior: u32,
    pri_user_wired_count: u32,
    pri_user_tag: u32,
    pri_pages_resident: u32,
    pri_pages_shared_now_private: u32,
    pri_pages_swapped_out: u32,
    pri_pages_dirtied: u32,
    pri_ref_count: u32,
    pri_shadow_depth: u32,
    pri_share_mode: u32,
    pri_private_pages_resident: u32,
    pri_shared_pages_resident: u32,
    pri_obj_id: u32,
    pri_depth: u32,
    pri_address: u64,
    pri_size: u64,
}

#[repr(C)]
struct ProcRegionWithPathInfo {
    prp_prinfo: ProcRegionInfo,
    prp_vip: VnodeInfoPath,
}

const _: () = assert!(size_of::<ProcRegionInfo>() == 96);
const _: () = assert!(size_of::<ProcRegionWithPathInfo>() == 1272);

/// The path in a `vip_path` buffer, if it holds a NUL-terminated, non-empty UTF-8 path.
fn path_of(raw: &[c_char; 1024]) -> Option<PathBuf> {
    if !raw.contains(&0) {
        return None;
    }
    // SAFETY: the array holds a NUL (checked above), so the C string ends inside it.
    let text = unsafe { CStr::from_ptr(raw.as_ptr()) };
    text.to_str()
        .ok()
        .filter(|t| !t.is_empty())
        .map(PathBuf::from)
}

/// Walk `pid`'s memory regions from address `from`, until a file-backed region's path makes
/// `hit` true, `max_calls` calls were made, `budget` passed, or a call fails (also how the end of
/// the address space shows). Gives where the next step starts: the walk goes on from there at
/// the next probe (revision 2026-12-23). The address must increase at every call. Paths only: no
/// file is opened.
pub(super) fn region_paths(
    pid: u32,
    from: u64,
    max_calls: u32,
    budget: std::time::Duration,
    hit: &dyn Fn(&Path) -> bool,
) -> WalkStep {
    let Ok(pid) = c_int::try_from(pid) else {
        return WalkStep::failed(from);
    };
    let started = std::time::Instant::now();
    let size = size_of::<ProcRegionWithPathInfo>() as c_int;
    let mut address = from;
    let mut calls: u32 = 0;
    let step = |end, next, calls| WalkStep {
        end,
        next,
        calls,
        spent: started.elapsed(),
    };
    loop {
        if calls >= max_calls {
            return step(WalkEnd::CallBound, address, calls);
        }
        if started.elapsed() >= budget {
            return step(WalkEnd::TimeBound, address, calls);
        }
        // SAFETY: an all-zero struct of plain integers is valid.
        let mut info: ProcRegionWithPathInfo = unsafe { std::mem::zeroed() };
        // SAFETY: `info` is `size` bytes; the call writes at most that.
        let n = unsafe {
            libc::proc_pidinfo(
                pid,
                PROC_PIDREGIONPATHINFO,
                address,
                &mut info as *mut ProcRegionWithPathInfo as *mut c_void,
                size,
            )
        };
        calls += 1;
        if n != size {
            // the first call of a walk from the start failing: the process cannot be read
            let end = if calls == 1 && from == 0 {
                WalkEnd::Failed
            } else {
                WalkEnd::Ended
            };
            return step(end, address, calls);
        }
        let next = info
            .prp_prinfo
            .pri_address
            .saturating_add(info.prp_prinfo.pri_size);
        if next <= address {
            return step(WalkEnd::Failed, address, calls);
        }
        if let Some(path) = path_of(&info.prp_vip.vip_path) {
            if hit(&path) {
                return step(WalkEnd::Hit, next, calls);
            }
        }
        address = next;
    }
}

/// Whether process `pid` still runs and started at `start_time` (seconds since the epoch, as the
/// process table gives it): one `proc_pidinfo(PROC_PIDTBSDINFO)` call, for the steady follow.
pub(super) fn alive(pid: u32, start_time: u64) -> bool {
    bsd_info(pid).is_some_and(|info| info.pbi_start_tvsec == start_time)
}

/// The kernel's short record of process `pid`; `None` when it cannot be read.
fn bsd_info(pid: u32) -> Option<libc::proc_bsdinfo> {
    let pid = c_int::try_from(pid).ok()?;
    // SAFETY: an all-zero struct of plain integers and byte arrays is valid.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = size_of::<libc::proc_bsdinfo>() as c_int;
    // SAFETY: `info` is `size` bytes; the call writes at most that.
    let n = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            &mut info as *mut libc::proc_bsdinfo as *mut c_void,
            size,
        )
    };
    (n == size).then_some(info)
}

/// Whether process `pid`, still the one that started at `start_time`, runs under the short name of
/// a Wine loader. `pbi_comm` holds 15 characters, so the longest name is there without its last.
pub(super) fn is_loader(pid: u32, start_time: u64) -> bool {
    bsd_info(pid).is_some_and(|info| {
        let name: Vec<u8> = info
            .pbi_comm
            .iter()
            .map(|c| *c as u8)
            .take_while(|c| *c != 0)
            .collect();
        info.pbi_start_tvsec == start_time
            && LOADERS
                .iter()
                .any(|l| name == l.as_bytes()[..l.len().min(info.pbi_comm.len() - 1)])
    })
}

/// The processor time (user and system) of process `pid`, still the one that started at `start_time`.
/// The kernel counts it in ticks. How many make a second is asked of `hw.tbfrequency`, because
/// `mach_timebase_info` tells a program under Rosetta that a tick is a nanosecond, which it is not.
pub(super) fn cpu_time(pid: u32, start_time: u64) -> Option<Duration> {
    let id = c_int::try_from(pid).ok()?;
    // SAFETY: an all-zero struct of plain integers is valid.
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    // SAFETY: the flavour asks for exactly this struct, which the call fills.
    let failed = unsafe {
        libc::proc_pid_rusage(
            id,
            libc::RUSAGE_INFO_V2,
            &mut info as *mut libc::rusage_info_v2 as *mut libc::rusage_info_t,
        )
    };
    // asked after it: the time is of this process, and not of one that got its PID since
    if failed != 0 || !alive(pid, start_time) {
        return None;
    }
    let ticks = u128::from(info.ri_user_time) + u128::from(info.ri_system_time);
    let nanos = ticks * 1_000_000_000 / u128::from(ticks_per_second()?);
    Some(Duration::from_nanos(u64::try_from(nanos).ok()?))
}

fn ticks_per_second() -> Option<u64> {
    let mut ticks: u64 = 0;
    let mut size = size_of::<u64>();
    // SAFETY: the name ends with a NUL, and `ticks` is `size` bytes; nothing is set.
    let failed = unsafe {
        libc::sysctlbyname(
            c"hw.tbfrequency".as_ptr(),
            &mut ticks as *mut u64 as *mut c_void,
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (failed == 0 && size == size_of::<u64>() && ticks > 0).then_some(ticks)
}

/// Send SIGKILL (`kill`) or SIGTERM to process `pid`, only when it still runs and started at
/// `start_time`: checked right before the signal, so a PID used again is not hit (DEF-034).
/// Whether it was sent. Never to this process, `launchd` or a group.
pub(super) fn signal_if(pid: u32, start_time: u64, kill: bool) -> bool {
    let Ok(target) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if target <= 1 || pid == std::process::id() || !alive(pid, start_time) {
        return false;
    }
    let signal = if kill { libc::SIGKILL } else { libc::SIGTERM };
    // SAFETY: kill takes two integers and has no memory preconditions.
    unsafe { libc::kill(target, signal) == 0 }
}

/// The Wine server directory of `prefix`: `stat` of the folder and this user's ID.
pub(in crate::adapters) fn server_dir(prefix: &Path) -> Option<ServerDir> {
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
        if let Some(path) = path_of(&info.pvip.vip_path) {
            paths.push(path);
        }
    }
    Some(paths)
}
