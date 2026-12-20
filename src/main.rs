use image::DynamicImage;
mod braille_art;
use braille_art::{printBraile, printBraileDithered};
fn main() {
    let img = image::open("/home/leo/Pictures/tetocool.jpeg").expect("this image failed to open.");
    printBraileDithered(img.clone(), 150, false);
}
