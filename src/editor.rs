use std::io::prelude::*;
use std::{cmp, io, mem};

pub struct Editor {}

enum State {
    Normal,
    Esc,
    Csi,
}

impl Editor {
    pub fn new() -> Self {
        unsafe {
            let mut termios = mem::zeroed();
            libc::tcgetattr(0, &mut termios);
            termios.c_lflag &= !(libc::ICANON | libc::ECHO);
            libc::tcsetattr(0, libc::TCSANOW, &mut termios);
        }
        Editor {}
    }

    pub fn readline(&mut self) -> io::Result<String> {
        let mut line = Vec::new();
        let mut state = State::Normal;
        'outer: loop {
            io::stdout().write_all(b"\r\x1b[K| ")?;
            io::stdout().write_all(&line)?;
            io::stdout().flush()?;

            let mut buf = [0; 16];
            let len = io::stdin().read(&mut buf)?;
            for c in &buf[0..len] {
                match state {
                    State::Normal => match c {
                        0x08 | 0x7f => line.truncate(cmp::max(line.len(), 1) - 1),
                        0x0a => break 'outer,
                        0x1b => state = State::Esc,
                        0x20..0x7f => line.push(*c),
                        _ => (),
                    },
                    State::Esc => match c {
                        b'[' => state = State::Csi,
                        _ => state = State::Normal,
                    },
                    State::Csi => match c {
                        0x40..0x7f => state = State::Normal,
                        _ => (),
                    },
                }
            }
        }

        io::stdout().write_all(b"\n")?;
        Ok(String::from_utf8(line).unwrap_or(String::new()))
    }
}
