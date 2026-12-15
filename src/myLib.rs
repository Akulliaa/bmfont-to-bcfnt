// Lib for functions that mainly used for debut (except for the texture file dimention claculator)

use anyhow::{Context};
use image::{RgbaImage};
use minifb::{Window, WindowOptions};

use crate::texture::Texture;


//-----------------------------------------------------------------------------------------------
//        GRAPHICS FUNTIONS: MAINLY FOR DEBUG
//-----------------------------------------------------------------------------------------------

pub fn glyph_to_image(glyph_texture: Vec<[u8; 4]>, max_width: u32, max_height: u32) -> RgbaImage {
    let flatten_glyph_texture: Vec<u8> = glyph_texture.clone().into_iter().flatten().collect();

    let glyph_image = RgbaImage::from_raw(
        max_width, max_height, flatten_glyph_texture).unwrap();

    return glyph_image;
}

pub fn show_image_gray(image: &RgbaImage) {
    
    let window_width = image.width() as usize;
    let window_height = image.height() as usize;

        let mut image_buffer: Vec<u32> = Vec::new();

    for pixel in image.pixels() {
        let alpha = pixel.0[3] as u32;

        // moving the bits left with << and using bitwhise or to make it a signle 32 bits number
        image_buffer.push((alpha << 16) | (alpha << 8) | alpha);
    }

    let mut window = Window::new(
        "grayscale texture", 
        window_width, 
        window_height, 
        WindowOptions::default()
    ).context(format!("Could not create the {window_width} x {window_height} window"))
    .unwrap();

    while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
        window.update_with_buffer(&image_buffer, window_width, window_height).unwrap();
    }
}
// printing function for debug 
pub fn show_texture_grayscale(texture: &Texture) {
    let image = &texture.image;

    let window_width = image.width() as usize;
    let window_height = image.height() as usize;

    let mut image_buffer: Vec<u32> = Vec::new();

    for pixel in image.pixels() {
        let alpha = pixel.0[3] as u32;

        // moving the bits left with << and using bitwhise or to make it a signle 32 bits number
        image_buffer.push((alpha << 16) | (alpha << 8) | alpha);
    }

    let mut window = Window::new(
        "grayscale texture", 
        window_width, 
        window_height, 
        WindowOptions::default()
    ).context(format!("Could not create the {window_width} x {window_height} window"))
    .unwrap();

    while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
        window.update_with_buffer(&image_buffer, window_width, window_height).unwrap();
    }

}