//! Ray slots in files stay stable. The editor and the membrane follow the rim.
pub(crate) const ORIGINAL: usize = 9;
pub(crate) const POSITIONS: [f32; 15] = [
    0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.05, 0.25, 0.35, 0.65, 0.75, 0.95,
];
pub(crate) const COUNT: usize = POSITIONS.len();
pub(crate) const ORDER: [usize; COUNT] = [9, 0, 1, 10, 2, 11, 3, 4, 5, 12, 6, 13, 7, 8, 14];

// The interval between two original knots can hold one additional ray.
pub(crate) const INTERVALS: usize = ORIGINAL + 1;
pub(crate) const MIDPOINT: [Option<usize>; INTERVALS] = {
    let mut table = [None; INTERVALS];
    let mut slot = ORIGINAL;
    while slot < COUNT {
        table[(POSITIONS[slot] * INTERVALS as f32) as usize] = Some(slot);
        slot += 1;
    }
    table
};

pub(crate) fn number(slot: usize) -> usize {
    ORDER.iter().position(|&i| i == slot).unwrap() + 1
}

// An integer phase marks a bone, including the two marginal rays.
pub(crate) fn phase(q: f32) -> f32 {
    let n = ORDER.partition_point(|&i| POSITIONS[i] < q);
    let left = if n == 0 { 0. } else { POSITIONS[ORDER[n - 1]] };
    let right = if n == COUNT { 1. } else { POSITIONS[ORDER[n]] };
    n as f32 + (q - left) / (right - left)
}
