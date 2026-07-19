use image::{ImageBuffer, Rgb, RgbImage};

type Point = (i32, i32);
type Color = Rgb<u8>;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;

const BLACK: Color = Rgb([0, 0, 0]);
const WHITE: Color = Rgb([255, 255, 255]);
const GREEN: Color = Rgb([0, 180, 0]);

fn main() -> Result<(), image::ImageError> {
    let mut image = ImageBuffer::from_pixel(WIDTH, HEIGHT, BLACK);

    let polygon_4 = vec![
        (413, 177),
        (448, 159),
        (502, 88),
        (553, 53),
        (535, 36),
        (676, 37),
        (660, 52),
        (750, 145),
        (761, 179),
        (672, 192),
        (659, 214),
        (615, 214),
        (632, 230),
        (580, 230),
        (597, 215),
        (552, 214),
        (517, 144),
        (466, 180),
    ];
    let hole = vec![(682, 175), (708, 120), (735, 148), (739, 170)];

    fill_polygon(&mut image, &polygon_4, GREEN);
    fill_polygon(&mut image, &hole, BLACK);
    draw_polygon_outline(&mut image, &polygon_4, WHITE);
    draw_polygon_outline(&mut image, &hole, WHITE);

    image.save("out.bmp")?;
    image.save("out.png")?;

    Ok(())
}

fn fill_polygon(image: &mut RgbImage, polygon: &[Point], color: Color) {
    if polygon.len() < 3 {
        return;
    }

    let min_y = polygon.iter().map(|&(_, y)| y).min().unwrap().max(0);
    let max_y = polygon
        .iter()
        .map(|&(_, y)| y)
        .max()
        .unwrap()
        .min(image.height() as i32 - 1);

    for y in min_y..=max_y {
        let scan_y = y as f32 + 0.5;
        let mut intersections = Vec::new();

        for i in 0..polygon.len() {
            let (x1, y1) = polygon[i];
            let (x2, y2) = polygon[(i + 1) % polygon.len()];

            if y1 == y2 {
                continue;
            }

            let lower_y = y1.min(y2) as f32;
            let upper_y = y1.max(y2) as f32;

            if scan_y >= lower_y && scan_y < upper_y {
                let t = (scan_y - y1 as f32) / (y2 - y1) as f32;
                let x = x1 as f32 + t * (x2 - x1) as f32;
                intersections.push(x);
            }
        }

        intersections.sort_by(|a, b| a.total_cmp(b));

        for pair in intersections.chunks(2) {
            if pair.len() != 2 {
                continue;
            }

            let start_x = pair[0].ceil() as i32;
            let end_x = pair[1].floor() as i32;

            for x in start_x..=end_x {
                put_pixel(image, x, y, color);
            }
        }
    }
}

fn draw_polygon_outline(image: &mut RgbImage, polygon: &[Point], color: Color) {
    for i in 0..polygon.len() {
        let start = polygon[i];
        let end = polygon[(i + 1) % polygon.len()];
        draw_line(image, start, end, color);
    }
}

fn draw_line(image: &mut RgbImage, start: Point, end: Point, color: Color) {
    let (mut x0, mut y0) = start;
    let (x1, y1) = end;

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let step_x = if x0 < x1 { 1 } else { -1 };
    let step_y = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;

    loop {
        put_pixel(image, x0, y0, color);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let twice_error = 2 * error;

        if twice_error >= dy {
            error += dy;
            x0 += step_x;
        }

        if twice_error <= dx {
            error += dx;
            y0 += step_y;
        }
    }
}

fn put_pixel(image: &mut RgbImage, x: i32, y: i32, color: Color) {
    if x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32 {
        image.put_pixel(x as u32, y as u32, color);
    }
}
