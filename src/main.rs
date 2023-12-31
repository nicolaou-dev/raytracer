use std::fs::File;
use std::io::{self, Write};

use ray_tracer::color::{Color, write_color};

fn main() -> io::Result<()> {
    let image_width = 256;
    let image_height = 256;

    let mut file = File::create("image.ppm")?;

    // Write PPM header
    writeln!(file, "P3\n{} {}\n255", image_width, image_height)?;

    for i in 0..image_height {
        println!("{}", format!("\rScan lines remaining: {}", (image_height - i)));
        for j in 0..image_width {
            let r = i as f64 / (image_width - 1) as f64;
            let g = j as f64 / (image_height - 1) as f64;
            let b = 0.0;
            let pixel_color = Color::with_values(r, g, b);
            write_color(&mut file, pixel_color).expect("Something went wrong");
        }
    }
    println!("Done.              \n");

    Ok(())
}
