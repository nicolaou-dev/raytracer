mod vec3;

use std::fs::File;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let image_width = 256;
    let image_height = 256;

    let mut file = File::create("image.ppm")?;

    // Write PPM header
    writeln!(file, "P3\n{} {}\n255", image_width, image_height)?;

    for i in 0..image_height {
        println!("{}", format!("\rScan lines remaining: {}", (image_height - i) ));
        for j in 0..image_width {
            let r = i as f32 / (image_width - 1) as f32;
            let g = j as f32 / (image_height - 1) as f32;
            let b = 0.0;

            let ir = (r * 255.99) as u8;
            let ig = (g * 255.99) as u8;
            let ib = (b * 255.99) as u8;
            writeln!(file, "{} {} {}", ir, ig, ib)?;
        }
    }
    println!("Done.              \n");


    Ok(())

}
