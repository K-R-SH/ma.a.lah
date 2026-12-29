//! Counts that cross to the UI as `u32`.

/// `n` as `u32`. Nothing counted here (verses, files, modules) comes near the limit; if it did,
/// the count stops there instead of wrapping.
pub(crate) fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
