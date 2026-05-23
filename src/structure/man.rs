use crate::buffer::index::CustomBuffer;
use ropey::Rope;
use std::char;
use std::fmt::Display;
#[derive(Debug, Clone)]
pub enum Command {
    Insert(char),
    Backspace,
    Enter,
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    Tab,
    // Select(usize),
}
#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub char_index: usize,
    pub selection_start: Option<usize>,
}
pub struct Editor {
    pub buffer: CustomBuffer,
    pub cursor: Cursor,
    pub clipboard: Option<String>,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: CustomBuffer {
                text: Rope::new().to_string(),
                line_starts: vec![0],
            },
            cursor: Cursor {
                char_index: 0,
                selection_start: None,
            },
            clipboard: None,
        }
    }
    pub fn match_key(&mut self, cmd: Command) {
        match cmd {
            Command::Insert(char) => self.insert(char),
            Command::Backspace => self.back_space(),
            Command::Enter => self.enter(),
            Command::MoveLeft => self.move_left(),
            Command::MoveRight => self.move_right(),
            Command::MoveUp => self.move_up(),
            Command::MoveDown => self.move_down(),
            Command::Tab => self.tab(),
        }
    }
    pub fn insert(&mut self, c: char) {
        self.buffer.insert_char(self.cursor.char_index, c);
        self.cursor.char_index += 1;
    }
    pub fn get_selection(&self) -> Option<(usize, usize)> {
        if let Some(start) = self.cursor.selection_start {
            let end = self.cursor.char_index;
            if start < end {
                Some((end, start))
            } else {
                Some((start, end))
            }
        } else {
            None
        }
    }
    pub fn back_space(&mut self) {
        if self.cursor.char_index == 0 {
            return;
        } else {
            self.buffer
                .remove_char(self.cursor.char_index - 1, self.cursor.char_index);
            self.cursor.char_index -= 1;
        }
    }
    pub fn enter(&mut self) {
        self.buffer.insert_char(self.cursor.char_index, '\n');
        self.cursor.char_index += 1
    }
    pub fn get_char_at_cursor(&self) -> Option<char> {
        self.buffer.text.chars().nth(self.cursor.char_index)
    }
    pub fn is_word_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    pub fn move_to_word_end(&mut self) {
        let text = &self.buffer.text;
        let chars: Vec<char> = text.chars().collect();
        let mut i = self.cursor.char_index;
        let len = chars.len();
        if i >= len {
            return;
        }
        while i < len && !self.is_word_char(chars[i]) {
            i += 1;
        }
        while i < len && self.is_word_char(chars[i]) {
            i += 1;
        }
        self.cursor.char_index = i;
    }
    pub fn move_to_word_start(&mut self) {
        let text = &self.buffer.text;
        let chars: Vec<char> = text.chars().collect();
        let mut i = self.cursor.char_index;
        if i == 0 {
            return;
        }
        while i > 0 && !self.is_word_char(chars[i - 1]) {
            i -= 1;
        }
        while i > 0 && self.is_word_char(chars[i - 1]) {
            i -= 1;
        }
        self.cursor.char_index = i;
    }
    pub fn copy(&mut self, selection: Option<(usize, usize)>) {
        if let Some((start, end)) = selection {
            self.clipboard = Some(self.buffer.line_and_return_it(start, end))
        }
    }
    pub fn cut(&mut self, selection: Option<(usize, usize)>) {
        if let Some((start, end)) = selection {
            self.clipboard = Some(self.buffer.line_and_return_it(start, end));
            self.buffer.remove_char(start, end);
        }
    }
    pub fn paste(&mut self) {
        if let Some(text) = &self.clipboard {
            self.buffer.insert_str(self.cursor.char_index, text);
            self.cursor.char_index += text.chars().count()
        }
    }
    pub fn tab(&mut self) {
        self.buffer.insert_char(self.cursor.char_index, '\t');
        self.cursor.char_index += 1
    }
    pub fn move_left(&mut self) {
        if self.cursor.char_index > 0 {
            self.cursor.char_index -= 1
        }
    }
    pub fn move_right(&mut self) {
        if self.cursor.char_index < self.buffer.text.chars().count() {
            self.cursor.char_index += 1
        }
    }
    pub fn move_up(&mut self) {
        let line = self.buffer.line_index_by_char_index(self.cursor.char_index);
        if line == 0 {
            return;
        }
        let current_line_start = self.buffer.line_start_index(line);
        let prev_line_start = self.buffer.line_start_index(line - 1);
        let prev_line_len = self
            .buffer
            .get_line_by_start_index(line - 1)
            .chars()
            .count();
        let col = self.cursor.char_index - current_line_start;
        let min: usize;
        if col < prev_line_len {
            min = col;
        } else {
            min = prev_line_len;
        }
        self.cursor.char_index = prev_line_start + min;
    }
    pub fn move_down(&mut self) {
        let line = self.buffer.line_index_by_char_index(self.cursor.char_index);
        if line == 0 {
            return;
        }
        let current_line_start = self.buffer.line_start_index(line);
        let next_line_start = self.buffer.line_start_index(line + 1);
        let next_line_len = self
            .buffer
            .get_line_by_start_index(line + 1)
            .chars()
            .count();
        let col = self.cursor.char_index - current_line_start;
        let min: usize;
        if col < next_line_len {
            min = col;
        } else {
            min = next_line_len;
        }
        self.cursor.char_index = next_line_start + min;
    }
}
