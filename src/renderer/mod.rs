pub mod index;

use crate::structure::man::{Command, Editor};
use image::DynamicImage;
use image::GenericImageView;
use image::io::Reader as ImageReader;
use pixels::{Pixels, SurfaceTexture};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::time::{Duration, Instant};
use winit::event::{ElementState, VirtualKeyCode};
use winit::event::{MouseScrollDelta, WindowEvent};
use winit::{
    event::Event,
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

struct Viewport {
    scroll_x: i32,
    scroll_y: i32,
}
struct KeyPressed {
    pressed_at: Instant,
    last_repeat: Instant,
    is_repeating: bool,
}

#[derive(Debug, Deserialize)]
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
#[derive(Debug, Deserialize)]
struct Common {
    lineHeight: i32,
    base: i32,
    scaleW: i32,
    scaleH: i32,
    pages: i32,
    packed: i32,
    alphaChnl: i32,
    redChnl: i32,
    greenChnl: i32,
    blueChnl: i32,
}
#[derive(Debug, Deserialize)]
struct Font {
    common: Common,
    chars: Vec<CharCordinates>,
}

pub fn read_character_colored(
    char_data: &CharCordinates,
    img: &DynamicImage,
    start_x: u32,
    start_y: i32,
    screen_width: usize,
    frame: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
    a: u8,
    font_scale: f32,
) {
    let scaled_width = (char_data.width as f32 * font_scale).round() as u32;
    let scaled_height = (char_data.height as f32 * font_scale).round() as u32;
    for dx in 0..scaled_width {
        for dy in 0..scaled_height {
            let src_x = char_data.x + (dx as f32 / font_scale).floor() as u32;
            let src_y = char_data.y + (dy as f32 / font_scale).floor() as u32;
            let pixel = img.get_pixel(src_x, src_y).0;

            let scaled_xoffset = (char_data.xoffset as f32 * font_scale).round() as i32;
            let scaled_yoffset = (char_data.yoffset as f32 * font_scale).round() as i32;

            let screen_x = start_x as i32 + dx as i32 + scaled_xoffset;
            let screen_y = start_y as i32 + dy as i32 + scaled_yoffset;
            if screen_x < 0 || screen_y < 0 {
                continue;
            }
            if screen_x >= screen_width as i32
                || screen_y >= (frame.len() / 4 / screen_width) as i32
            {
                continue;
            }
            let idx = ((screen_y as u32 * screen_width as u32 + screen_x as u32) * 4) as usize;
            if idx + 4 > frame.len() {
                continue;
            }

            if pixel[3] > 0 {
                frame[idx] = r;
                frame[idx + 1] = g;
                frame[idx + 2] = b;
                frame[idx + 3] = a;
            }
        }
    }
}

fn draw_cursor(
    start_x: u32,
    start_y: i32,
    width: usize,
    frame: &mut [u8],
    line_height: i32,
    cursor_width: i32,
) {
    for dx in 0..cursor_width {
        for dy in 0..line_height {
            let screen_x = start_x + dx as u32;
            let screen_y = start_y as u32 + dy as u32;
            let idx = ((screen_y * width as u32 + screen_x) * 4) as usize;
            if idx + 3 >= frame.len() {
                continue;
            }

            frame[idx] = 255;
            frame[idx + 1] = 255;
            frame[idx + 2] = 255;
            frame[idx + 3] = 255;
        }
    }
}

fn draw_selection_bg(
    start_x: u32,
    start_y: i32,
    width: usize,
    frame: &mut [u8],
    char_width: u32,
    line_height: i32,
    font_scale: f32,
    char_data: &CharCordinates,
) {
    for dx in 0..char_width {
        for dy in 0..line_height {
            let scaled_xoffset = (char_data.xoffset as f32 * font_scale).round() as i32;
            let scaled_yoffset = (char_data.yoffset as f32 * font_scale).round() as i32;

            let screen_x = (start_x as i32 + dx as i32 + scaled_xoffset) as u32;
            let screen_y = (start_y + dy as i32 + scaled_yoffset) as u32;

            let idx = ((screen_y * width as u32 + screen_x) * 4) as usize;
            if idx + 3 >= frame.len() {
                continue;
            }

            // blue-ish selection
            frame[idx] = 50;
            frame[idx + 1] = 100;
            frame[idx + 2] = 200;
            frame[idx + 3] = 255;
        }
    }
}

pub fn handle_key(
    key: VirtualKeyCode,
    editor: &mut Editor,
    shift_pressed: bool,
    ctrl_pressed: bool,
) {
    match key {
        VirtualKeyCode::Back => editor.match_key(Command::Backspace),
        VirtualKeyCode::Return => editor.match_key(Command::Enter),
        VirtualKeyCode::Tab => editor.match_key(Command::Tab),
        VirtualKeyCode::Left => {
            if shift_pressed {
                if editor.cursor.selection_start.is_none() {
                    editor.cursor.selection_start = Some(editor.cursor.char_index);
                }
            } else {
                //normal
                if let Some((start, _)) = editor.get_selection() {
                    editor.cursor.char_index = start;
                    editor.cursor.selection_start = None;
                    return;
                }
            }
            if ctrl_pressed {
                editor.move_to_word_start();
            } else {
                editor.match_key(Command::MoveLeft);
            }
        }
        VirtualKeyCode::Right => {
            if shift_pressed {
                if editor.cursor.selection_start.is_none() {
                    editor.cursor.selection_start = Some(editor.cursor.char_index);
                }
            } else {
                //normal
                if let Some((_, end)) = editor.get_selection() {
                    editor.cursor.char_index = end;
                    editor.cursor.selection_start = None;
                    return;
                }
            }
            if ctrl_pressed {
                editor.move_to_word_end();
            } else {
                editor.match_key(Command::MoveRight);
            }
        }
        VirtualKeyCode::Up => {
            if shift_pressed {
                if editor.cursor.selection_start.is_none() {
                    editor.cursor.selection_start = Some(editor.cursor.char_index);
                }
            } else {
                editor.cursor.selection_start = None;
                editor.match_key(Command::MoveUp);
            }
            // if ctrl_pressed {
            //     // selection
            // } else {
            //     //normal
            // }
        }
        VirtualKeyCode::Down => {
            if shift_pressed {
                if editor.cursor.selection_start.is_none() {
                    editor.cursor.selection_start = Some(editor.cursor.char_index);
                }
            } else {
                editor.cursor.selection_start = None;
                editor.match_key(Command::MoveDown);
            }
            // if ctrl_pressed {
            //     // selection
            // } else {
            //     //normal
            // }
        }
        VirtualKeyCode::A => {
            if ctrl_pressed {
                editor.cursor.selection_start = Some(0);
                editor.cursor.char_index = editor.buffer.char_count();
            }
        }
        VirtualKeyCode::C => {
            if ctrl_pressed {
                editor.copy(editor.get_selection());
            }
        }
        VirtualKeyCode::V => {
            if ctrl_pressed {
                editor.paste();
            }
        }
        VirtualKeyCode::X => {
            if ctrl_pressed {
                editor.cut(editor.get_selection());
            }
        }
        _ => {}
    }
}

pub fn stop_blinking(now: &Instant, cursor_visibe: &mut bool, last_toggle: &mut Instant) {
    *cursor_visibe = true;
    *last_toggle = *now;
}
pub fn start_blinking(
    now: &Instant,
    last_toggle: &mut Instant,
    duration: Duration,
    cursor_visibe: &mut bool,
) {
    if now.duration_since(*last_toggle) >= duration {
        *cursor_visibe = !*cursor_visibe;
        *last_toggle = *now;
    }
}
