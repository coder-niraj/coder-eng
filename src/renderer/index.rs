use crate::buffer;
use crate::buffer::index::Tokenization;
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
pub fn render() {
    let mut viewport = Viewport {
        scroll_x: 0,
        scroll_y: 0,
    };
    let mut ctrl_pressed: bool = false;
    let mut shift_pressed: bool = false;
    let mut cursor_visibe: bool = true;
    let mut last_toggle: Instant = Instant::now();
    let blink_interval: Duration = Duration::from_millis(500);
    let mut last_input_time: Instant = Instant::now();
    let idle_delay: Duration = Duration::from_millis(200);
    let mut font_scale = 0.5;
    let mut glyph_map: HashMap<u32, CharCordinates> = HashMap::new();
    let event_loop = EventLoop::new(); // ❌ no unwrap
    let mut data = fs::read_to_string("D:/code/coder-eng/src/files/Unnamed.json").unwrap();
    let json: Font = serde_json::from_str(&data).unwrap();
    for glyph in json.chars {
        glyph_map.insert(glyph.id, glyph);
    }
    let common = json.common;
    let mut key_state: HashMap<VirtualKeyCode, KeyPressed> = HashMap::new();
    let line_height = 43;
    // let chars_json_array = json["chars"];
    let img: image::DynamicImage = ImageReader::open("D:/code/coder-eng/src/files/Unnamed.png")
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
                let now: Instant = Instant::now();
                let is_idle = now.duration_since(last_input_time) >= idle_delay;

                if !is_idle {
                    stop_blinking(&now, &mut cursor_visibe, &mut last_toggle);
                } else {
                    start_blinking(&now, &mut last_toggle, blink_interval, &mut cursor_visibe);
                }
                for (key, state) in key_state.iter_mut() {
                    if !state.is_repeating {
                        // ⏳ initial delay (200ms)
                        if now.duration_since(state.pressed_at) >= Duration::from_millis(200) {
                            handle_key(*key, &mut editor, shift_pressed, ctrl_pressed);
                            state.last_repeat = now;
                            state.is_repeating = true;
                        }
                    } else {
                        // ⚡ fast repeat (50ms)
                        if now.duration_since(state.last_repeat) >= Duration::from_millis(50) {
                            handle_key(*key, &mut editor, shift_pressed, ctrl_pressed);
                            state.last_repeat = now;
                        }
                    }
                }
                window.request_redraw();
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::ReceivedCharacter(ch) => {
                    println!("CHAR: {:?}", ch);
                    if !ch.is_control() {
                        editor.match_key(Command::Insert(ch));
                    }
                }

                WindowEvent::KeyboardInput { input, .. } => {
                    if let Some(key) = input.virtual_keycode {
                        match input.state {
                            ElementState::Pressed => {
                                if key == VirtualKeyCode::LShift || key == VirtualKeyCode::RShift {
                                    shift_pressed = true;
                                }
                                if key == VirtualKeyCode::LControl
                                    || key == VirtualKeyCode::RControl
                                {
                                    ctrl_pressed = true;
                                }
                                last_input_time = Instant::now();
                                cursor_visibe = true;
                                if !key_state.contains_key(&key) {
                                    let now = Instant::now();
                                    handle_key(key, &mut editor, shift_pressed, ctrl_pressed);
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
                                if key == VirtualKeyCode::LShift || key == VirtualKeyCode::RShift {
                                    shift_pressed = false;
                                }
                                if key == VirtualKeyCode::LControl
                                    || key == VirtualKeyCode::RControl
                                {
                                    ctrl_pressed = false;
                                }
                                key_state.remove(&key);
                            }
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    match delta {
                        MouseScrollDelta::LineDelta(_, y) => {
                            viewport.scroll_y -= (y * 30.0) as i32;
                        }
                        MouseScrollDelta::PixelDelta(pos) => {
                            viewport.scroll_y -= pos.y as i32;
                        }
                    }
                    let scaled_line_height = (line_height as f32 * font_scale).round() as i32;
                    let top_padding = 80;
                    let bottom_padding = 80;

                    let total_content_height = editor.buffer.len_lines() as i32
                        * scaled_line_height
                        + top_padding
                        + bottom_padding;

                    let max_scroll = (total_content_height - size.height as i32).max(0);
                    viewport.scroll_y = viewport.scroll_y.clamp(0, max_scroll);
                }
                _ => {}
            },

            Event::RedrawRequested(_) => {
                let selection: Option<(usize, usize)> =
                    if let Some(start) = editor.cursor.selection_start {
                        let end = editor.cursor.char_index;
                        Some(if (start > end) {
                            (end, start)
                        } else {
                            (start, end)
                        })
                    } else {
                        None
                    };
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

                let mut y: i32 = (80 - viewport.scroll_y) as i32;
                let mut global_i: usize = 0;

                let cursor: usize = editor.cursor.char_index;
                if editor.buffer.char_count() == 0 {
                    if cursor_visibe {
                        // draw_cursor(base_x, y, width, frame, common.lineHeight, 2);
                        draw_cursor(
                            base_x,
                            y,
                            width,
                            frame,
                            (common.lineHeight as f32 * font_scale) as i32,
                            (2.0 * font_scale) as i32,
                        );
                    }
                }
                let mut tokenizer = Tokenization::new(&editor.buffer.text);
                let tokenised = tokenizer.tokenizer();
                let final_tokenized =
                    tokenizer.get_colored_tokens(tokenised, editor.buffer.char_count());
                for i in 0..editor.buffer.len_lines() {
                    let line_number = (i + 1).to_string();
                    let max_digits = editor.buffer.len_lines().to_string().len();
                    let current_digits = line_number.len();

                    // let padding = (max_digits - current_digits) as u32 * 10;
                    //  // approx char width
                    let approx_char_width = (10.0 * font_scale).round() as u32;
                    let padding = (max_digits - current_digits) as u32 * approx_char_width;
                    let mut number_x = 10 + padding;

                    for ch in line_number.chars() {
                        if let Some(data_char) = glyph_map.get(&(ch as u32)) {
                            read_character_colored(
                                data_char, &img, number_x, y, width, frame, 155, 155, 155, 155,
                                font_scale,
                            );
                            number_x += (data_char.xadvance as f32 * font_scale).round() as u32;
                            // number_x += data_char.xadvance;
                        }
                    }
                    let mut start_x: u32 = base_x;
                    let line = editor.buffer.get_line_by_start_index(i);
                    for c in line.chars() {
                        if let Some((sel_start, sel_end)) = selection {
                            if (global_i >= sel_start && global_i < sel_end) {
                                if let Some(data_char) = glyph_map.get(&(c as u32)) {
                                    draw_selection_bg(
                                        start_x,
                                        y,
                                        width,
                                        frame,
                                        (data_char.xadvance as f32 * font_scale).round() as u32,
                                        (common.lineHeight as f32 * font_scale).round() as i32,
                                        font_scale,
                                        data_char,
                                    );
                                }
                            }
                        }
                        if global_i == cursor {
                            if cursor_visibe {
                                // draw_cursor(start_x, y, width, frame, common.lineHeight, 2);
                                draw_cursor(
                                    start_x,
                                    y,
                                    width,
                                    frame,
                                    (common.lineHeight as f32 * font_scale) as i32,
                                    (2.0 * font_scale) as i32,
                                );
                            }
                        }

                        // if c == '\n' {
                        //     // 🔥 draw cursor BEFORE moving line

                        //     global_i += 1;
                        //     start_x = base_x;
                        //     y += line_height;
                        //     continue;
                        // }

                        // normal characters

                        let id = c as u32;
                        if let Some(data_char) = glyph_map.get(&id) {
                            // let demo_start = start_x + data_char.xadvance as u32;
                            let demo_start =
                                start_x + (data_char.xadvance as f32 * font_scale).round() as u32;
                            if demo_start > max_width as u32 {
                                start_x = base_x;
                                // y += line_height;
                                y += (line_height as f32 * font_scale).round() as i32;
                            }
                            let [r, g, b, a] = final_tokenized[global_i];
                            read_character_colored(
                                data_char, &img, start_x, y, width, frame, r, g, b, a, font_scale,
                            );
                            // start_x += data_char.xadvance;
                            start_x += (data_char.xadvance as f32 * font_scale).round() as u32;
                        }

                        global_i += 1;
                    }
                    if global_i == cursor {
                        if cursor_visibe {
                            // draw_cursor(start_x, y, width, frame, common.lineHeight, 2);
                            draw_cursor(
                                start_x,
                                y,
                                width,
                                frame,
                                (common.lineHeight as f32 * font_scale) as i32,
                                (2.0 * font_scale) as i32,
                            );
                        }
                    }
                    y += (line_height as f32 * font_scale).round() as i32;
                    // y += line_height;
                }

                pixels.render().unwrap();
            }
            _ => {}
        }
    });
}
