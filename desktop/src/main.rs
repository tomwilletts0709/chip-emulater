use::chip8_core::*;
use::std:env;
use::sd12::Event;
use::fs::File;
use::io::Read; 

const SCALE: u32 = 15;
const WINDOW_WIDTH: u32 = (SCREEN_WIDTH as u32) * SCALE;
const WINDOW_HEIGHT: u32 = (SCREEN_HEIGHT as u32) * SCALE;
const TICKS_PER_FRAME: usize = 10


fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 2 {
        println!("Usage within game")
        return();
    }

    let sdl_context = sd12::init().unwrap();
    let video_subsystem = sld_context.video().unwrap();
    let window = video_subsytem
        .window("chip-8 emulator", WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered()
        .opengl()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().present_vsync().build().unwrap();
    canvas.clear(); 
    canvas.present();

    let mut event_pump = sdl_context().event_pump().unwrap();
    
    let mut chip8 = Emu::new();

    'gameloop: loop {
        for event in event_pump.poll_iter() {
            match evt {
                Event::Quit{...} => {
                    break 'gameloop;
                },
                _ => ()
            }
        for _ in 0..TICK_PER_FRAME {
                chip8.tick()
            }
        chip8.tick_timers()
        draw_screen(&chip8, &mut canvas);
        }

    }
}


