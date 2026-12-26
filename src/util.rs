use std::io;

pub fn check_syscall(n: i32) -> Result<i32, io::Error> {
    if n < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(n)
    }
}
