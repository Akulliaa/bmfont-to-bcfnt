// We moved this to a separate file to save some readability in bcfnt.rs

//----------------------------------------------------------------------------------
// LIBS
//----------------------------------------------------------------------------------
use anyhow::{Result, anyhow};
use std::collections::{HashMap};


//----------------------------------------------------------------------------------
// CONSTANTS
//----------------------------------------------------------------------------------

const MAX_3DS_TEXTURE_WIDTH: u32 = 1024;
const MAX_3DS_TEXTURE_HEIGHT: u32 = 1024;
const MAX_3DS_TEXTURE_DIMENTIONS: u32 = MAX_3DS_TEXTURE_WIDTH*MAX_3DS_TEXTURE_HEIGHT;


//----------------------------------------------------------------------------------
// TEXTURE SHEET DIMENTIONS FUNCTION
//----------------------------------------------------------------------------------
// the 3DS texture sheet works with fixed sized glyph cells +
// texture file needs to have dimentions that are powers of two
// in order to make the most optimal square we will :
//      - calculate the surface area that needs to be placed
//      - take the power of two just above that
//      - find the combinaison of powers of two that stays within the optimal sqaure and can fit everything
//
// Exemple : 100 glyphs with width of 21 and height of 12 : area : 100*21*12 = 25 200px²
// the next power of two is 32 768 = 2^15, our texture sheet it's dims to be a pair of powers that multiply to 2^15
// for exemple a texture sheet could be width : 2^11 and height : 2^4 (2^11*2^4=2^15) but it would not fit width-hwise
// we need to fint the couple of width and height that can fit our glyphs
// there always exists, at leas one, couple that works : math proof on my irl notebook tho (not in the margin dw)
pub fn texture_sheet_dimentions_v01<'a>(
    glyph_count: u32,
    cell_width: u32,
    cell_height: u32,
) 
// result map : texture sheet width, texture sheet height, nb of columns, nb of rows and unused space
-> Result<HashMap<&'a str, u32>> {

    let mut texture_sheet_dimentions: HashMap<&str, u32> = HashMap::new();

    let unused_space: u32;

    
    let area_of_glyphs: u32 = glyph_count*cell_width*cell_height; 
    // the max area of the texture sheet for 3DS is 1024*1024 
    if area_of_glyphs > MAX_3DS_TEXTURE_DIMENTIONS {
        return Err(anyhow!("your texture sheet exceeds the maximum size for a 3DS texture sheet"));
    }

    // the smallest sheet that can fit all that has the area of the next power of two
    let smallest_sheet_dimentions:u32 = area_of_glyphs.next_power_of_two();
    unused_space = smallest_sheet_dimentions - area_of_glyphs;


    // now we look for the combination of power that can  hold the glyphs
    let power_of_two_of_surface:u32 = smallest_sheet_dimentions.ilog2();

    let mut sheet_width_power_of_two: u32;
    let mut sheet_height_power_of_two: u32;

    let mut column_count: u32;
    let mut row_count: u32;

    // need to be bettered by finding a formula to replace the for loop
    for i in 1..power_of_two_of_surface {

        sheet_width_power_of_two = power_of_two_of_surface - i;
        sheet_height_power_of_two = i;


        column_count = (2_u32).pow(sheet_width_power_of_two)/cell_width;
        row_count = (2_u32).pow(sheet_height_power_of_two)/cell_height;

        // if all the glyphs fit and it dosen't overflow in width or height
        if column_count*row_count >= glyph_count 
        && column_count*cell_width <= MAX_3DS_TEXTURE_WIDTH 
        && row_count*cell_height <= MAX_3DS_TEXTURE_HEIGHT{
            texture_sheet_dimentions.insert("sheet_width", (2_u32).pow(sheet_width_power_of_two));
            texture_sheet_dimentions.insert("sheet_height", (2_u32).pow(sheet_height_power_of_two));

            texture_sheet_dimentions.insert("column_count", column_count);
            texture_sheet_dimentions.insert("row_count", row_count);

            break;
        }

    }

    if texture_sheet_dimentions.is_empty() {
        return Err(anyhow!("The sheet that can fit all your glyphs do not fit the size limitations of {MAX_3DS_TEXTURE_WIDTH}x{MAX_3DS_TEXTURE_HEIGHT} for the 3DS texture sheets"));
    }
    
    texture_sheet_dimentions.insert("sheet_size", smallest_sheet_dimentions);
    texture_sheet_dimentions.insert("unused_space", unused_space);

    Ok(texture_sheet_dimentions)
}

//----------------------------------------------------------------------------------

// new version that is simpler and more optimized :
pub fn texture_sheet_dimentions<'a>(
    glyph_count: u32,
    cell_width: u32,
    cell_height: u32,
) 
// result map : texture sheet width, texture sheet height, nb of columns, nb of rows and unused space
-> Result<HashMap<&'a str, u32>> {
    let mut texture_sheet_dimentions: HashMap<&str, u32> = HashMap::new();

    // no sheet can be bigger than 1024 * 1024 + 1
    let mut smallest_sheet: u32 = 1024 * 1024 + 1;

    let valid_sizes = [2, 4, 8, 16, 32, 64, 128, 256, 512, 1024];

    for width in valid_sizes {
        for height in valid_sizes {

            // since we need a one pixel gap between glyphs we use (cell_height + 1) and (cell_width + 1)

            let row_count: u32 = height/(cell_height + 1);
            let column_count: u32 = width/(cell_width + 1);

            // if all the glyphs fit and it dosen't overflow in width or height
            if column_count*row_count >= glyph_count
            && column_count*(cell_width + 1) <= MAX_3DS_TEXTURE_WIDTH 
            && row_count*(cell_height + 1) <= MAX_3DS_TEXTURE_HEIGHT
            && width * height <= smallest_sheet{

                smallest_sheet = width * height;

                texture_sheet_dimentions.insert("sheet_width", width);
                texture_sheet_dimentions.insert("sheet_height", height);

                texture_sheet_dimentions.insert("column_count", column_count);
                texture_sheet_dimentions.insert("row_count", row_count);

                texture_sheet_dimentions.insert("sheet_size", width*height);           
            }
        }
    }

    if texture_sheet_dimentions.is_empty() {
        return Err(anyhow!("The sheet that can fit all your glyphs do not fit the size limitations of {MAX_3DS_TEXTURE_WIDTH}x{MAX_3DS_TEXTURE_HEIGHT} for the 3DS texture sheets"));
    }  


    Ok(texture_sheet_dimentions)

}



