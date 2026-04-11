use ropey::Rope;
use std::char;
use std::fmt::Display;
#[derive(Debug, Clone)]
pub struct Buffer {
    pub text: Rope,
}
#[derive(Debug)]
pub enum Command {
    Insert(char),
    Backspace,
    Enter,
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    Tab,
}
#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub char_index: usize,
}
pub struct Editor {
    pub buffer: Buffer,
    pub cursor: Cursor,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: Buffer { text: Rope::new() },
            cursor: Cursor { char_index: 0 },
        }
    }
    pub fn match_key(&mut self, cmd: Command) {
        match cmd {
            Command::Insert(c) => self.insert(c),
            Command::Enter => self.enter(),
            Command::Backspace => self.back_space(),
            Command::MoveDown => self.move_down(),
            Command::MoveUp => self.move_up(),
            Command::MoveLeft => self.move_left(),
            Command::MoveRight => self.move_right(),
            Command::Tab => self.tab(),
        }
    }
    pub fn insert(&mut self, c: char) {
        self.buffer.text.insert_char(self.cursor.char_index, c);
        self.cursor.char_index += 1;
    }
    pub fn back_space(&mut self) {
        if self.cursor.char_index == 0 {
            return;
        } else {
            let start = self.cursor.char_index - 1;
            let end = self.cursor.char_index;
            self.buffer.text.remove(start..end);
            self.cursor.char_index -= 1;
        }
    }
    pub fn enter(&mut self) {
        self.insert('\n');
    }
    pub fn tab(&mut self) {
        self.insert('\t');
    }
    pub fn move_left(&mut self) {
        if self.cursor.char_index > 0 {
            self.cursor.char_index -= 1
        }
    }
    pub fn move_right(&mut self) {
        if self.cursor.char_index < self.buffer.text.len_chars() {
            self.cursor.char_index += 1
        }
    }
    pub fn move_up(&mut self) {
        let line = self.buffer.text.char_to_line(self.cursor.char_index);
        if line == 0 {
            return;
        }
        let current_line_start = self.buffer.text.line_to_char(line);
        let prev_line_start = self.buffer.text.line_to_char(line - 1);
        let col = self.cursor.char_index - current_line_start;
        let prev_line_len = self.buffer.text.line(line - 1).len_chars();
        let new_col = col.min(prev_line_len);
        self.cursor.char_index = prev_line_start + new_col;
    }

    pub fn move_down(&mut self) {
        let line = self.buffer.text.char_to_line(self.cursor.char_index);
        let total_lines = self.buffer.text.len_lines();

        if line >= total_lines - 1 {
            return;
        }

        let current_line_start = self.buffer.text.line_to_char(line);
        let next_line_start = self.buffer.text.line_to_char(line + 1);

        let col = self.cursor.char_index - current_line_start;

        let next_line_len = self.buffer.text.line(line + 1).len_chars();

        let new_col = col.min(next_line_len);

        self.cursor.char_index = next_line_start + new_col;
    }
}
