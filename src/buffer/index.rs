use std::thread::current;

use serde_json::Number;

use crate::parser::index::TokenKind;

pub struct CustomBuffer {
    pub text: String,
    pub line_starts: Vec<usize>,
}
impl CustomBuffer {
    pub fn rebuild_lines(&mut self) {
        self.line_starts.clear();
        self.line_starts.push(0);
        for (i, ch) in self.text.chars().enumerate() {
            if ch == '\n' {
                self.line_starts.push(i + 1);
            }
        }
    }
    pub fn get_line_by_start_index(&self, i: usize) -> &str {
        let start = self.line_starts[i];
        let end = if i + 1 < self.line_starts.len() {
            self.line_starts[i + 1]
        } else {
            self.text.len()
        };
        &self.text[start..end]
    }
    pub fn line_start_index(&self, line: usize) -> usize {
        self.line_starts[line]
    }
    pub fn line_index_by_char_index(&self, index: usize) -> usize {
        let mut line = 0;
        for i in 0..self.line_starts.len() {
            if index < self.line_starts[i] {
                break;
            }
            line = i
        }
        line
    }
    pub fn char_index_to_byte_index(&self, text: &str, char_index: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_index)
            .map(|(byte_index, _)| byte_index)
            .unwrap_or(text.len())
    }
    pub fn insert_char(&mut self, i: usize, ch: char) {
        let byte_address = self.char_index_to_byte_index(&self.text, i);
        self.text.insert(byte_address, ch);
        self.rebuild_lines();
    }
    pub fn remove_char(&mut self, start: usize, end: usize) {
        self.text.replace_range(start..end, "");
        self.rebuild_lines();
    }
    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }
    pub fn len_lines(&self) -> usize {
        self.line_starts.len()
    }
    pub fn insert_str(&mut self, i: usize, s: &str) {
        let byte_address = self.char_index_to_byte_index(&self.text, i);
        self.text.insert_str(byte_address, s);
        self.rebuild_lines();
    }
    pub fn line_and_return_it(&mut self, start: usize, end: usize) -> String {
        self.text.chars().skip(start).take(end - start).collect()
    }
}
#[derive(Debug, Clone)]
pub struct Token {
    kind: TokenKind, // your enum goes here
    start: usize,
    end: usize,
}
#[derive(Debug, Clone)]
pub struct Tokenization {
    text: String, // your enum goes here
    current: usize,
    advanced: usize,
}

impl Tokenization {
    pub fn new(txt: &str) -> Self {
        Tokenization {
            text: txt.to_string(),
            current: 0,
            advanced: 0,
        }
    }
    pub fn advance(&mut self) {
        self.current += 1;
    }
    pub fn push_single(&mut self, tokens: &mut Vec<Token>, kind: TokenKind) {
        let start = self.current;
        self.advance();
        tokens.push(Token {
            kind,
            start,
            end: self.current,
        });
    }
    pub fn get_colored_tokens(&mut self, tokens: Vec<Token>, buffer_len: usize) -> Vec<[u8; 4]> {
        let mut lookup = vec![[255u8, 255, 255, 255]; buffer_len];
        let keyword = [198, 120, 221, 255]; // purple
        let identifier = [255, 255, 255, 255]; // white
        let number = [209, 154, 63, 255]; // gold
        let string = [152, 195, 121, 255]; // green
        let operation = [86, 182, 194, 255]; // cyan
        for i in tokens {
            let mut color = match i.kind {
                TokenKind::Let => keyword,
                TokenKind::Const => keyword,
                TokenKind::Function => keyword,
                TokenKind::Var => keyword,
                TokenKind::Async => keyword,
                TokenKind::Await => keyword,
                TokenKind::Break => keyword,
                TokenKind::Case => keyword,
                TokenKind::Catch => keyword,
                TokenKind::Class => keyword,
                TokenKind::Continue => keyword,
                TokenKind::Debugger => keyword,
                TokenKind::Default => keyword,
                TokenKind::Delete => keyword,
                TokenKind::Do => keyword,
                TokenKind::Else => keyword,
                TokenKind::Export => keyword,
                TokenKind::Extends => keyword,
                TokenKind::Finally => keyword,
                TokenKind::For => keyword,
                TokenKind::Import => keyword,
                TokenKind::In => keyword,
                TokenKind::Instanceof => keyword,
                TokenKind::New => keyword,
                TokenKind::Super => keyword,
                TokenKind::Switch => keyword,
                TokenKind::This => keyword,
                TokenKind::Throw => keyword,
                TokenKind::Try => keyword,
                TokenKind::Typeof => keyword,
                TokenKind::Void => keyword,
                TokenKind::While => keyword,
                TokenKind::With => keyword,
                TokenKind::Yield => keyword,
                TokenKind::Static => keyword,
                TokenKind::LeftCurlyBrace => keyword,
                TokenKind::RightCurlyBrace => keyword,
                TokenKind::LeftParen => keyword,
                TokenKind::RightParen => keyword,
                TokenKind::LeftBracket => keyword,
                TokenKind::RightBracket => keyword,
                TokenKind::Comma => operation,
                TokenKind::Assign => operation,
                TokenKind::Colon => operation,
                TokenKind::Semicolon => operation,
                TokenKind::Plus => operation,
                TokenKind::Minus => operation,
                TokenKind::Devide => operation,
                TokenKind::Exclamation => operation,
                TokenKind::AtTheRate => operation,
                TokenKind::Hashtag => operation,
                TokenKind::Moduler => operation,
                TokenKind::Doller => operation,
                TokenKind::Ampersand => operation,
                TokenKind::Star => operation,
                TokenKind::Power => operation,
                TokenKind::Dot => operation,
                TokenKind::Identifier(_) => identifier,
                TokenKind::Number(_) => number,
                TokenKind::String(_) => string,
                TokenKind::QuestionMark => operation,
                TokenKind::Return => keyword,
                TokenKind::EOF => keyword,
            };
            for j in i.start..i.end {
                lookup[j] = color; // ← fill it
            }
        }
        lookup
    }
    pub fn read_identifier(&mut self) -> String {
        let mut ident = String::new();
        while let Some(ch) = self.text.chars().nth(self.current) {
            if ch.is_alphanumeric() || ch == '_' {
                ident.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        ident
    }

    pub fn read_number(&mut self) -> f64 {
        let mut number = String::new();
        while let Some(ch) = self.text.chars().nth(self.current) {
            if ch.is_numeric() {
                number.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        let num: f64 = number.parse().expect("Not a number!");
        num
    }
    pub fn read_string(&mut self) -> String {
        let quote = self.text.chars().nth(self.current).unwrap();
        self.advance();
        let mut str = String::new();
        while let Some(ch) = self.text.chars().nth(self.current) {
            if ch != quote {
                str.push(ch);
                self.advance();
            } else {
                self.advance();
                break;
            }
        }
        str
    }

    pub fn tokenizer(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(ch) = self.text.chars().nth(self.current) {
            match ch {
                ' ' | '\n' | '\t' => self.advance(),
                'a'..='z' | 'A'..='Z' | '_' => {
                    let start = self.current;
                    let ident = self.read_identifier();
                    let kind = match ident.as_str() {
                        "let" => TokenKind::Let,
                        "const" => TokenKind::Const,
                        "function" => TokenKind::Function,
                        "var" => TokenKind::Var,
                        "async" => TokenKind::Async,
                        "await" => TokenKind::Await,
                        "break" => TokenKind::Break,
                        "case" => TokenKind::Case,
                        "catch" => TokenKind::Catch,
                        "class" => TokenKind::Class,
                        "continue" => TokenKind::Continue,
                        "debugger" => TokenKind::Debugger,
                        "default" => TokenKind::Default,
                        "delete" => TokenKind::Delete,
                        "do" => TokenKind::Do,
                        "else" => TokenKind::Else,
                        "export" => TokenKind::Export,
                        "extends" => TokenKind::Extends,
                        "finally" => TokenKind::Finally,
                        "for" => TokenKind::For,
                        "import" => TokenKind::Import,
                        "in" => TokenKind::In,
                        "instanceof" => TokenKind::Instanceof,
                        "new" => TokenKind::New,
                        "super" => TokenKind::Super,
                        "switch" => TokenKind::Switch,
                        "this" => TokenKind::This,
                        "throw" => TokenKind::Throw,
                        "try" => TokenKind::Try,
                        "typeof" => TokenKind::Typeof,
                        "void" => TokenKind::Void,
                        "while" => TokenKind::While,
                        "with" => TokenKind::With,
                        "yield" => TokenKind::Yield,
                        "static" => TokenKind::Static,
                        _ => TokenKind::Identifier(ident),
                    };
                    tokens.push(Token {
                        kind,
                        start,
                        end: self.current,
                    });
                }
                '"' | '\'' => {
                    let start = self.current;
                    let str = self.read_string();
                    tokens.push(Token {
                        kind: TokenKind::String(str),
                        start,
                        end: self.current,
                    });
                }

                '{' => self.push_single(&mut tokens, TokenKind::LeftCurlyBrace),
                '}' => self.push_single(&mut tokens, TokenKind::RightCurlyBrace),
                '(' => self.push_single(&mut tokens, TokenKind::LeftParen),
                ')' => self.push_single(&mut tokens, TokenKind::RightParen),
                '[' => self.push_single(&mut tokens, TokenKind::LeftBracket),
                ']' => self.push_single(&mut tokens, TokenKind::RightBracket),
                ',' => self.push_single(&mut tokens, TokenKind::Comma),
                '=' => self.push_single(&mut tokens, TokenKind::Assign),
                ':' => self.push_single(&mut tokens, TokenKind::Colon),
                ';' => self.push_single(&mut tokens, TokenKind::Semicolon),
                '+' => self.push_single(&mut tokens, TokenKind::Plus),
                '-' => self.push_single(&mut tokens, TokenKind::Minus),
                '/' => self.push_single(&mut tokens, TokenKind::Devide),
                '!' => self.push_single(&mut tokens, TokenKind::Exclamation),
                '@' => self.push_single(&mut tokens, TokenKind::AtTheRate),
                '#' => self.push_single(&mut tokens, TokenKind::Hashtag),
                '%' => self.push_single(&mut tokens, TokenKind::Moduler),
                '$' => self.push_single(&mut tokens, TokenKind::Doller),
                '&' => self.push_single(&mut tokens, TokenKind::Ampersand),
                '*' => self.push_single(&mut tokens, TokenKind::Star),
                '^' => self.push_single(&mut tokens, TokenKind::Power),
                '.' => self.push_single(&mut tokens, TokenKind::Dot),
                '0'..='9' => {
                    let start = self.current;
                    let num: f64 = self.read_number();
                    tokens.push(Token {
                        kind: TokenKind::Number(num),
                        start,
                        end: self.current,
                    });
                }
                _ => self.advance(),
            }
        }
        tokens
    }
}
