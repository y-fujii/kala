use std::io::prelude::*;
use std::{cmp, io, mem};

pub struct Editor {
    history: Vec<Vec<u8>>,
    buffer: Vec<u8>,
    cursor_y: usize,
}

enum InputState {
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

        Editor {
            history: Vec::new(),
            buffer: Vec::new(),
            cursor_y: 0,
        }
    }

    pub fn readline(&mut self) -> io::Result<String> {
        let mut state = InputState::Normal;
        'outer: loop {
            io::stdout().write_all(b"\r\x1b[K| ")?;
            io::stdout().write_all(&self.buffer())?;
            io::stdout().flush()?;

            let mut buf = [0; 16];
            let len = io::stdin().read(&mut buf)?;
            for c in &buf[0..len] {
                match state {
                    InputState::Normal => match c {
                        0x08 | 0x7f => {
                            let buffer = self.buffer_mut();
                            buffer.truncate(cmp::max(buffer.len(), 1) - 1);
                        }
                        0x0a => break 'outer,
                        0x1b => state = InputState::Esc,
                        0x20..0x7f => self.buffer_mut().push(*c),
                        _ => (),
                    },
                    InputState::Esc => match c {
                        b'[' => state = InputState::Csi,
                        _ => state = InputState::Normal,
                    },
                    InputState::Csi => match c {
                        0x40..0x7f => {
                            match c {
                                b'A' => self.cursor_up(),
                                b'B' => self.cursor_down(),
                                _ => (),
                            }
                            state = InputState::Normal;
                        }
                        _ => (),
                    },
                }
            }
        }
        io::stdout().write_all(b"\n")?;

        let buffer = mem::take(self.buffer_mut());
        if buffer.len() > 0 {
            self.history.push(buffer.clone());
        }

        Ok(String::from_utf8_lossy_owned(buffer))
    }

    fn buffer<'a>(&'a self) -> &'a Vec<u8> {
        if self.cursor_y == 0 {
            &self.buffer
        } else {
            &self.history[self.history.len() - self.cursor_y]
        }
    }

    fn buffer_mut(&mut self) -> &mut Vec<u8> {
        if self.cursor_y > 0 {
            self.buffer = self.history[self.history.len() - self.cursor_y].clone();
            self.cursor_y = 0;
        }
        &mut self.buffer
    }

    fn cursor_up(&mut self) {
        self.cursor_y = cmp::min(self.cursor_y + 1, self.history.len());
    }

    fn cursor_down(&mut self) {
        self.cursor_y = cmp::max(self.cursor_y, 1) - 1;
    }
}
