use rhip8::cpu::{CPU, DISPLAY_HEIGHT, DISPLAY_WIDTH};
use rhip8::squarewave::SquareWave;
use sdl3::audio::{AudioFormat, AudioSpec};
use sdl3::event::Event;
use sdl3::keyboard::{Keycode, Scancode};
use sdl3::pixels::PixelFormat;
use sdl3::render::ScaleMode;
use sdl3::render::TextureAccess;
use std::env;
use std::process;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const KEYMAP: [Scancode; 16] = [
    // 16 because chip-8's keyboard has 16 keys
    Scancode::X,  // 0x0
    Scancode::_1, // 0x1
    Scancode::_2, // 0x2
    Scancode::_3, // 0x3z
    Scancode::Q,  // 0x4
    Scancode::W,  // 0x5
    Scancode::E,  // 0x6
    Scancode::A,  // 0x7
    Scancode::S,  // 0x8
    Scancode::D,  // 0x9
    Scancode::Z,  // 0xA
    Scancode::C,  // 0xB
    Scancode::_4, // 0xC
    Scancode::R,  // 0xD
    Scancode::F,  // 0xE
    Scancode::V,  // 0xF
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprint!("Usage: {} <rom_path>", args[0]);
        process::exit(1);
    }
    let rom_path = &args[1];

    let mut cpu = CPU::new();
    cpu.load_rom_from_file(rom_path)?;

    const SCALE: u32 = 20;
    const CYCLES_PER_FRAME: usize = 10; // 10 cycles per frame, 60 fps -> 600 cycles per second

    let sdl_context = sdl3::init()?;
    let video_subsystem = sdl_context.video()?;
    let window = video_subsystem
        .window(
            "CHIP-8",
            DISPLAY_WIDTH as u32 * SCALE,
            DISPLAY_HEIGHT as u32 * SCALE,
        )
        .position_centered()
        .build()?;

    let mut canvas = window.into_canvas();
    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator.create_texture(
        Some(PixelFormat::RGBA8888),
        TextureAccess::Streaming,
        DISPLAY_WIDTH as u32,
        DISPLAY_HEIGHT as u32,
    )?;
    texture.set_scale_mode(ScaleMode::Nearest);

    let audio_subsystem = sdl_context.audio()?;
    let source_freq = 44100; // desired audio sampling frequency, but sdl3 will modify it if it is different from the physical device (usually 44100hz or 48000hz)
    let source_spec = AudioSpec {
        freq: Some(source_freq),
        channels: Some(1),
        format: Some(AudioFormat::f32_sys()),
    };
    let buzzer_flag = Arc::new(AtomicBool::new(false));
    let device = audio_subsystem.open_playback_stream(
        &source_spec,
        SquareWave {
            phase_inc: 440.0 / source_freq as f32, // 440hz is tone frequency of the 'beep'
            phase: 0.0,
            volume: 0.25,
            buffer: Vec::with_capacity(100), // 100 is just placeholder, we don't know how much bytes will sdl3 request
            buzzer_flag: Arc::clone(&buzzer_flag),
        },
    )?;
    device.resume().expect("Failed to start playback");

    let mut rgba = vec![0u8; DISPLAY_WIDTH * DISPLAY_HEIGHT * 4];
    let pitch = DISPLAY_WIDTH * 4;
    let mut event_pump = sdl_context.event_pump()?;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    scancode: Some(sc),
                    repeat: false,
                    ..
                } => {
                    if let Some(i) = KEYMAP.iter().position(|&k| k == sc) {
                        cpu.keyboard[i] = true;
                        println!("{} is pressed", i)
                    }
                }
                Event::KeyUp {
                    scancode: Some(sc), ..
                } => {
                    if let Some(i) = KEYMAP.iter().position(|&k| k == sc) {
                        cpu.keyboard[i] = false;
                        println!("{} is released", i)
                    }
                }
                _ => {}
            }
        }

        let display = &cpu.display;
        for y in 0..DISPLAY_HEIGHT {
            for x in 0..DISPLAY_WIDTH {
                let idx = (y * DISPLAY_WIDTH + x) * 4; // 4 is size of rbga vector
                if display[y * DISPLAY_WIDTH + x] {
                    rgba[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
                } else {
                    rgba[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
                }
            }
        }

        texture.update(None, &rgba, pitch)?;
        canvas.clear();
        canvas.copy(&texture, None, None)?;
        canvas.present();

        for _ in 0..CYCLES_PER_FRAME {
            cpu.step();
        }
        cpu.tick_timers();

        buzzer_flag.store(cpu.sound_timer > 0, std::sync::atomic::Ordering::Relaxed);

        std::thread::sleep(Duration::from_millis(16)); // 60 fps
    }

    Ok(())
}
