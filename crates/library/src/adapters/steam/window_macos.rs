//! macOS only: whether a process is a Dock app (STEAM-STARTING-1, tech design section 2), through
//! AppKit. The list of windows is in `wine_procs::windows_macos`.

use std::ffi::{c_char, c_void};

type CfRef = *const c_void;

/// `NSApplicationActivationPolicyRegular`.
const POLICY_REGULAR: isize = 0;

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(name: *const c_char) -> CfRef;
    fn sel_registerName(name: *const c_char) -> CfRef;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}
#[link(name = "AppKit", kind = "framework")]
extern "C" {}

/// Whether process `pid` is a Dock app now (`activationPolicy` Regular); `false` when macOS does
/// not know it as an app.
pub(super) fn in_dock(pid: u32) -> bool {
    let Ok(pid) = i32::try_from(pid) else {
        return false;
    };
    // SAFETY: Objective-C messages with the exact signatures of the two selectors; nil is checked
    // before it is sent anything, and the pool takes the object that is given.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let class = objc_getClass(c"NSRunningApplication".as_ptr());
        let find: extern "C" fn(CfRef, CfRef, i32) -> CfRef =
            std::mem::transmute(objc_msgSend as *const ());
        let policy: extern "C" fn(CfRef, CfRef) -> isize =
            std::mem::transmute(objc_msgSend as *const ());
        let by_pid = sel_registerName(c"runningApplicationWithProcessIdentifier:".as_ptr());
        let app = if class.is_null() {
            class
        } else {
            find(class, by_pid, pid)
        };
        let regular = !app.is_null()
            && policy(app, sel_registerName(c"activationPolicy".as_ptr())) == POLICY_REGULAR;
        objc_autoreleasePoolPop(pool);
        regular
    }
}
