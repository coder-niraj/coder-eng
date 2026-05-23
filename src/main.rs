mod buffer;
mod parser;
mod renderer;
mod structure;
fn main() {
    renderer::index::render();
}

// #[derive(Debug, PartialEq, Clone)]
// pub enum Token {
//     // ── Keywords ────────────────────────────
//     Select,
//     From,
//     Where,
//     Insert,
//     Into,
//     Update,
//     Set,
//     Delete,
//     Create,
//     Table,
//     Drop,
//     And,
//     Or,
//     Not,
//     In,
//     Is,
//     Null,
//     As,
//     Distinct,
//     Order,
//     By,
//     Group,
//     Having,
//     Join,
//     Inner,
//     Left,
//     Right,
//     On,
//     Limit,
//     Offset,

//     // ── Aggregate Functions ──────────────────
//     Sum,
//     Count,
//     Max,
//     Min,
//     Avg,

//     // ── Literals ────────────────────────────
//     Integer(i64),
//     Float(f64),
//     StringLiteral(String),
//     Boolean(bool),

//     // ── Identifier ──────────────────────────
//     // table names, column names, aliases
//     Identifier(String),

//     // ── Operators ───────────────────────────
//     Plus,         // +
//     Minus,        // -
//     Star,         // * → parser decides wildcard or multiply
//     Divide,       // /
//     Equal,        // =
//     NotEqual,     // != or <>
//     LessThan,     //
//     GreaterThan,  // >
//     LessEqual,    // <=
//     GreaterEqual, // >=

//     // ── Delimiters ───────────────────────────
//     LeftParen,  // (
//     RightParen, // )
//     Comma,      // ,
//     Semicolon,  // ;
//     Dot,        // . → table.column

//     // ── Special ──────────────────────────────
//     EOF,           // end of input
//     Illegal(char), // unrecognized character
// }

// pub struct Lexer {
//     input: Vec<char>,
//     position: usize,      // current character
//     read_position: usize, // next character (lookahead)
//     ch: char,             // current character being examined
// }

// impl Lexer {
//     pub fn new(input: &str) -> Self {
//         let mut lexer = Lexer {
//             input: input.chars().collect(),
//             position: 0,
//             read_position: 0,
//             ch: '\0',
//         };
//         lexer.advance(); // read first character
//         lexer
//     }
//     fn read_identifier(&mut self) -> String {
//         let mut ident = String::new();
//         while self.ch.is_alphanumeric() || self.ch == '_' {
//             ident.push(self.ch);
//             self.advance();
//         }
//         ident
//     }
//     fn read_number(&mut self) -> String {
//         let mut number = String::new();
//         while self.ch.is_numeric() {
//             number.push(self.ch);
//             self.advance();
//         }
//         number
//     }
//     fn advance(&mut self) {
//         self.ch = if self.read_position >= self.input.len() {
//             '\0' // null character = end of input
//         } else {
//             self.input[self.read_position]
//         };
//         self.position = self.read_position;
//         self.read_position += 1;
//     }

//     pub fn next_token(&mut self) -> Token {
//         // skip whitespace first
//         self.skip_whitespace();

//         match self.ch {
//             '+' => {
//                 self.advance();
//                 Token::Plus
//             }
//             '-' => {
//                 self.advance();
//                 Token::Minus
//             }
//             '*' => {
//                 self.advance();
//                 Token::Star
//             }
//             '/' => {
//                 self.advance();
//                 Token::Divide
//             }
//             '=' => {
//                 self.advance();
//                 Token::Equal
//             }
//             ',' => {
//                 self.advance();
//                 Token::Comma
//             }
//             ';' => {
//                 self.advance();
//                 Token::Semicolon
//             }
//             '(' => {
//                 self.advance();
//                 Token::LeftParen
//             }
//             ')' => {
//                 self.advance();
//                 Token::RightParen
//             }
//             '.' => {
//                 self.advance();
//                 Token::Dot
//             }
//             '>' => {
//                 self.advance();

//                 if self.ch == '=' {
//                     self.advance();
//                     Token::GreaterEqual
//                 } else {
//                     Token::GreaterThan
//                 }
//             }
//             '<' => {
//                 self.advance();
//                 if self.ch == '=' {
//                     self.advance();
//                     Token::LessEqual
//                 } else {
//                     Token::LessThan
//                 }
//             }

//             'a'..='z' | 'A'..='Z' | '_' => {
//                 let word = self.read_identifier();
//                 match word.to_uppercase().as_str() {
//                     "SELECT" => Token::Select,
//                     "FROM" => Token::From,
//                     "WHERE" => Token::Where,
//                     "INSERT" => Token::Insert,
//                     "INTO" => Token::Into,
//                     "UPDATE" => Token::Update,
//                     "SET" => Token::Set,
//                     "DELETE" => Token::Delete,
//                     "CREATE" => Token::Create,
//                     "TABLE" => Token::Table,
//                     "DROP" => Token::Drop,
//                     "AND" => Token::And,
//                     "OR" => Token::Or,
//                     "NOT" => Token::Not,
//                     "IN" => Token::In,
//                     "IS" => Token::Is,
//                     "NULL" => Token::Null,
//                     "AS" => Token::As,
//                     "DISTINCT" => Token::Distinct,
//                     "ORDER" => Token::Order,
//                     "BY" => Token::By,
//                     "GROUP" => Token::Group,
//                     "HAVING" => Token::Having,
//                     "JOIN" => Token::Join,
//                     "INNER" => Token::Inner,
//                     "LEFT" => Token::Left,
//                     "RIGHT" => Token::Right,
//                     "ON" => Token::On,
//                     "LIMIT" => Token::Limit,
//                     "OFFSET" => Token::Offset,

//                     // ── Aggregate Functions ──────────────────
//                     "SUM" => Token::Sum,
//                     "COUNT" => Token::Count,
//                     "MAX" => Token::Max,
//                     "MIN" => Token::Min,
//                     "AVG" => Token::Avg,

//                     // ── Literals / Special Booleans ─────────
//                     "TRUE" => Token::Boolean(true),
//                     "FALSE" => Token::Boolean(false),

//                     // ── Default Identifier ──────────────────
//                     _ => Token::Identifier(word),
//                 }
//             }
//             '0'..='9' => {
//                 let num = self.read_number();
//                 Token::Integer(num.parse::<i64>().unwrap())
//             }

//             '\0' => Token::EOF,

//             _ => {
//                 let ch = self.ch;
//                 self.advance();
//                 Token::Illegal(ch)
//             }
//         }
//     }

//     fn skip_whitespace(&mut self) {
//         while self.ch == ' ' || self.ch == '\t' || self.ch == '\n' || self.ch == '\r' {
//             self.advance();
//         }
//     }

//     pub fn tokenize(&mut self) -> Vec<Token> {
//         let mut tokens = Vec::new();
//         loop {
//             let token = self.next_token();
//             let is_eof = token == Token::EOF;
//             tokens.push(token);
//             if is_eof {
//                 break;
//             }
//         }
//         tokens
//     }
// }

// #[test]
// fn test_basic_select() {
//     let mut lexer = Lexer::new("SELECT * FROM users;");
//     let tokens = lexer.tokenize();
//     assert_eq!(
//         tokens,
//         vec![
//             Token::Select,
//             Token::Star,
//             Token::From,
//             Token::Identifier("users".to_string()),
//             Token::Semicolon,
//             Token::EOF,
//         ]
//     );
// }

// #[test]
// fn test_error_select() {
//     let mut lexer = Lexer::new("SELECT name FROM users WHERE name >= 25;");
//     let tokens = lexer.tokenize();
//     assert_ne!(
//         tokens,
//         vec![
//             Token::Select,
//             Token::Identifier("name".to_string()),
//             Token::From,
//             Token::Identifier("users".to_string()),
//             Token::Where,
//             Token::Identifier("age".to_string()),
//             Token::GreaterEqual,
//             Token::Integer(25),
//             Token::Semicolon,
//             Token::EOF,
//         ]
//     );
// }

// #[test]
// fn test_b_select() {
//     let mut lexer = Lexer::new("SELECT * FROM users WHERE age > 25;");
//     let tokens = lexer.tokenize();
//     assert_eq!(
//         tokens,
//         vec![
//             Token::Select,
//             Token::Star,
//             Token::From,
//             Token::Identifier("users".to_string()),
//             Token::Where,
//             Token::Identifier("age".to_string()),
//             Token::GreaterThan,
//             Token::Integer(25),
//             Token::Semicolon,
//             Token::EOF,
//         ]
//     );
// }

// #[test]
// fn test_ba_select() {
//     let mut lexer = Lexer::new("SELECT name FROM users WHERE age >= 25;");
//     let tokens = lexer.tokenize();
//     assert_eq!(
//         tokens,
//         vec![
//             Token::Select,
//             Token::Identifier("name".to_string()),
//             Token::From,
//             Token::Identifier("users".to_string()),
//             Token::Where,
//             Token::Identifier("age".to_string()),
//             Token::GreaterEqual,
//             Token::Integer(25),
//             Token::Semicolon,
//             Token::EOF,
//         ]
//     );
// }

// #[test]
// fn test_less_equal() {
//     let mut lexer = Lexer::new("age <= 10;");
//     let tokens = lexer.tokenize();
//     assert_eq!(
//         tokens,
//         vec![
//             Token::Identifier("age".to_string()),
//             Token::LessEqual,
//             Token::Integer(10),
//             Token::Semicolon,
//             Token::EOF,
//         ]
//     );
// }

// fn main() {
//     print!("here ")
// }
