mod renderer;
mod structure;
use serde::Deserialize;

use crate::{renderer::index::draw, structure::structure::Editor};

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
fn main() {
    let d = Editor {
        lines: " ".lines().map(|s| s.to_string()).collect(),
        cursor_x: 0,
        cursor_y: 0,
    };
    draw(d);
}
