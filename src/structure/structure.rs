pub struct Editor {
    pub lines: Vec<String>,
    pub cursor_x: usize,
    pub cursor_y: usize,
}

pub fn char_to_byte_index(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}
impl Editor {
    pub fn insert(&mut self, c: char) {
        // * get current line
        let lines = &mut self.lines[self.cursor_y];
        // * insert character left side of x cursor
        let byte_idx = char_to_byte_index(lines, self.cursor_x);
        lines.insert(byte_idx, c);
        // * update cursor x
        self.cursor_x += 1;
    }
    pub fn backspace(&mut self) {
        if self.cursor_x > 0 {
            let line = &mut self.lines[self.cursor_y];

            let byte_idx = char_to_byte_index(line, self.cursor_x);
            let prev_byte_idx = char_to_byte_index(line, self.cursor_x - 1);

            line.drain(prev_byte_idx..byte_idx);

            self.cursor_x -= 1;
        } else if self.cursor_y > 0 {
            let line = self.lines.remove(self.cursor_y);

            self.cursor_y -= 1;
            self.cursor_x = self.lines[self.cursor_y].chars().count();

            self.lines[self.cursor_y].push_str(&line);
        }
    }
    pub fn enter(&mut self) {
        let line = &mut self.lines[self.cursor_y];

        let byte_idx = char_to_byte_index(line, self.cursor_x);

        let new_line = line.split_off(byte_idx);

        self.cursor_x = 0;
        self.cursor_y += 1;

        self.lines.insert(self.cursor_y, new_line);
    }
    pub fn move_right(&mut self) {
        if self.cursor_x < self.lines[self.cursor_y].len() {
            // * move cursor to right one point
            self.cursor_x += 1;
        } else if self.cursor_y < self.lines.len() - 1 {
            // * move cursor to 0 and current y line to line + 1
            self.cursor_x = 0;
            self.cursor_y += 1;
        }
    }
    pub fn move_left(&mut self) {
        if self.cursor_x > 0 {
            // * move cursor to left one point
            self.cursor_x -= 1;
        } else if self.cursor_y > 0 {
            // * move line Y to line -1
            self.cursor_y -= 1;
            // * move cursor to end of current line
            self.cursor_x = self.lines[self.cursor_y].len();
        }
    }
    pub fn move_up(&mut self) {
        if self.cursor_y > 0 {
            // * move line y to line -1
            self.cursor_y -= 1;
            // * move cursor x to same place but in line -1
            self.cursor_x = self.cursor_x.min(self.lines[self.cursor_y].len());
        }
    }
    pub fn move_down(&mut self) {
        if self.cursor_y < self.lines.len() - 1 {
            // * move line y to line +1
            self.cursor_y += 1;
            // * move cursor to that position in next line
            self.cursor_x = self.cursor_x.min(self.lines[self.cursor_y].len());
        }
    }
}
