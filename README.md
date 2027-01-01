# bmfont-to-bcfnt
Converts a BMfont font (.fnt and .tga) to the citro 3DS BCFNT format.

Takes in the path to your .fnt and .tga file and gives you a .bcfnt that can be used for a 3DS.

Call this in the terminal with:
```
cargo run --release -- path_to_descriptor.fnt path_to_texture.tga -o font_name.bcfnt
```

Currently not working, the resulting bcfnt is pixel garbage when drawn on a 3DS with citro2d's C2D_FontLoad
