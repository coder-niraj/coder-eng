pub struct CustomBuffer {
    pub text: String,
    pub line_starts: Vec<usize>,
}
impl CustomBuffer {
    pub fn rebuild_lines(&mut self) {
        self.line_starts.clear();
        self.line_starts.push(0);
        for (i, c) in self.text.char_indices() {
            if c == '\n' {
                self.line_starts.push(i + 1);
            }
        }
    }

    pub fn line(&self, i: usize) -> &str {
        let start = self.line_starts[i];
        let end = if i + 1 < self.line_starts.len() {
            self.line_starts[i + 1]
        } else {
            self.text.len()
        };

        &self.text[start..end]
    }
    pub fn line_to_char(&self, line: usize) -> usize {
        self.line_starts[line]
    }
    pub fn char_to_line(&self, index: usize) -> usize {
        let mut line = 0;
        for i in 0..self.line_starts.len() {
            if self.line_starts[i] > index {
                break;
            }
            line = i;
        }
        line
    }
    pub fn char_to_byte_index(&self, text: &str, char_index: usize) -> usize {
        text.char_indices()
            .nth(char_index)
            .map(|(i, _)| i)
            .unwrap_or(text.len())
    }
    pub fn insert_char(&mut self, i: usize, ch: char) {
        let byte_index = self.char_to_byte_index(&self.text, i);
        self.text.insert(byte_index, ch);
        self.rebuild_lines();
    }
    pub fn remove_char(&mut self, start: usize, end: usize) {
        self.text.replace_range(start..end, "");
        self.rebuild_lines();
    }

    pub fn len_char(&self) -> usize {
        self.text.chars().count()
    }
    pub fn len_lines(&self) -> usize {
        self.line_starts.len()
    }
    pub fn insert_str(&mut self, i: usize, s: &str) {
        let byte_index = self.char_to_byte_index(&self.text, i);
        self.text.insert_str(byte_index, s);
        self.rebuild_lines();
    }
    pub fn slice(&mut self, start: usize, end: usize) -> String {
        self.text.chars().skip(start).take(end - start).collect()
    }
}
