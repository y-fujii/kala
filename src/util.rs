use std::{io, mem, ptr};

pub fn io_other_error<T>() -> Result<T, io::Error> {
    Err(io::ErrorKind::Other.into())
}

pub fn check_syscall(n: i32) -> Result<i32, io::Error> {
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(n)
    }
}

pub fn sigaction_simple(n: i32, action: usize) -> Result<i32, io::Error> {
    unsafe {
        let sa = libc::sigaction {
            sa_sigaction: action,
            ..mem::zeroed()
        };
        check_syscall(libc::sigaction(n, &sa, ptr::null_mut()))
    }
}
