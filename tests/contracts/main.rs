#![cfg(target_os = "linux")]

mod collections;
mod files;
mod math;
mod range;
mod services;
mod text;

struct Seed(u64);

impl Seed {
    fn new() -> Self {
        let seed = std::env::var("CDT_TEST_SEED").map_or(0x4344_2027, |seed| {
            seed.parse().expect("CDT_TEST_SEED must be a decimal u64")
        });
        eprintln!("CDT_TEST_SEED={seed}");
        Self(seed)
    }

    fn next(&mut self, max: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        (value ^ (value >> 31)) % max
    }
}
