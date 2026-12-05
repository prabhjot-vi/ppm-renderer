use std::{fs::OpenOptions, io::Write};

struct Pixel {
    r: u8,
    g: u8,
    b: u8,
}

impl Pixel {
    fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

fn main() {
    let width: usize = 600;
    let height: usize = 500;

    let mut buffer: Vec<Vec<Pixel>> = Vec::new();

    for y in 0..height {
        buffer.push(Vec::new());
        for _x in 0..width {
            buffer[y].push(Pixel::new(0, 0, 0));
        }
    }

    let rect_width = 100;
    let rect_height = 100;
    let rect_x = 0;
    let rect_y = 0;

    for y in rect_y..(rect_y + rect_height) {
        for x in rect_x..(rect_x + rect_width) {
            buffer[y][x].r = 255;
            buffer[y][x].g = 255;
            buffer[y][x].b = 255;
        }
    }

    let mut output: Vec<u8> = format!("P6\n{} {}\n255\n", width, height).bytes().collect();

    for y in buffer {
        for x in y {
            output.push(x.r);
            output.push(x.g);
            output.push(x.b);
        }
    }

    let file_path = "out.ppm";
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .open(file_path)
        .unwrap();

    file.write(&output).unwrap();
}
