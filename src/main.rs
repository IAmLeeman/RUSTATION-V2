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

use gpu::rasterizer::Framebuffer;

use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::event::{Event, WindowEvent};
use sdl2::pixels::PixelFormatEnum;

use monitoring::Screen;
use gpu::rasterizer::Vertex;

extern crate sdl2;

const SCREEN_WIDTH: u32 = 800;
const SCREEN_HEIGHT: u32 = 600;

fn main(){

    let mut framebuffer = Framebuffer{
        width: 800,
        height: 600,
        pixels: vec![0; 800 * 600],
    };
    let sdl_context = sdl2::init().unwrap(); // Initialise SDL2.
    let ttf_context = sdl2::ttf::init().unwrap(); // Initialise TTF.
    let video_subsystem = sdl_context.video().unwrap(); // Initialize the video_subsystem
    let font = ttf_context.load_font("VCR_OSD_MONO.ttf", 24).unwrap(); // Initialize the true type font.

    let screen = Screen::new(       // Accesses monitoring screen through Monitoring::Screen
        "Monitoring".to_string(),
        SCREEN_WIDTH, 
        SCREEN_HEIGHT
    );

    let emu_screen = Screen::new(   // Accesses the emulator screen through Monitoring::Screen
        "RUSTATION V2".to_string(),
        SCREEN_WIDTH,
        SCREEN_HEIGHT
    );

    let emu_window = emu_screen.init_screen(&video_subsystem); // Creates the emulator screen.
    let window = screen.init_screen(&video_subsystem); // This creates the monitoring screen.

    let mut canvas = window.into_canvas() // Creates the canvas on the monitoring screen.
        .build()
        .unwrap();

    let monitoring_id = canvas.window().id(); // Gets window ID.
    let mut canvas = Some(canvas); // Allows for a None value of canvas, basically to close screens and delete the canvas


    let mut emu_canvas = emu_window.into_canvas()
        .build()
        .unwrap();
    let emulator_id = emu_canvas.window().id();
    let mut emu_canvas = Some(emu_canvas);

    let mut monitoring_open = true;
    let mut emulator_open = true;

    // PS1 loves triangles, so that's what will be drawn first to test.
    gpu::commands::draw_triangle(  // Basic triangle, drawn through the gpu::rasterizer::Vertex method
        &mut framebuffer,
        Vertex {x:200, y:400},
        Vertex {x:500, y:400},
        Vertex {x:350, y:500},
        0x00FF00FF,  // Green
    );

    gpu::commands::draw_triangle(
        &mut framebuffer,
        Vertex {x:500, y: 467},
        Vertex {x:400, y: 100},
        Vertex {x: 200, y: 250},
        0xFF00FFFF, // Blue
    );
    
    // Two triangles can become a square

    gpu::commands::draw_square(
        &mut framebuffer,
        Vertex {x: 200, y: 200},
        Vertex {x: 500, y: 200},
        Vertex {x: 200, y: 500},
        Vertex {x: 500, y: 500},
        0xFF0000FF,
    );

    println!("First pixel: {:08X}", framebuffer.pixels[0]); // Should return a value which isn't zero

        println!(
        "Non-black pixels: {}",
        framebuffer.pixels.iter().filter(|&&p| p != 0).count()
        );

    println!("Rustation V2 Booting"); // All good so far

    let mut memory = Ram::new(); // To be implemented - it's basically the virtual RAM needed to run the emulator.

    memory.write(0x1234, 42);
    println!("Memory at 0x1234: {}", memory.read(0x1234)); //Prints value at 0x1234
    // Should return 42.

    let bios = BIOS::load("SCPH7501.BIN").expect("failed to load BIOS");
    println!("SCPH7501.BIN loaded, size:{} bytes", bios.data.len());

    let mut event_pump = sdl_context.event_pump().unwrap();

    let texture_creator = emu_canvas
        .as_ref()
        .unwrap()
        .texture_creator();

    let mut texture = texture_creator.create_texture_streaming(
        PixelFormatEnum::RGBA8888,
        800,
        600,
        )
        .unwrap();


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
                    let window = emu_canvas.as_ref().unwrap().window();
                    
                    if let Some(mut c) = emu_canvas.take() { // Workaround for screen not closing.
                        c.window_mut().hide();
                        drop(c);
                    }
                    
                    println!("Emulator window closed");
                }
                if !monitoring_open && !emulator_open {
                    break 'running;
                } 
            },
                _ => {}
        }

        texture.with_lock(None, |buffer: &mut [u8], pitch: usize| {
            for y in 0..600 {
                let row = y * pitch;

            for x in 0..800 {
                let pixel = framebuffer.pixels[y * 800 + x];

                let offset = row + x * 4;

                buffer[offset]     = (pixel >> 24) as u8;
                buffer[offset + 1] = (pixel >> 16) as u8;
                buffer[offset + 2] = (pixel >> 8) as u8;
                buffer[offset + 3] = pixel as u8;
            }
        }
    }).unwrap();

    
        if let Some(emu_canvas) = emu_canvas.as_mut()
        {
            emu_canvas.copy(&texture, None, None).unwrap();
            emu_canvas.present();
        }

        
        // This next part needs to be it's own method since this loop is the main one, can't have it cluttered.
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

