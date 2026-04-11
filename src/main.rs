mod parser;
mod renderer;
mod structure;
use serde::Deserialize;

#[derive(Deserialize)]
struct Font {
    chars: Vec<CharCordinates>,
    common: Common, // ✅ add this
}

#[derive(Deserialize)]
struct Common {
    #[serde(rename = "lineHeight")]
    line_height: u32,

    base: u32, // baseline (VERY important)
}

#[derive(Deserialize)]
pub struct CharCordinates {
    id: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    xoffset: i32,
    yoffset: i32,
    xadvance: u32,
}
fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "fn" | "let" | "mut" | "if" | "else" | "for" | "while" | "return"
    )
}
// fn customTokenizer(line: &str) -> Vec<(TokenType, String)> {
//     let mut tokenized = Vec::new();
//     let mut temp = String::new();
//     for character in line.chars() {
//         if character.is_whitespace() {
//             if (temp.len() > 0) {
//                 if (is_keyword(&temp)) {
//                     tokenized.push((TokenType::Keyword, temp.clone()));
//                     temp.clear();
//                     tokenized.push((TokenType::Whitespace, " ".to_string()));
//                 } else {
//                     println!("Identifier: '{}'", temp);
//                     tokenized.push((TokenType::Identifier, temp.clone()));
//                     temp.clear();
//                     tokenized.push((TokenType::Whitespace, " ".to_string()));
//                 }
//             }
//         } else if character.is_ascii_digit() {
//             if (temp.len() > 0) {
//                 if let Some(last_char) = temp.chars().last() {
//                     if last_char.is_alphabetic() || last_char == '_' {
//                         println!("Identifier:- '{}'", temp);
//                         temp.push(character);
//                     } else if {
//                         println!("Number: '{}'", temp);
//                         temp.push(character);
//                     }else {
//                         tokenized.push((TokenType::Number, temp.clone()));
//                         temp.clear();
//                     }
//                 }
//             }
//             temp.push(character);
//             println!("Number: '{}'", character);
//         } else if character.is_alphabetic() || character == '_' {
//             if (is_keyword(&temp)) {
//                 println!("keyword: '{}'", temp);
//                 tokenized.push((TokenType::Keyword, temp.clone()));
//                 temp.clear();
//             }
//             temp.push(character);
//             println!("Identifier: '{}'", character);
//         } else if character == '"' {
//             println!("String delimiter: '{}'", character);
//         } else {
//             println!("Symbol: '{}'", character);
//         }
//     }
//     return tokenized;
// }
fn main() {
    renderer::index::render();

    // print!("{:?}", customTokenizer("let name= 100;"));
    // let d = Editor {
    //     lines: " ".lines().map(|s| s.to_string()).collect(),
    //     cursor_x: 0,
    //     cursor_y: 0,
    // };
    // draw(d);
}
