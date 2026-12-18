use cap_gpui_kernels::{baseline, fix_b, fix_c, thumbnail};
use image::{DynamicImage, RgbImage, RgbaImage};
use std::{hint::black_box, time::Instant};

type Fit = fn(DynamicImage, u32, u32) -> RgbaImage;
const FITS: [(&str, Fit); 4] = [
    ("main", baseline::fit_centered_capture),
    ("pr", thumbnail::fit_centered_capture),
    ("fix_b", fix_b::fit_centered_capture),
    ("fix_c", fix_c::fit_centered_capture),
];

fn timed(image: &DynamicImage, fit: Fit) -> u128 {
    let input = image.clone();
    let start = Instant::now();
    black_box(fit(black_box(input), 320, 180));
    start.elapsed().as_nanos()
}

fn main() {
    let samples: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(40);
    println!("workload,sample,variant,ns");
    for (name, width, height, alpha) in [
        ("rgb-2880x1800", 2880, 1800, false),
        ("rgba-2880x1800", 2880, 1800, true),
        ("rgba-1920x1080", 1920, 1080, true),
        ("rgb-1920x1080", 1920, 1080, false),
        ("rgb-2560x1440", 2560, 1440, false),
        ("rgb-3024x1964", 3024, 1964, false),
        ("rgb-3456x2234", 3456, 2234, false),
        ("rgb-3840x2160", 3840, 2160, false),
        ("rgb-5120x2880", 5120, 2880, false),
        ("rgba-3840x2160", 3840, 2160, true),
    ] {
        let image = if alpha {
            DynamicImage::ImageRgba8(RgbaImage::from_fn(width, height, |x, y| {
                image::Rgba([(x * 17 + y) as u8, (x + y * 11) as u8, (x * 3 + y * 5) as u8,
                    if x < 12 && y < 12 { 0 } else { 255 }])
            }))
        } else {
            DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |x, y| {
                image::Rgb([(x * 17 + y) as u8, (x + y * 11) as u8, (x * 3 + y * 5) as u8])
            }))
        };
        let reference = (FITS[0].1)(image.clone(), 320, 180);
        for (variant, fit) in FITS {
            assert!(fit(image.clone(), 320, 180) == reference, "{name} {variant}");
        }
        for sample in 0..samples + 5 {
            let mut order: Vec<usize> = (0..FITS.len()).collect();
            order.rotate_left(sample % FITS.len());
            for i in order {
                let ns = timed(&image, FITS[i].1);
                if sample >= 5 {
                    println!("{name},{},{},{ns}", sample - 5, FITS[i].0);
                }
            }
        }
    }
}
