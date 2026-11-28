use std::sync::atomic::{AtomicU32, Ordering};

/// Small xorshift32. Good enough for goose behaviour.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self { Rng(seed.max(1)) }
    /// Seeded from the clock, like `new Random()` in the original.
    pub fn from_clock() -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xC0FFEE);
        let mut r = Rng::new((n ^ (n >> 32)) as u32 | 1);
        for _ in 0..8 { r.next_u32(); }
        r
    }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// [0, 1)
    pub fn f32(&mut self) -> f32 { (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32 }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 { lo + (hi - lo) * self.f32() }
}

/// Shared generator handed to mods through `HostApi::rand01`.
static SHARED: AtomicU32 = AtomicU32::new(0x9E37_79B9);
pub fn shared_f32() -> f32 {
    let mut x = SHARED.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    SHARED.store(x, Ordering::Relaxed);
    (x >> 8) as f32 / (1u32 << 24) as f32
}
