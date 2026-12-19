// RUSTATION V2.0//
// ULTRAVIOLENCE //
// monitoring.rs //
// 19/12/2026 //

use sdl2::video::Window;
use sdl2::VideoSubsystem;
use sdl2::render::Canvas;
use sdl2::rect::Rect;
use sdl2::ttf::Font;
use sdl2::pixels::Color;

pub struct Screen{
    name: String,
    width: u32,
    height: u32,
    pixels: Vec<u16>,
}

impl Screen{
    pub fn new(name: String, width: u32, height: u32) -> Self {
        Self {
            name,
            width,
            height,
            pixels: vec![0; (width * height) as usize],
        }
    }
    pub fn init_screen(&self, video: &VideoSubsystem) -> Window {
        println!("Monitoring screen accessed"); // Access granted.
        
        video
            .window(&self.name, self.width, self.height)
            .position_centered()
            .build()
            .unwrap()
    }

    pub fn clear(&mut self){
        self.pixels.fill(0);
    }
}

pub fn display_text(
    
    canvas: &mut Canvas<Window>,
    font: &Font,
    text: &str,
    x: i32,
    y: i32,
){
    let surface = font
        .render(text)
        .blended(Color::RGB(0,255,0))
        .unwrap();

    let texture_creator = canvas.texture_creator();

    let texture = texture_creator
        .create_texture_from_surface(&surface)
        .unwrap();
    
    let target = Rect::new(
        x,
        y,
        surface.width(),
        surface.height(),
    );
    canvas.copy(
        &texture,
        None,
        Some(target)
    ).unwrap();
}







