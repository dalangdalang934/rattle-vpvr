//! Local Rust preview only. Native Rattle enters through src/lib.rt and checks src/bins.rt.
#[path = "../src/profile.rt"]
mod profile;

pub use profile::{Bar, BinRow, Error, Profile, SCALE, compute_profile};

mod bins {
    pub fn clamp_bin(index: u64, count: u64) -> u64 {
        if index < count { index } else { count - 1 }
    }

    pub fn target_volume(total: u64, share_bps: u64) -> u64 {
        ((total as u128 * share_bps as u128 + 9999) / 10000) as u64
    }
}
