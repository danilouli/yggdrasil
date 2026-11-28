use core::ops::Range;

/// Generated ids come from this small range, so they often collide: duplicate ids, prompts
/// appended to sessions that exist, forks from prompts that exist.
pub const ID_RANGE: Range<u64> = 0..6;
