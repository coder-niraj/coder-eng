use crate::structure::man::{Command, Editor};
use image::GenericImageView;
// use image::GenericImageView;
use pixels::{Pixels, SurfaceTexture};
// use std::collections::HashMap;
use image::DynamicImage;
use image::io::Reader as ImageReader;
use serde::Deserialize;
use serde::de::value;
use std::collections::HashMap;
use std::ops::Index;
use std::time::{Duration, Instant};
use std::{array, fs};
use winit::event::{ElementState, VirtualKeyCode};
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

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
struct Font {
    chars: Vec<CharCordinates>,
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
fn draw_cursor(start_x: u32, y: u32, width: usize, frame: &mut [u8]) {
    for x in 0..2 {
        for y in 0..20 {
            let screen_x = (start_x as i32 + (x as i32 - 2 as i32) + 2) as i32;
            let screen_y = (y as i32 + (y as i32 - 20 as i32) + 20) as i32;
            let idx = ((screen_y * width as i32 + screen_x) * 4) as usize;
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
    let mut data = fs::read_to_string("D:/game/mi/editor/src/files/Unnamed.json").unwrap();
    let json: Font = serde_json::from_str(&data).unwrap();
    for glyph in json.chars {
        glyph_map.insert(glyph.id, glyph);
    }
    let line_height = 43;
    // let chars_json_array = json["chars"];
    let img: image::DynamicImage = ImageReader::open("D:/game/mi/editor/src/files/Unnamed.png")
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
                let width = size.width as usize;

                // * height of the screen
                let height = size.height as usize;

                let scale = 0.5;
                let max_width = size.width as i32 - 80;
                let base_x: u32 = 80;
                let mut y: u32 = 80;
                let mut current_i = 0;
                let cursor = editor.cursor.char_index;
                for i in 0..editor.buffer.text.len_lines() {
                    let mut start_x: u32 = base_x;
                    let line = editor.buffer.text.line(i);
                    for (i, c) in line.chars().enumerate() {
                        if (c == '\n') {
                            continue;
                        }
                        let id = c as u32;
                        if let Some(data_char) = glyph_map.get(&id) {
                            if (start_x + data_char.xadvance) as i32 > max_width {
                                start_x = base_x;
                                y += line_height;
                            }
                            if (current_i == cursor) {
                                draw_cursor(start_x, y, width, frame)
                            }
                            read_character(data_char, &img, start_x, y, width, frame);
                            start_x += data_char.xadvance;
                            current_i += 1;
                        }
                    }
                    y += line_height;
                }
                pixels.render().unwrap();
            }
            _ => {}
        }
    });
}
