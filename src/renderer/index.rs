use crate::{CharCordinates, Font, structure::structure::Editor};
use image::GenericImageView;
use pixels::{Pixels, SurfaceTexture};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use winit::event::{ElementState, VirtualKeyCode};
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

pub fn draw_cursor(
    frame: &mut [u8],
    screen_w: usize,
    screen_h: usize,
    x: i32,
    baseline_y: i32,
    scale: f32,
) {
    let height = (35.0 * scale) as i32; // adjust to font height

    for y in 0..height {
        let sx = x;
        let sy = baseline_y + y;

        if sx < 0 || sy < 0 {
            continue;
        }

        let sx = sx as usize;
        let sy = sy as usize;

        if sx >= screen_w || sy >= screen_h {
            continue;
        }

        let idx = (sy * screen_w + sx) * 4;

        frame[idx] = 255;
        frame[idx + 1] = 255;
        frame[idx + 2] = 255;
        frame[idx + 3] = 255;
    }
}

pub fn draw_character(
    frame: &mut [u8],
    screen_w: usize,
    screen_h: usize,
    img: &image::DynamicImage,
    c: &CharCordinates,
    screen_x: i32,
    screen_y: i32,
    scale: f32,
    color: [u8; 3],
) {
    // * scale height and width of character
    let scaled_width = (c.width as f32 * scale) as u32;
    let scaled_height = (c.height as f32 * scale) as u32;

    // * loop through each pixel in the scaled character area
    for y in 0..scaled_height {
        for x in 0..scaled_width {
            // * get corresponding pixel from font image (using inverse of scale)
            let src_x = (x as f32 / scale) as u32;
            let src_y = (y as f32 / scale) as u32;

            // * get pixel from font image
            let pixel = img.get_pixel(c.x + src_x, c.y + src_y);

            // * pixel is an Rgba([r, g, b, a])
            let [r, g, b, a] = pixel.0;

            // * skip transparent pixels
            if a < 10 {
                continue;
            }
            /*
             * calculate position on screen
             * screen_x and screen_y are the top-left corner where the character should be drawn
             * we add x and y to get the position of the current pixel within the character
             */
            let sx = screen_x + x as i32;
            let sy = screen_y + y as i32;
            /*
             * skip pixels that are outside the screen bounds
             * (this can happen with characters near the edges of the screen)
             */
            if sx < 0 || sy < 0 {
                continue;
            }

            let sx = sx as usize;
            let sy = sy as usize;

            if sx >= screen_w || sy >= screen_h {
                continue;
            }

            let idx = (sy * screen_w + sx) * 4;

            frame[idx] = color[0];
            frame[idx + 1] = color[1];
            frame[idx + 2] = color[2];
            frame[idx + 3] = a;
        }
    }
}

pub fn draw(mut code: Editor) {
    // * create event loop and window
    let event_loop = EventLoop::new(); // ❌ no unwrap
    let window = WindowBuilder::new()
        .with_title("Pixel Test")
        .with_inner_size(winit::dpi::LogicalSize::new(1200.0, 600.0))
        .build(&event_loop)
        .unwrap();

    // * size of the window
    let size = window.inner_size();

    // * create surface texture and pixels
    let surface_texture = SurfaceTexture::new(size.width, size.height, &window);
    let mut pixels = Pixels::new(size.width, size.height, surface_texture).unwrap();

    // * load font image
    let img = image::open("D:/game/mi/editor/src/files/Unnamed.png").unwrap();

    // * load font json
    let json_data = std::fs::read_to_string("D:/game/mi/editor/src/files/Unnamed.json").unwrap();
    let font: Font = serde_json::from_str(&json_data).unwrap();

    // * cordinates of characters in font image
    let coords = font.chars;

    // * character map for each character in font image
    let mut char_map: HashMap<u32, CharCordinates> = HashMap::new();
    for c in coords {
        char_map.insert(c.id, c);
    }
    // * line height and base from font json
    let line_height = font.common.line_height;

    let base = font.common.base;
    let mut last_blink = Instant::now();
    let mut cursor_visible = true;
    let mut last_input = Instant::now();
    // * run event loop
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        // * match for event in window
        match event {
            Event::MainEventsCleared => {
                let now = Instant::now();

                // ⛔ Pause blinking for 600ms after input
                if now.duration_since(last_input) > Duration::from_millis(600) {
                    if now.duration_since(last_blink) >= Duration::from_millis(500) {
                        cursor_visible = !cursor_visible;
                        last_blink = now;
                    }
                }

                window.request_redraw();
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::ReceivedCharacter(ch) => {
                    if !ch.is_control() {
                        code.insert(ch);
                        last_input = Instant::now();
                        cursor_visible = true;
                    }
                }
                WindowEvent::KeyboardInput { input, .. } => {
                    if input.state == ElementState::Pressed {
                        if let Some(key) = input.virtual_keycode {
                            match key {
                                VirtualKeyCode::Back => code.backspace(),
                                VirtualKeyCode::Return => code.enter(),
                                VirtualKeyCode::Left => code.move_left(),
                                VirtualKeyCode::Right => code.move_right(),
                                VirtualKeyCode::Up => code.move_up(),
                                VirtualKeyCode::Down => code.move_down(),
                                _ => {}
                            }
                            last_input = Instant::now();
                            cursor_visible = true;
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

                // * x center of the screen
                // let mut x = size.width as i32 / 2;

                // * y center of the screen
                // let mut y = size.height as i32 / 2;
                let scale = 0.5;

                let start_x = 80;
                let mut y: i32 = 80;
                for (line_idx, line) in code.lines.iter().enumerate() {
                    let mut x = start_x;
                    let baseline_y = y + (base as f32 * scale) as i32;

                    for (char_idx, ch) in line.chars().enumerate() {
                        if cursor_visible && line_idx == code.cursor_y && char_idx == code.cursor_x
                        {
                            draw_cursor(frame, width, height, x, baseline_y, scale);
                        }

                        // then draw character
                        if let Some(c) = char_map.get(&(ch as u32)) {
                            draw_character(
                                frame,
                                width,
                                height,
                                &img,
                                c,
                                x + (c.xoffset as f32 * scale) as i32,
                                baseline_y + (c.yoffset as f32 * scale) as i32,
                                scale,
                                [255, 255, 255],
                            );
                            x += (c.xadvance as f32 * scale) as i32;
                        }
                        if cursor_visible
                            && line_idx == code.cursor_y
                            && code.cursor_x == line.chars().count()
                        {
                            draw_cursor(frame, width, height, x, baseline_y, scale);
                        }
                    }
                    // * move to next line
                    y += (line_height as f32 * scale) as i32; // line height (tweak this)
                }
                pixels.render().unwrap();
            }

            Event::MainEventsCleared => {
                window.request_redraw();
            }

            _ => {}
        }
    });
}
