use std::{thread, time, io::{stdout, Write}};

// Convert HSV to RGB for colors
fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match (h * 6.0) as u8 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    (((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

fn main() {
    const WIDTH: usize = 80;
    const HEIGHT: usize = 22;
    const SIZE: usize = WIDTH * HEIGHT;

    let mut angles = (0.0f64, 0.0f64); // (a, b) rotation angles
    let mut hue = 0.0;

    print!("\x1b[2J\x1b[?25l"); // Clear screen, hide cursor

    loop {
        let mut buffer = [' '; SIZE];
        let mut zbuffer = [0.0; SIZE];

        // Trig precomputation
        let (sin_a, cos_a) = angles.0.sin_cos();
        let (sin_b, cos_b) = angles.1.sin_cos();

        // Generate donut
        for j in (0..628).step_by(7) {
            for i in (0..628).step_by(2) {
                let (theta, phi) = (i as f64 * 0.01, j as f64 * 0.01);
                let (sin_theta, cos_theta) = theta.sin_cos();
                let (sin_phi, cos_phi) = phi.sin_cos();

                let circle_x = cos_phi + 2.0; // Donut radius
                let circle_y = sin_phi;

                // 3D rotation
                let x = circle_x * (cos_b * cos_theta + sin_a * sin_b * sin_theta) - circle_y * cos_a * sin_b;
                let y = circle_x * (sin_b * cos_theta - sin_a * cos_b * sin_theta) + circle_y * cos_a * cos_b;
                let z = cos_a * circle_x * sin_theta + circle_y * sin_a + 5.0; // +5 for distance

                let inv_z = 1.0 / z;
                let px = (WIDTH as f64 * 0.5 + 30.0 * x * inv_z) as usize;
                let py = (HEIGHT as f64 * 0.5 - 15.0 * y * inv_z) as usize;

                if px < WIDTH && py < HEIGHT {
                    let idx = px + WIDTH * py;
                    if inv_z > zbuffer[idx] {
                        zbuffer[idx] = inv_z;

                        // Lighting calculation
                        let nx = cos_phi * (cos_b * cos_theta + sin_a * sin_b * sin_theta) - sin_phi * cos_a * sin_b;
                        let ny = cos_phi * (sin_b * cos_theta - sin_a * cos_b * sin_theta) + sin_phi * cos_a * cos_b;
                        let nz = cos_a * cos_phi * sin_theta + sin_phi * sin_a;
                        let luminance = (nx * 0.3 + ny * 0.6 + nz * 0.1).max(0.0);

                        // Choose character based on brightness
                        let chars = b".,-~:;=!*#$@";
                        let char_idx = (luminance * 11.0) as usize;
                        buffer[idx] = chars[char_idx.min(11)] as char;
                    }
                }
            }
        }

        print!("\x1b[H"); // Move cursor to home

        // Render with colors
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let idx = x + WIDTH * y;
                let ch = buffer[idx];

                if ch != ' ' {
                    // Color based on position and time
                    let color_hue = (hue + x as f64 * 0.01 + y as f64 * 0.02) % 1.0;
                    let (r, g, b) = hsv_to_rgb(color_hue, 0.8, 0.9);
                    print!("\x1b[38;2;{};{};{}m{}", r, g, b, ch);
                } else {
                    print!(" ");
                }
            }
            println!();
        }

        stdout().flush().unwrap();

        // Update animation
        angles.0 += 0.04;
        angles.1 += 0.08;
        hue = (hue + 0.01) % 1.0;

        thread::sleep(time::Duration::from_millis(50));
    }
}
