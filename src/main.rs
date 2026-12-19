use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use image::AnimationDecoder;
use image::DynamicImage;
use image::codecs::gif::GifDecoder;
use std::fs::File;
use std::io::BufReader;
use std::io::{self, Write};
use std::time::Duration;
#[allow(non_snake_case)]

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
fn to_closest_even(number: u32) -> u32 {
    return number - (number % 2);
}
fn printBraile(img: DynamicImage, size: u32, what: bool) {
    let imgPixels = img.into_rgb8();
    let dimension = size;
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32;
    let stepy: f32 = stepx * 2.0;

    for y in 0..to_closest_even((height as f32 / stepy) as u32) {
        for x in 0..to_closest_even((width as f32 / stepx) as u32) {}
    }
    if what {
        print!("\x1b[0m");
        // print!("\x1b[{}F", ((height as f32/stepy) as u32));
        print!("\x1b[H");
    }
}

fn main() {
    let sum = braille(&[1, 5, 3, 8]);
    let number = 13;
    println!("{}", to_closest_even(number));
}
