use ropey::Rope;
use std::char;
use std::fmt::Display;

use crate::buffer::index::CustomBuffer;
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
    Select(usize),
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
            Command::Insert(c) => self.insert(c),
            Command::Enter => self.enter(),
            Command::Backspace => self.back_space(),
            Command::MoveDown => self.move_down(),
            Command::MoveUp => self.move_up(),
            Command::MoveLeft => self.move_left(),
            Command::MoveRight => self.move_right(),
            Command::Tab => self.tab(),
            _ => {}
        }
    }

    pub fn insert(&mut self, c: char) {
        self.buffer.insert_char(self.cursor.char_index, c);
        self.cursor.char_index += 1;
    }
    pub fn get_selection(&self) -> Option<(usize, usize)> {
        if let Some(start) = self.cursor.selection_start {
            let end = self.cursor.char_index;

            if start > end {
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
            let start = self.cursor.char_index - 1;
            let end = self.cursor.char_index;
            self.buffer.remove_char(start, end);
            self.cursor.char_index -= 1;
        }
    }
    pub fn enter(&mut self) {
        self.insert('\n');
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

        // CASE 1: if currently on separator → skip separators first
        while i < len && !self.is_word_char(chars[i]) {
            i += 1;
        }

        // CASE 2: now inside word → go to end of word
        while i < len && self.is_word_char(chars[i]) {
            i += 1;
        }

        self.cursor.char_index = i;
    }
    pub fn move_to_word_start(&mut self) {
        let text = &self.buffer.text;
        let mut i = self.cursor.char_index;

        let chars: Vec<char> = text.chars().collect();

        if i == 0 {
            return;
        }

        i -= 1;

        // 1. Skip separators
        while i > 0 && !self.is_word_char(chars[i]) {
            i -= 1;
        }

        // 2. Skip word
        while i > 0 && self.is_word_char(chars[i - 1]) {
            i -= 1;
        }

        self.cursor.char_index = i;
    }
    pub fn copy(&mut self, selection: Option<(usize, usize)>) {
        if let Some((start, end)) = selection {
            self.clipboard = Some(self.buffer.slice(start, end));
        }
    }
    pub fn cut(&mut self, selection: Option<(usize, usize)>) {
        if let Some((start, end)) = selection {
            self.clipboard = Some(self.buffer.slice(start, end));
            self.buffer.remove_char(start, end);
        }
    }
    pub fn paste(&mut self) {
        if let Some(text) = &self.clipboard {
            self.buffer.insert_str(self.cursor.char_index, text);
            self.cursor.char_index += text.chars().count();
        }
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
        if self.cursor.char_index < self.buffer.text.chars().count() {
            self.cursor.char_index += 1
        }
    }
    pub fn move_up(&mut self) {
        let line = self.buffer.char_to_line(self.cursor.char_index);
        if line == 0 {
            return;
        }
        let current_line_start = self.buffer.line_to_char(line);
        let prev_line_start = self.buffer.line_to_char(line - 1);
        let col = self.cursor.char_index - current_line_start;
        let prev_line_len = self.buffer.line(line - 1).chars().count();
        let min: usize;
        if col < prev_line_len {
            min = col;
        } else {
            min = prev_line_len;
        }
        self.cursor.char_index = prev_line_start + min;
    }

    pub fn move_down(&mut self) {
        let line = self.buffer.char_to_line(self.cursor.char_index);
        let total_lines = self.buffer.len_lines();

        if line >= total_lines - 1 {
            return;
        }

        let current_line_start = self.buffer.line_to_char(line);
        let next_line_start = self.buffer.line_to_char(line + 1);

        let col = self.cursor.char_index - current_line_start;

        let next_line_len = self.buffer.line(line + 1).chars().count();

        let min: usize;

        if col < next_line_len {
            min = col;
        } else {
            min = next_line_len;
        }
        self.cursor.char_index = next_line_start + min;
    }
}
