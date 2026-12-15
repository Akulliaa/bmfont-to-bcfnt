// we need to mod all our libs otherwhise they can't crate each other
mod parser;
mod texture;

mod bcfnt_texture_dimentions;
mod bcfnt;

use parser::{Font};
use texture::{Texture};
use crate::bcfnt::make_bcfnt;

use anyhow::{Context, Ok, Result, anyhow};
use std::path::{PathBuf};

use clap::Parser;

// making it callable in the terminal
#[derive(Parser)]
#[command(
    name = "bmfont-to-bcfont",
    version,
    about
)]
struct Args {
    // the triple slash make a comment that apears when the user uses the help command
    /// path to the font descriptor of the BMFont (.fnt)
    font: PathBuf,

    /// path to the texture image of the BMFont (.tga)
    texture: PathBuf,

    /// path to the output BCFNT file
    #[arg(short, long, default_value = "font.bcfnt")]
    output: PathBuf,
}

fn main() -> Result<()>{

    let args = Args::parse();

    // code to parse the texture file :
    let font: Font =  Font::load(&args.font)?;

    let texture: Texture = Texture::load(&args.texture)?;

    texture.validate(&font)
    .context("Font not validated")?;


    println!("-------MAKING BCFNT---------");

    let bcfnt_data = make_bcfnt(&font, &texture)?;

    // writing the data in a file
    std::fs::write(&args.output, &bcfnt_data)
    .context(anyhow!("Could not write to {}",args.output.display()))?;

    println!("Font succefully converted to {}\n weights {} Kilo bytes",
    args.output.display(), bcfnt_data.len()/1000);


    


    
    Ok(())
}