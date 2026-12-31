use crate::*;
use std::io::prelude::*;
use std::{cmp, io, mem};

pub struct Editor {
    history: Vec<Vec<u8>>,
    buffer: Vec<u8>,
    cursor_x: usize,
    cursor_y: usize,
}

pub enum Info {
    CtrlC,
    CtrlD,
    Line(Vec<u8>),
}

enum InputState {
    Normal,
    Esc,
    Csi,
}

impl Editor {
    pub fn new() -> io::Result<Self> {
        unsafe {
            let mut termios = mem::zeroed();
            util::check_syscall(libc::tcgetattr(0, &mut termios))?;
            termios.c_lflag &= !(libc::ICANON | libc::ECHO);
            util::check_syscall(libc::tcsetattr(0, libc::TCSANOW, &termios))?;
        }

        Ok(Editor {
            history: Vec::new(),
            buffer: Vec::new(),
            cursor_x: 0,
            cursor_y: 0,
        })
    }

    pub fn read_line(&mut self, prompt: &[u8]) -> io::Result<Info> {
        self.buffer_mut().clear();
        let mut state = InputState::Normal;
        let mut buf = [0; 256];
        let mut key = Vec::new();
        loop {
            self.show_line(prompt)?;

            let len = match io::stdin().read(&mut buf) {
                Ok(e) => e,
                Err(e) => {
                    return match e.kind() {
                        io::ErrorKind::Interrupted => Ok(Info::CtrlC),
                        _ => Err(e),
                    };
                }
            };

            for (i, c) in buf[0..len].iter().enumerate() {
                key.push(*c);
                match state {
                    InputState::Normal => match c {
                        0x04 => {
                            if self.buffer().len() == 0 {
                                io::stdout().write_all(b"\n")?;
                                return Ok(Info::CtrlD);
                            }
                            key.clear();
                        }
                        0x0a => {
                            io::stdout().write_all(b"\n")?;
                            let buffer = mem::take(self.buffer_mut());
                            if buffer.len() > 0 {
                                self.history.push(buffer.clone());
                            }
                            return Ok(Info::Line(buffer));
                        }
                        0x1b => {
                            if i == len - 1 {
                                self.handle_key(&key);
                                key.clear();
                            } else {
                                state = InputState::Esc;
                            }
                        }
                        _ => {
                            self.handle_key(&key);
                            key.clear();
                        }
                    },
                    InputState::Esc => match c {
                        b'[' => {
                            state = InputState::Csi;
                        }
                        _ => {
                            self.handle_key(&key);
                            key.clear();
                            state = InputState::Normal;
                        }
                    },
                    InputState::Csi => match c {
                        0x40..0x7f => {
                            self.handle_key(&key);
                            key.clear();
                            state = InputState::Normal;
                        }
                        _ => (),
                    },
                }
            }
        }
    }

    fn buffer(&self) -> &Vec<u8> {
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

    fn show_line(&self, prompt: &[u8]) -> io::Result<()> {
        // XXX
        let x = prompt.len() + cmp::min(self.cursor_x, self.buffer().len());
        io::stdout().write(b"\r")?;
        io::stdout().write(prompt)?;
        io::stdout().write(self.buffer())?;
        io::stdout().write(b"\x1b[K")?;
        write!(io::stdout(), "\r\x1b[{}C", x)?;
        io::stdout().flush()?;
        Ok(())
    }

    fn handle_key(&mut self, key: &[u8]) {
        match key {
            [0x08 | 0x7f] => {
                if self.cursor_x > 0 {
                    let cursor_x = cmp::min(self.cursor_x, self.buffer().len());
                    self.buffer_mut().remove(cursor_x - 1);
                    self.cursor_x = cursor_x - 1;
                }
            }
            [0x20..0x7f] => {
                let cursor_x = cmp::min(self.cursor_x, self.buffer().len());
                self.buffer_mut().insert(cursor_x, key[0]);
                self.cursor_x = cursor_x + 1;
            }
            [0x10] | b"\x1b[A" => {
                self.cursor_y = cmp::min(self.cursor_y + 1, self.history.len());
            }
            [0x0e] | b"\x1b[B" => {
                self.cursor_y = cmp::max(self.cursor_y, 1) - 1;
            }
            [0x06] | b"\x1b[C" => {
                self.cursor_x = cmp::min(self.cursor_x + 1, self.buffer().len());
            }
            [0x02] | b"\x1b[D" => {
                self.cursor_x = cmp::max(self.cursor_x, 1) - 1;
            }
            [0x01] => {
                self.cursor_x = 0;
            }
            [0x05] => {
                self.cursor_x = self.buffer().len();
            }
            _ => (),
        }
    }
}
