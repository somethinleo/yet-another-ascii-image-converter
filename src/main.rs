use image::DynamicImage;
use image::AnimationDecoder;
use image::codecs::gif::GifDecoder;
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;
use std::io::{self, Write};
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode},
};
// #[allow(non_snake_case)]
// #[derive(Parser)]
// #[command(disable_help_flag = false)]
// #[command(arg_required_else_help = true)]
// struct Args{
//     ///The file path of the image.
//     #[arg()]
//     input: String,

//     ///When you want animated gifs. Press Q to get out.
//     #[arg(long = "gif", short = 'g')]
//     gifting: bool,

//     ///Change symbols used in the output.
//     #[arg(long = "preset", short = 'p', default_value = "block", value_parser = ["block", "standard"])]
//     preset: String,

//     ///Output size of image. Defaults to 50
//     #[arg(long = "size", short = 's')]
//     size: Option<u32>,
    
        

// }

fn printImage(img: DynamicImage, size: u32, what:bool, pallete:&str){
    let imgPixels = img.into_rgb8();
    let palette_chars: Vec<char> = pallete.chars().collect();
    let dimension = size;

    let palleteSize = pallete.chars().count();
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32; 
    let stepy: f32 = stepx * 2.0; 
    
    for y in 0..(height as f32/stepy) as u32{
        
        for x in 0..(width as f32/stepx) as u32{
            let px = imgPixels.get_pixel((x as f32*(stepx)) as u32,(y as f32 *stepy) as u32);
            let [r,g,b] = px.0;
            let luma = (r as f32 * 0.299) + (g as f32 * 0.587) + (b as f32 * 0.114);
            print!("\x1b[38;2;{r};{g};{b}m{}", palette_chars[((luma/255.0)*(palleteSize-1) as f32) as usize]);
        }
        print!("\r\n");
        if y+1 >= (height as f32/stepy) as u32{
            print!("\x1b[s");
        }
    }
    if what{
        print!("\x1b[0m");
        // print!("\x1b[{}F", ((height as f32/stepy) as u32));
        print!("\x1b[H");
    }
    
    
}

fn braille(dots: &[u8]) -> char {
    let mut mask: u8 = 0;
    for &d in dots {
        mask |= match d {
            1 => 0x01,
            2 => 0x02,
            3 => 0x04,
            4 => 0x08,
            5 => 0x10,
            6 => 0x20,
            7 => 0x40,
            8 => 0x80,
            _ => 0,
        };
    }
    char::from_u32(0x2800 | mask as u32).unwrap()
}
    //1 4
    //2 5
    //3 6
    //7 8

fn printBraile(img: DynamicImage, size: u32, what:bool, pallete:&str){
    let imgPixels = img.into_rgb8();
    let palette_chars: Vec<char> = pallete.chars().collect();
    let dimension = size;

    let palleteSize = pallete.chars().count();
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32; 
    let stepy: f32 = stepx * 2.0; 
    
    for y in 0..(height as f32/stepy) as u32{
        
        for x in 0..(width as f32/stepx) as u32{
            let px = imgPixels.get_pixel((x as f32*(stepx)) as u32,(y as f32 *stepy) as u32);
            let [r,g,b] = px.0;
            let luma = (r as f32 * 0.299) + (g as f32 * 0.587) + (b as f32 * 0.114);
            print!("\x1b[38;2;{r};{g};{b}m{}", palette_chars[((luma/255.0)*(palleteSize-1) as f32) as usize]);
        }
        print!("\r\n");
        if y+1 >= (height as f32/stepy) as u32{
            print!("\x1b[s");
        }
    }
    if what{
        print!("\x1b[0m");
        // print!("\x1b[{}F", ((height as f32/stepy) as u32));
        print!("\x1b[H");
    }
    
    
}

fn main() -> std::io::Result<()> {
    ////marker for debug reasons.
    // let args = Args::parse();
    // let mode = args.gifting;
    // let source = args.input;
    // let idksize = args.size;
    // let what_pallete = args.preset;
    // let magnitude: u32;
    
    // let pallete = match what_pallete.as_str(){
    //     "block" => String::from("░▒▓█"),
    //     "standard"=> String::from(".:=+*#%@"),
    //     _ => String::from("░▒▓█"),
    // };

    // match idksize {
    //     Some(num) => magnitude = num,
    //     None => magnitude = 50,
    // } 

    //this here is a debug comment because testing the damn thing with clap enabled is hell.
    let mode = false;
    let source = "/home/leo/Pictures/tetorun.gif";
    let magnitude = 50;
    let pallete = String::from("░▒▓█");
    println!("{}", braille(&[1,5,6,8]));

    if !mode{
        let img = image::open(source)
        .expect("this image failed to open.");
        printImage(img, magnitude, false, &pallete);
    }

    else{
        print!("\x1b[?1049h");
        let gif = File::open(source).expect("failed to open gif file.");
        let reader = BufReader::new(gif);
        let decoder = GifDecoder::new(reader).expect("gif file error");
        let mut loadedFrames: Vec<DynamicImage> = Vec::new(); 
        let mut delayms: Vec<u64> = Vec::new();
        print!("\x1b[?25l");
        io::stdout().flush().expect("stdout failed idk");
        for (_i, frame) in decoder.into_frames().enumerate(){
            let frame = frame.expect("frame error");
            let (num, den) = frame.delay().numer_denom_ms();
            
            let ms = if den == 0{
                10
            }else{
                ((num as f64/den as f64).round() as u64 ).max(10)
            };
            
            delayms.push(ms);
            let img = DynamicImage::ImageRgba8(frame.into_buffer());
            loadedFrames.push(img); 
        }


        enable_raw_mode()?;
        let mut i = 0;
        loop {
        let delay = Duration::from_millis(delayms[i]);
            if event::poll(delay)? {
                if let Event::Key(key) = event::read()? {
                    if key.code == KeyCode::Char('q') {
                        print!("\x1b[u");
                        break;
                    }
                }
            }
            
            printImage(loadedFrames[i].clone(),magnitude, true, &pallete);

            i = (i + 1) % loadedFrames.len();
        }
    }
    print!("\x1b[?1049l");
    print!("\x1b[?25h");
    print!("\x1b[0m");
    if mode{
        disable_raw_mode()?;

    }
    Ok(())
}
