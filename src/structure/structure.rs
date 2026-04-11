use std::char;

use crate::renderer::index;

pub struct Editor {
    pub lines: Vec<String>,
    pub cursor_x: usize,
    pub cursor_y: usize,
}
// * Editor {
// *lines =  [
//* "let name1 = "name1" ",
//* "let name2 = "name2" ",
//* ]
// *cursor_x
// *cusror_y
// #[derive(Debug, Clone, Copy)]

#[derive(Debug, Clone)]
enum Tokens {
    Let,
    Var,
    Const,
    Identifier(String),
    Number(f64),
    String(String),
    Function,
    Equel,
    LeftBracket,
    RighBracket,
    LeftCurlyBracket,
    RighCurlyBracket,
    LeftParen,
    RightParen,
    SemiColon,
    Colon,
    Comma,
}

// fn is_keyword(word: &str) -> bool {
//     matches!(
//         word,
//         "function"
//             | "let"
//             | "var"
//             | "const"
//             | "if"
//             | "else"
//             | "for"
//             | "while"
//             | "return"
//             | "switch"
//     )
// }

pub fn char_to_byte_index(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}
impl Editor {
    pub fn insert(&mut self, c: char) {
        let line = &mut self.lines[self.cursor_y];
        line.insert(char_to_byte_index(line, self.cursor_x), c);
        self.cursor_x += 1;
    }
    pub fn backspace(&mut self) {
        let line = &mut self.lines[self.cursor_y];
        if (self.cursor_x > 0) {
            line.replace_range(
                char_to_byte_index(line, self.cursor_x - 1)
                    ..char_to_byte_index(line, self.cursor_x),
                "",
            );
            self.cursor_x -= 1;
        } else {
            if (self.cursor_y > 0) {
                let line1 = &mut self.lines[self.cursor_y - 1];
                let prev_len = line1.chars().count();
                let line2 = self.lines.remove(self.cursor_y);
                line1.push_str(&line2);
                self.cursor_x = prev_len;
                self.cursor_y -= 1;
            }
        }
    }
    pub fn enter(&mut self) {
        let line = &mut self.lines[self.cursor_y];
        let from = char_to_byte_index(line, self.cursor_x);
        let after = line.split_off(from);
        self.lines.insert(self.cursor_y + 1, after);
        self.cursor_y += 1;
        self.cursor_x = 0;
    }
    pub fn move_right(&mut self) {
        let line = &mut self.lines[self.cursor_y];
        if (self.cursor_x < line.chars().count()) {
            self.cursor_x += 1;
        } else if (self.cursor_y < self.lines.len() - 1) {
            self.cursor_x = 0;
            self.cursor_y += 1;
        } else {
            // do nothing
        }
    }
    pub fn move_left(&mut self) {
        if (self.cursor_x == 0) {
            if (self.cursor_y > 0) {
                let line = &mut self.lines[self.cursor_y - 1];
                self.cursor_x = line.chars().count();
                self.cursor_y -= 1;
            }
        } else {
            self.cursor_x -= 1;
        }
    }
    pub fn move_up(&mut self) {
        if (self.cursor_y > 0) {
            let line = &mut self.lines[self.cursor_y - 1];
            if (self.cursor_x <= line.chars().count()) {
                self.cursor_y -= 1;
            } else {
                self.cursor_x = line.chars().count();
                self.cursor_y -= 1;
            }
        }
    }
    pub fn move_down(&mut self) {
        if (self.cursor_y < self.lines.len() - 1) {
            let line = &mut self.lines[self.cursor_y + 1];
            if (self.cursor_x >= line.chars().count()) {
                self.cursor_x = line.chars().count();
                self.cursor_y += 1;
            } else {
                self.cursor_y += 1;
            }
        }
    }
}
