//0000-0000-Lic Pro Controller
//3537-1041-Zikway HID gamepad

use sdl3::event::Event;
use sdl3::gamepad::{Axis, Button, Gamepad};
use sdl3::keyboard::{Keycode, Scancode};
use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let gamepad_subsystem = sdl.gamepad()?;

    let window = video
        .window("Rust SDL3 2D + Controller", 800, 600)
        .position_centered()
        .build()?;

    let mut canvas = window.into_canvas();
    let mut event_pump = sdl.event_pump()?;

    // Keep the opened Gamepad alive; dropping it closes the device
    let mut active_gamepad: Option<Gamepad> = None;

    let mut player = FRect::new(100.0, 100.0, 50.0, 50.0);
    let speed = 300.0; // pixels per second
    let deadzone = 8000.0; // ignore minor thumbstick drift (range is -32768..32767)
    let mut last_frame = Instant::now();

    'running: loop {
        let now = Instant::now();
        let dt = now.duration_since(last_frame).as_secs_f32();
        last_frame = now;

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                }
                | Event::ControllerButtonDown {
                    button: Button::Back,
                    ..
                } => break 'running,

                // Fires on startup for connected controllers AND when hotplugged
                Event::ControllerDeviceAdded { which, .. } => {
                    if active_gamepad.is_none() {
                        if let Ok(gp) = gamepad_subsystem.open(sdl3::sys::joystick::SDL_JoystickID(which)) {
                            println!("Connected: {}", gp.name().unwrap_or_default());
                            active_gamepad = Some(gp);
                        }
                    }
                }

                // Clean up if the active controller is unplugged
                Event::ControllerDeviceRemoved { which, .. } => {
                    if let Some(ref gp) = active_gamepad {
                        if gp.id().ok() == Some(sdl3::sys::joystick::SDL_JoystickID(which)) {
                            println!("Controller disconnected");
                            active_gamepad = None;
                        }
                    }
                }
                _ => {}
            }
        }

        // Accumulate movement vector from both keyboard and controller
        let mut move_x = 0.0_f32;
        let mut move_y = 0.0_f32;

        // 1. Keyboard input
        let keys = event_pump.keyboard_state();
        if keys.is_scancode_pressed(Scancode::W) {
            move_y -= 1.0;
        }
        if keys.is_scancode_pressed(Scancode::S) {
            move_y += 1.0;
        }
        if keys.is_scancode_pressed(Scancode::A) {
            move_x -= 1.0;
        }
        if keys.is_scancode_pressed(Scancode::D) {
            move_x += 1.0;
        }

        // 2. Gamepad input (Left Stick + D-Pad)
        if let Some(ref gp) = active_gamepad {
            let raw_x = gp.axis(Axis::LeftX) as f32;
            let raw_y = gp.axis(Axis::LeftY) as f32;

            if raw_x.abs() > deadzone {
                move_x += raw_x / 32767.0;
            }
            if raw_y.abs() > deadzone {
                move_y += raw_y / 32767.0;
            }

            if gp.button(Button::DPadUp) {
                move_y -= 1.0;
            }
            if gp.button(Button::DPadDown) {
                move_y += 1.0;
            }
            if gp.button(Button::DPadLeft) {
                move_x -= 1.0;
            }
            if gp.button(Button::DPadRight) {
                move_x += 1.0;
            }
        }

        // Clamp diagonal/combined input so speed doesn't exceed 1.0x
        let len = (move_x * move_x + move_y * move_y).sqrt();
        if len > 1.0 {
            move_x /= len;
            move_y /= len;
        }

        player.x += move_x * speed * dt;
        player.y += move_y * speed * dt;

        // 1. Clear background
        canvas.set_draw_color(Color::RGB(25, 25, 35));
        canvas.clear();

        // 2. Draw filled rectangle
        canvas.set_draw_color(Color::RGB(80, 200, 120));
        canvas.fill_rect(player)?;

        // 3. Draw rectangle outline
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.draw_rect(FRect::new(50.0, 50.0, 700.0, 500.0))?;

        // 4. Draw a line
        canvas.set_draw_color(Color::RGB(255, 100, 100));
        canvas.draw_line(FPoint::new(0.0, 0.0), FPoint::new(800.0, 600.0))?;

        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
