use crate::structure::man::{Command, Editor};
use image::GenericImageView;
// use image::GenericImageView;
use pixels::{Pixels, SurfaceTexture};
// use std::collections::HashMap;
use image::DynamicImage;
use image::io::Reader as ImageReader;
use serde::Deserialize;
use serde::de::value;
use serde_json::map::Keys;
use std::any::Any;
use std::collections::HashMap;
use std::collections::HashSet;
use std::ops::Index;
use std::time::{Duration, Instant};
use std::{array, fs};
use winit::event::{ElementState, VirtualKeyCode};
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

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
pub fn handle_key(key: VirtualKeyCode, editor: &mut Editor) {
    match key {
        VirtualKeyCode::Back => editor.match_key(Command::Backspace),
        VirtualKeyCode::Return => editor.match_key(Command::Enter),
        VirtualKeyCode::Tab => editor.match_key(Command::Tab),
        VirtualKeyCode::Left => editor.match_key(Command::MoveLeft),
        VirtualKeyCode::Right => editor.match_key(Command::MoveRight),
        VirtualKeyCode::Up => editor.match_key(Command::MoveUp),
        VirtualKeyCode::Down => editor.match_key(Command::MoveDown),

        _ => {}
    }
}
pub fn read_character(
    char_data: &CharCordinates,
    img: &DynamicImage,
    start_x: u32,
    start_y: u32,
    screen_width: usize,
    frame: &mut [u8],
) {
    for x in char_data.x..char_data.x + char_data.width {
        for y in char_data.y..char_data.y + char_data.height {
            let pixel = img.get_pixel(x, y).0;
            let screen_x =
                (start_x as i32 + (x as i32 - char_data.x as i32) + char_data.xoffset) as i32;
            let screen_y =
                (start_y as i32 + (y as i32 - char_data.y as i32) + char_data.yoffset) as i32;
            if screen_x < 0 || screen_y < 0 {
                continue;
            }
            let screen_x = screen_x as u32;
            let screen_y = screen_y as u32;
            if screen_x >= screen_width as u32
                || screen_y >= (frame.len() as u32 / 4 / screen_width as u32)
            {
                continue;
            }
            let idx = ((screen_y * screen_width as u32 + screen_x) * 4) as usize;
            if idx + 3 >= frame.len() {
                continue;
            }
            if pixel[3] > 0 {
                frame[idx] = 255;
                frame[idx + 1] = 255;
                frame[idx + 2] = 255;
                frame[idx + 3] = 255;
            }
        }
    }
}
fn draw_cursor(
    start_x: u32,
    start_y: u32,
    width: usize,
    frame: &mut [u8],
    line_height: i32,
    cursor_width: i32,
) {
    for dx in 0..cursor_width {
        for dy in 0..line_height {
            let screen_x = start_x + dx as u32;
            let screen_y = start_y + dy as u32;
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
pub fn render() {
    let mut glyph_map: HashMap<u32, CharCordinates> = HashMap::new();
    let event_loop = EventLoop::new(); // ❌ no unwrap
    let mut data =
        fs::read_to_string("/home/niraj/Documents/eng/coder-eng/src/files/Unnamed.json").unwrap();
    let json: Font = serde_json::from_str(&data).unwrap();
    for glyph in json.chars {
        glyph_map.insert(glyph.id, glyph);
    }
    let common = json.common;
    let mut key_state: HashMap<VirtualKeyCode, KeyPressed> = HashMap::new();
    let line_height = 43;
    // let chars_json_array = json["chars"];
    let img: image::DynamicImage =
        ImageReader::open("/home/niraj/Documents/eng/coder-eng/src/files/Unnamed.png")
            .unwrap()
            .decode()
            .unwrap();
    let window = WindowBuilder::new()
        .with_title("Pixel Test")
        .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .unwrap();

    let size = window.inner_size();
    let mut editor = Editor::new();
    let surface_texture = SurfaceTexture::new(size.width, size.height, &window);
    let mut pixels = Pixels::new(size.width, size.height, surface_texture).unwrap();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;
        match event {
            Event::MainEventsCleared => {
                let now = Instant::now();
                for (key, state) in key_state.iter_mut() {
                    if !state.is_repeating {
                        // ⏳ initial delay (200ms)
                        if now.duration_since(state.pressed_at) >= Duration::from_millis(200) {
                            handle_key(*key, &mut editor);
                            state.last_repeat = now;
                            state.is_repeating = true;
                        }
                    } else {
                        // ⚡ fast repeat (50ms)
                        if now.duration_since(state.last_repeat) >= Duration::from_millis(50) {
                            handle_key(*key, &mut editor);
                            state.last_repeat = now;
                        }
                    }
                }
                window.request_redraw();
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::ReceivedCharacter(ch) => {
                    if !ch.is_control() {
                        editor.match_key(Command::Insert(ch));
                    }
                }
                WindowEvent::KeyboardInput { input, .. } => {
                    if let Some(key) = input.virtual_keycode {
                        match input.state {
                            ElementState::Pressed => {
                                if !key_state.contains_key(&key) {
                                    let now = Instant::now();
                                    handle_key(key, &mut editor);
                                    key_state.insert(
                                        key,
                                        KeyPressed {
                                            pressed_at: now,
                                            last_repeat: now,
                                            is_repeating: false,
                                        },
                                    );
                                }
                            }
                            ElementState::Released => {
                                key_state.remove(&key);
                            }
                        }
                    }
                }
                _ => {}
            },

            Event::RedrawRequested(_) => {
                // * create frame
                let frame = pixels.frame_mut();

                // * make frame black
                for pixel in frame.chunks_exact_mut(4) {
                    pixel[0] = 0;
                    pixel[1] = 0;
                    pixel[2] = 0;
                    pixel[3] = 255;
                }

                // * width of the screen
                let height = size.height as usize;
                let width = size.width as usize;
                let max_width = size.width as i32 - 80;
                let base_x: u32 = 80;

                // * height of the screen

                let mut y: u32 = 80;
                let mut global_i = 0;

                let mut last_x = base_x;
                let mut last_y = y;
                let cursor = editor.cursor.char_index;
                if editor.buffer.text.len_chars() == 0 {
                    draw_cursor(base_x, y, width, frame, common.lineHeight, 2);
                }
                for i in 0..editor.buffer.text.len_lines() {
                    let mut start_x: u32 = base_x;
                    let line = editor.buffer.text.line(i);
                    for c in line.chars() {
                        if global_i == cursor {
                            draw_cursor(start_x, y, width, frame, common.lineHeight, 2);
                        }

                        if c == '\n' {
                            // 🔥 draw cursor BEFORE moving line

                            global_i += 1;
                            start_x = base_x;
                            y += line_height;
                            continue;
                        }

                        // normal characters

                        let id = c as u32;
                        if let Some(data_char) = glyph_map.get(&id) {
                            let demo_start = start_x + data_char.xadvance as u32;
                            if demo_start > max_width as u32 {
                                start_x = base_x;
                                y += line_height;
                            }

                            read_character(data_char, &img, start_x, y, width, frame);
                            start_x += data_char.xadvance;
                        }

                        global_i += 1;
                    }
                    if global_i == cursor {
                        draw_cursor(start_x, y, width, frame, common.lineHeight, 2);
                    }
                }

                pixels.render().unwrap();
            }
            _ => {}
        }
    });
}
