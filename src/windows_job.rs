//! Win64 check supervision. Attach the suspended process before it can run project code.
use std::{
    ffi::c_void,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
    process::Child,
};

#[repr(C)]
#[derive(Default)]
struct Limits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    min_ws: usize,
    max_ws: usize,
    active: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
    io: [u64; 6],
    memory: [usize; 4],
}
#[repr(C)]
#[derive(Default)]
struct ThreadEntry {
    size: u32,
    usage: u32,
    id: u32,
    owner: u32,
    base: i32,
    delta: i32,
    flags: u32,
}
const _: () = assert!(size_of::<Limits>() == 144 && size_of::<ThreadEntry>() == 28);
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attrs: *const c_void, name: *const u16) -> RawHandle;
    fn SetInformationJobObject(job: RawHandle, kind: i32, info: *const Limits, len: u32) -> i32;
    fn AssignProcessToJobObject(job: RawHandle, proc: RawHandle) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> RawHandle;
    fn Thread32First(snapshot: RawHandle, entry: *mut ThreadEntry) -> i32;
    fn Thread32Next(snapshot: RawHandle, entry: *mut ThreadEntry) -> i32;
    fn OpenThread(access: u32, inherit: i32, id: u32) -> RawHandle;
    fn ResumeThread(thread: RawHandle) -> u32;
    fn GetProcessIdOfThread(thread: RawHandle) -> u32;
}
fn owned(handle: RawHandle) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle as isize == -1 {
        return Err(io::Error::last_os_error());
    }
    // Only called with valid, newly created, uniquely owned kernel handles.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}
pub fn attach(child: &Child) -> io::Result<OwnedHandle> {
    let limits = Limits {
        flags: 0x2000,
        ..Default::default()
    }; // KILL_ON_JOB_CLOSE
    // Win64 ABI and buffer sizes are asserted above. All handles stay alive for the
    // calls that borrow them. No inheritable handle to the job is given to a check.
    unsafe {
        let job = owned(CreateJobObjectW(std::ptr::null(), std::ptr::null()))?;
        if SetInformationJobObject(job.as_raw_handle(), 9, &limits, size_of::<Limits>() as u32) == 0
            || AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let threads = owned(CreateToolhelp32Snapshot(4, 0))?;
        let mut entry = ThreadEntry {
            size: size_of::<ThreadEntry>() as u32,
            ..Default::default()
        };
        let mut found = Thread32First(threads.as_raw_handle(), &mut entry);
        while found != 0 {
            if entry.owner == child.id() {
                let thread = owned(OpenThread(0x0802, 0, entry.id))?;
                if GetProcessIdOfThread(thread.as_raw_handle()) != child.id()
                    || ResumeThread(thread.as_raw_handle()) != 1
                {
                    return Err(io::Error::other("unable to resume supervised check"));
                }
                return Ok(job);
            }
            entry.size = size_of::<ThreadEntry>() as u32;
            found = Thread32Next(threads.as_raw_handle(), &mut entry);
        }
    }
    Err(io::Error::other("no suspended check thread"))
}
