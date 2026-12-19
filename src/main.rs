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
    return number - (number % 4);
}
fn printBraile(img: DynamicImage, size: u32, what: bool) {
    let imgPixels = img.into_rgb8();
    let dimension = size;
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32;
    let stepy: f32 = stepx;

    //so here, how we implemet it is for every y and x (which steps by 2 and 4 respectively),
    //we do printChunk. It works by doing the luma calculation then adding decision to enabled_dots,
    //what it is adding in enabled_dots specifically, is what position is enabled,
    //which is decided using the for loop iteration numbers and braille_dot_matrix
    //enabled_dots is the one used for the arguments of braille()

    fn printChunk(imgPixels: &image::RgbImage, x: u32, y: u32, stepy: f32, stepx: f32) {
        let braille_dot_matrix = [[1, 4], [2, 5], [3, 6], [7, 8]];
        let mut enabled_dots: Vec<u8> = Vec::new();
        for a in 0..=3 {
            for b in 0..=1 {
                let px = imgPixels.get_pixel(
                    ((x + (b as u32)) as f32 * (stepx)) as u32,
                    ((y + (a as u32)) as f32 * stepy) as u32,
                );
                let [rr, gg, bb] = px.0;
                let luma = (rr as f32 * 0.299) + (gg as f32 * 0.587) + (bb as f32 * 0.114);
                if luma > (255.0 / 2.0) {
                    // print!("{}, {}, ", x, y);
                    enabled_dots.push(braille_dot_matrix[a as usize][b as usize]);
                }
            }
        }

        print!("{}", braille(&enabled_dots));
        // print!("\n");
    }
    for y in (0..to_closest_even((height as f32 / stepy) as u32)).step_by(4) {
        for x in (0..to_closest_even((width as f32 / stepx) as u32)).step_by(2) {
            printChunk(&imgPixels, x, y, stepy, stepx);
        }
        print!("\n");
    }

    if what {
        print!("\x1b[0m");
        print!("\x1b[H");
    }
}

fn main() {
    let img = image::open("/home/leo/Pictures/some_cat.jpeg").expect("this image failed to open.");
    printBraile(img, 100, false);
}
