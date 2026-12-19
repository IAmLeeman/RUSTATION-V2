// RUSTATION V2.0//
// ULTRAVIOLENCE //
// main.rs //
// 19/12/2026 //

mod cpu;
mod memory;
mod bios;
mod gpu;
mod monitoring; // monitoring.rs

use memory::ram::Ram;
use bios::bios::BIOS;

use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::event::{Event, WindowEvent};
use monitoring::Screen;

extern crate sdl2;

const SCREEN_WIDTH: u32 = 800;
const SCREEN_HEIGHT: u32 = 600;

fn main(){

    let sdl_context = sdl2::init().unwrap(); // Initialise SDL2.
    let ttf_context = sdl2::ttf::init().unwrap(); // Initialise TTF.
    let video_subsystem = sdl_context.video().unwrap(); // Initialize the video_subsystem
    let font = ttf_context.load_font("VCR_OSD_MONO.ttf", 24).unwrap(); // Initialize the true type font.

    let screen = Screen::new(       // Creates Screen through Monitoring::Screen
        "Monitoring".to_string(),
        SCREEN_WIDTH, 
        SCREEN_HEIGHT
    );

    let emu_screen = Screen::new(   // Creates the emulator screen through Monitoring::Screen
        "RUSTATION V2".to_string(),
        SCREEN_WIDTH,
        SCREEN_HEIGHT
    );

    let window = screen.init_screen(&video_subsystem); // This creates the monitoring screen.

    let mut canvas = window.into_canvas()
        .build()
        .unwrap();

    let monitoring_id = canvas.window().id(); // Gets window ID.
    let mut canvas = Some(canvas);

    let emu_window = emu_screen.init_screen(&video_subsystem);

    let mut emu_canvas = emu_window.into_canvas()
        .build()
        .unwrap();
    let emulator_id = emu_canvas.window().id();
    let mut emu_canvas = Some(emu_canvas);

    
    let mut monitoring_open = true;
    let mut emulator_open = true;

    println!("Rustation V2 Booting");

    let mut memory = Ram::new();
    memory.write(0x1234, 42);
    println!("Memory at 0x1234: {}", memory.read(0x1234)); //Prints value at 0x1234
    // Should return 42.

    let bios = BIOS::load("SCPH7501.BIN").expect("failed to load BIOS");
    println!("SCPH7501.BIN loaded, size:{} bytes", bios.data.len());

    let mut event_pump = sdl_context.event_pump().unwrap();

    
    

    println!("Monitoring ID: {}", monitoring_id);
    println!("Emulator ID: {}", emulator_id);

    'running: loop {        // Boiler plate loop code
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,

                Event::Window {
                    window_id,
                    win_event: WindowEvent::Close,
                    ..
                } => {

                if window_id == monitoring_id {
                    println!("Monitoring window requested closure");
                    monitoring_open = false;
                    canvas = None;
                    println!("Monitoring window closed");
                }
                else if window_id == emulator_id {
                    println!("RUSTATION window requested closure");
                    emulator_open = false;
                    emu_canvas = None;
                    println!("Emulator window closed");
                }
                if !monitoring_open && !emulator_open {
                    break 'running;
                } 
            },
                _ => {}
        }
    
        

        if let Some(canvas) = canvas.as_mut() {
            canvas.clear();


            monitoring::display_text(  // Ratchet way of doing this, cycle an array instead.
                canvas,
                &font,
                &format!("BIOS COPIED TO MEMORY, {}KB", bios.data.len() / 1024), // Place holder text
                20,
                20,
            );
            monitoring::display_text(
                canvas,
                &font,
                "[FUCK MODEXUS]: TRUE",
                20,
                50,
            );
            monitoring::display_text(
                canvas,
                &font,
                "YOU'LL NEVER SEE IT COMING",
                20,
                70,
            );
            canvas.present();
        }

        }
    }

}

