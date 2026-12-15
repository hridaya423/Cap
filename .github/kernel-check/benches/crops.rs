use cap_gpui_kernels::{screenshot as old, blur as new};
fn main() {
    let mut state = 123456789u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let frame: Vec<_> = (0..301 * 137 * 4).map(|_| next() as u8).collect();
    for i in 0..4096 {
        let w = next() % 257 + 1;
        let h = next() % 97 + 1;
        let region = (next() % 44, next() % 40, w, h);
        let level = (next() % 800) as f64 / 10.;
        let a = old::mask_filter(&frame, 301, 137, region, false, level);
        let b = new::mask_filter(&frame, 301, 137, region, false, level);
        assert!(a.unwrap() == b.unwrap(), "{i}: {region:?} {level}");
        if i % 8 == 0 {
            let a = old::redact_region(
                &frame,
                301,
                137,
                region,
                old::Redaction::SecureBlur,
                false,
                level,
                i,
            );
            let b = new::redact_region(
                &frame,
                301,
                137,
                region,
                new::Redaction::SecureBlur,
                false,
                level,
                i,
            );
            assert!(a.unwrap() == b.unwrap(), "{i}: {region:?} {level}");
        }
    }
    println!("Matched 4096 blur crops and 512 Secure Blur crops");
}
