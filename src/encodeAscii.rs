use image::DynamicImage;
use std::fmt::Write;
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

fn to_closest_even(number: u32) -> u32 {
    return number - (number % 4);
}

pub fn printImage(img: DynamicImage, size: u32, what: bool, pallete: &str, color: bool) -> String {
    let imgPixels = img.into_rgb8();
    let palette_chars: Vec<char> = pallete.chars().collect();
    let dimension = size;

    let palleteSize = pallete.chars().count();
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32;
    let stepy: f32 = stepx * 2.0;
    let mut final_string = String::new();
    for y in 0..(height as f32 / stepy) as u32 {
        for x in 0..(width as f32 / stepx) as u32 {
            let px = imgPixels.get_pixel((x as f32 * (stepx)) as u32, (y as f32 * stepy) as u32);
            let [r, g, b] = px.0;
            let luma = (r as f32 * 0.299) + (g as f32 * 0.587) + (b as f32 * 0.114);
            if !what && !color {
                print!(
                    "{}",
                    palette_chars[((luma / 255.0) * (palleteSize - 1) as f32) as usize]
                );
            } else if !what {
                print!(
                    "\x1b[38;2;{r};{g};{b}m{}",
                    palette_chars[((luma / 255.0) * (palleteSize - 1) as f32) as usize]
                );
            }

            if !color {
                write!(
                    final_string,
                    "{}",
                    palette_chars[((luma / 255.0) * (palleteSize - 1) as f32) as usize]
                )
                .unwrap();
            } else {
                write!(
                    final_string,
                    "\x1b[38;2;{r};{g};{b}m{}",
                    palette_chars[((luma / 255.0) * (palleteSize - 1) as f32) as usize]
                )
                .unwrap();
            }
        }
        if !what {
            print!("\r\n");
        }
        write!(final_string, "\r\n").unwrap();
    }
    return final_string;
}

//static images' colors keep being colored on --no-color flag
pub fn printBraile(img: DynamicImage, size: u32, what: bool) -> String {
    //if what is enabled, gif mode is on.
    let imgPixels = img.into_rgb8();
    let dimension = size;
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32;
    let stepy: f32 = stepx;
    let mut final_frame = String::new();
    fn printChunk(
        imgPixels: &image::RgbImage,
        x: u32,
        y: u32,
        stepy: f32,
        stepx: f32,
        what: bool,
    ) -> String {
        let braille_dot_matrix = [[1, 4], [2, 5], [3, 6], [7, 8]];
        let mut enabled_dots: Vec<u8> = Vec::new();
        let [mut ar, mut ag, mut ab] = [0u32, 0u32, 00u32];
        for a in 0..=3 {
            for b in 0..=1 {
                let px = imgPixels.get_pixel(
                    ((x + (b as u32)) as f32 * (stepx)) as u32,
                    ((y + (a as u32)) as f32 * stepy) as u32,
                );
                let [rr, gg, bb] = px.0;
                ar += rr as u32;
                ag += gg as u32;
                ab += bb as u32;
                let luma = (rr as f32 * 0.299) + (gg as f32 * 0.587) + (bb as f32 * 0.114);
                if luma > (255.0 / 2.0) {
                    enabled_dots.push(braille_dot_matrix[a as usize][b as usize]);
                }
            }
        }
        [ar, ag, ab] = [ar / 8, ag / 8, ab / 8];
        if !what {
            print!("{}", braille(&enabled_dots));
        }
        return format!("{}", braille(&enabled_dots));
    }

    for y in (0..to_closest_even((height as f32 / stepy) as u32)).step_by(4) {
        for x in (0..to_closest_even((width as f32 / stepx) as u32)).step_by(2) {
            write!(
                final_frame,
                "{}",
                printChunk(&imgPixels, x, y, stepy, stepx, what)
            )
            .unwrap();
        }
        if !what {
            print!("\r\n");
        }
        write!(final_frame, "\r\n").unwrap();
    }
    return final_frame;
}

pub fn printBraileDithered(img: DynamicImage, size: u32, what: bool) -> String {
    let imgPixels = img.into_rgb8();
    let dimension = size;
    let (width, height) = imgPixels.dimensions();
    let stepx: f32 = width as f32 / dimension as f32;
    let stepy: f32 = stepx;
    let intensity = 127.5;
    let mut final_frame = String::new();
    let mut luma_matrix: Vec<Vec<f32>> = Vec::new();
    for y in (0..to_closest_even((height as f32 / stepy) as u32)) {
        luma_matrix.push(Vec::new());
        for x in (0..to_closest_even((width as f32 / stepx) as u32)) {
            let px = imgPixels.get_pixel((x as f32 * (stepx)) as u32, (y as f32 * stepy) as u32);
            let [rr, gg, bb] = px.0;
            let luma = (rr as f32 * 0.299) + (gg as f32 * 0.587) + (bb as f32 * 0.114);
            luma_matrix[y as usize].push(luma);
        }
    }
    //dithering starts here via floyd something something
    for y in 0..luma_matrix.len() {
        for x in 0..luma_matrix[y].len() {
            let neighbor_positions = [[1, 0], [-1, 1], [0, 1], [1, 1]];
            let neighbor_split = [(7.0 / 16.0), (3.0 / 16.0), (5.0 / 16.0), (1.0 / 16.0)];
            let value: f32 = luma_matrix[y][x];
            let new_value = if value < intensity { 0.0 } else { 255.0 };
            let error: f32 = value - new_value;
            luma_matrix[y][x] = new_value;
            for z in 0..4 {
                if (y as i32) + neighbor_positions[z][1] < luma_matrix.len() as i32
                    && (y as i32) + neighbor_positions[z][1] >= 0
                    && (x as i32) + neighbor_positions[z][0] >= 0
                    && (x as i32) + neighbor_positions[z][0] < luma_matrix[y].len() as i32
                {
                    let dx = x as i32 + neighbor_positions[z][0];
                    let dy = y as i32 + neighbor_positions[z][1];
                    luma_matrix[dy as usize][dx as usize] += error * neighbor_split[z];
                }
            }
        }
    }
    //printChunk is adjusted to work with the dithering algorithm
    fn printChunk(luma_matrix: &Vec<Vec<f32>>, x: u32, y: u32, what: bool) -> String {
        let braille_dot_matrix = [[1, 4], [2, 5], [3, 6], [7, 8]];
        let mut enabled_dots: Vec<u8> = Vec::new();
        for a in 0..=3 {
            for b in 0..=1 {
                let px = luma_matrix[(y as usize) + a][(x as usize) + b];
                if px == 255.0 {
                    enabled_dots.push(braille_dot_matrix[a][b]);
                }
            }
        }
        if !what {
            print!("{}", braille(&enabled_dots));
        }
        return format!("{}", braille(&enabled_dots));
    }

    //braille encoding
    for y in (0..luma_matrix.len()).step_by(4) {
        for x in (0..luma_matrix[y].len()).step_by(2) {
            write!(
                final_frame,
                "{}",
                printChunk(&luma_matrix, x as u32, y as u32, what)
            )
            .unwrap();
        }
        if !what {
            print!("\r\n");
        }
        write!(final_frame, "\r\n").unwrap();
    }
    return final_frame;
}
