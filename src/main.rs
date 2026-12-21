use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use image::AnimationDecoder;
use image::DynamicImage;
use image::codecs::gif::GifDecoder;
use std::fmt::Write as _;
use std::fs::File;
use std::io::BufReader;
use std::io::{self, Write};
use std::time::Duration;

mod encodeAscii;
use encodeAscii::{printBraile, printBraileDithered, printImage};

#[allow(non_snake_case)]
#[derive(Parser)]
#[command(disable_help_flag = false)]
#[command(arg_required_else_help = true)]
struct Args {
    ///The file path of the image.
    #[arg()]
    input: String,

    ///When you want animated gifs. Press Q to get out.
    #[arg(long = "gif", short = 'g')]
    gifting: bool,

    ///Change symbols used in the output.
    #[arg(long = "preset", short = 'p', default_value = "block", value_parser = ["block", "standard","braille","dithered_braille"])]
    preset: String,

    ///Output size of image. Defaults to 50
    #[arg(long = "size", short = 's')]
    size: Option<u32>,
}

fn main() -> std::io::Result<()> {
    //marker for debug reasons.
    let args = Args::parse();
    let mode = args.gifting;
    let source = args.input;
    let idksize = args.size;
    let what_pallete = args.preset;
    let magnitude = idksize.unwrap_or(50);
    let pallete = match what_pallete.as_str() {
        "block" => String::from("░▒▓█"),
        "standard" => String::from(".:=+*#%@"),
        "braille" => String::from("braille"),
        "dithered_braille" => String::from("dithered_braille"),
        _ => String::from("░▒▓█"),
    };

    //this here is a debug comment because testing the damn thing with clap enabled is hell.
    // let mode = false;
    // let source = "/home/leo/Pictures/tetorun.gif";
    // let magnitude = 50;
    // let pallete = String::from("░▒▓█");

    if !mode {
        let img = image::open(source).expect("this image failed to open.");
        if pallete == "braille" {
            printBraile(img, magnitude, false);
        } else if pallete == "dithered_braille" {
            printBraileDithered(img, magnitude, false);
        } else {
            printImage(img, magnitude, false, &pallete);
        }
        // print!(
        //     "{}\n{}",
        //     printBraile(img.clone(), magnitude, true),
        //     printBraileDithered(img, magnitude, true)
        // );
    } else
    //gif mode
    {
        let mut gif_frames: Vec<String> = Vec::new();
        print!("\x1b[?1049h");
        print!("\x1b[?25l");
        let gif = File::open(source).expect("failed to open gif file.");
        let reader = BufReader::new(gif);
        let decoder = GifDecoder::new(reader).expect("gif file error");
        let mut delayms: Vec<u64> = Vec::new();
        io::stdout().flush().expect("stdout failed idk");
        let decoder_frames = decoder
            .into_frames()
            .collect_frames()
            .expect("failed to decode gif, idk");

        let gif_frame_amount = decoder_frames.len();
        let mut ring_counter = 1;

        for (i, frame) in decoder_frames.into_iter().enumerate() {
            ring_counter = (ring_counter + 1) % 10;
            if ring_counter == 9 {
                print!(
                    "{}",
                    ((((i as f32) + 1.0) / (gif_frame_amount as f32 + 1.0)) * 100.0) as u32
                );
                print!("\x1B[H");
                io::stdout().flush().unwrap();
            }
            let (num, den) = frame.delay().numer_denom_ms();
            let ms = if den == 0 {
                10
            } else {
                ((num as f64 / den as f64).round() as u64).max(10)
            };

            delayms.push(ms);

            let img = DynamicImage::ImageRgba8(frame.into_buffer());

            let frame_string: String = if pallete == "braille" {
                printBraile(img, magnitude, true)
            } else if pallete == "dithered_braille" {
                printBraileDithered(img, magnitude, true)
            } else {
                printImage(img, magnitude, true, &pallete)
            };

            gif_frames.push(frame_string);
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

            print!("{}", gif_frames[i]);
            print!("\x1b[0m");
            print!("\x1b[H");
            i = (i + 1) % gif_frames.len();
        }
    }
    print!("\x1b[?1049l");
    print!("\x1b[?25h");
    print!("\x1b[0m");
    if mode {
        disable_raw_mode()?;
    }
    Ok(())
}
