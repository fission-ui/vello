use crate::GpuStrip;
use crate::util::RangedSlice;
use core::mem::size_of;

pub(super) fn reserve_strip_pair(
    upload_offset: &mut u64,
    opaque_strips: &[GpuStrip],
    alpha_strips: RangedSlice<'_, GpuStrip>,
) -> core::ops::Range<u64> {
    let strip_count = opaque_strips.len() + alpha_strips.len();
    let byte_len = (strip_count * size_of::<GpuStrip>()) as u64;
    let start = *upload_offset;
    *upload_offset = upload_offset
        .checked_add(byte_len)
        .expect("scheduled strip upload offset overflowed");
    start..*upload_offset
}

#[cfg(test)]
mod tests {
    use super::reserve_strip_pair;
    use crate::GpuStrip;
    use crate::util::{RangedSlice, Ranges, VecExt};
    use alloc::vec::Vec;
    use core::mem::size_of;

    fn strip(x: u16) -> GpuStrip {
        GpuStrip {
            x,
            y: 0,
            width: 1,
            dense_width_or_rect_height: 1,
            col_idx_or_rect_frac: 0,
            payload: 0,
            paint_and_rect_flag: 0,
            depth_index: 0,
        }
    }

    #[test]
    fn strip_uploads_use_distinct_ranges_and_preserve_pass_order() {
        let opaque = [strip(1)];
        let mut alpha = Vec::new();
        let mut alpha_ranges = Ranges::default();
        alpha.push_ranged(&mut alpha_ranges, strip(2));
        alpha.push_ranged(&mut alpha_ranges, strip(3));

        let mut upload_offset = 0;
        let first_range =
            reserve_strip_pair(&mut upload_offset, &opaque, alpha.ranged(&alpha_ranges));
        let second_range =
            reserve_strip_pair(&mut upload_offset, &[strip(4)], RangedSlice::empty());

        let strip_size = size_of::<GpuStrip>() as u64;
        assert_eq!(first_range, 0..3 * strip_size);
        assert_eq!(second_range, 3 * strip_size..4 * strip_size);
        assert_eq!(upload_offset, 4 * strip_size);
    }
}
