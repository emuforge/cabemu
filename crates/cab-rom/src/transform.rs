//! Byte-swap, interleave, and de-interleave helpers for multi-chip arcade ROMs.

/// Swaps adjacent bytes in every 16-bit word in-place (`[a, b]` -> `[b, a]`).
pub fn swap_bytes_16(buf: &mut [u8]) {
    for pair in buf.as_chunks_mut::<2>().0 {
        pair.swap(0, 1);
    }
}

/// Reverses the 4 bytes of every 32-bit word in-place (`[a, b, c, d]` -> `[d, c, b, a]`).
pub fn swap_bytes_32(buf: &mut [u8]) {
    for quad in buf.as_chunks_mut::<4>().0 {
        quad.reverse();
    }
}

/// Reverses all bytes in `buf` in-place.
pub fn reverse_bytes(buf: &mut [u8]) {
    buf.reverse();
}

/// Interleaves `even` and `odd` byte slices into `dst` (`dst[0]=even[0], dst[1]=odd[0], ...`).
///
/// Stops at `min(even.len(), odd.len(), dst.len() / 2)`.
pub fn interleave_bytes(dst: &mut [u8], even: &[u8], odd: &[u8]) {
    let n = even.len().min(odd.len()).min(dst.len() / 2);
    for i in 0..n {
        dst[i * 2] = even[i];
        dst[i * 2 + 1] = odd[i];
    }
}

/// Interleaves 16-bit words from `low` and `high` slices into `dst` (stride 4 bytes).
///
/// Places `low[2*i..2*i+2]` at `dst[4*i..4*i+2]` and `high[2*i..2*i+2]` at `dst[4*i+2..4*i+4]`.
pub fn interleave_words_16(dst: &mut [u8], low: &[u8], high: &[u8]) {
    let words = (low.len() / 2).min(high.len() / 2).min(dst.len() / 4);
    for i in 0..words {
        dst[i * 4] = low[i * 2];
        dst[i * 4 + 1] = low[i * 2 + 1];
        dst[i * 4 + 2] = high[i * 2];
        dst[i * 4 + 3] = high[i * 2 + 1];
    }
}

/// Splits an interleaved byte slice into separate `(even, odd)` buffers.
#[must_use]
pub fn deinterleave_bytes(src: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let pairs = src.len() / 2;
    let mut even = Vec::with_capacity(pairs);
    let mut odd = Vec::with_capacity(pairs);
    for pair in src.as_chunks::<2>().0 {
        even.push(pair[0]);
        odd.push(pair[1]);
    }
    (even, odd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_swaps_and_interleaving_round_trip() {
        let mut w16 = [0x12, 0x34, 0x56, 0x78];
        swap_bytes_16(&mut w16);
        assert_eq!(w16, [0x34, 0x12, 0x78, 0x56]);

        let mut w32 = [0x01, 0x02, 0x03, 0x04, 0xAA, 0xBB, 0xCC, 0xDD];
        swap_bytes_32(&mut w32);
        assert_eq!(w32, [0x04, 0x03, 0x02, 0x01, 0xDD, 0xCC, 0xBB, 0xAA]);

        let mut dst = [0u8; 6];
        interleave_bytes(&mut dst, &[1, 3, 5], &[2, 4, 6]);
        assert_eq!(dst, [1, 2, 3, 4, 5, 6]);
        assert_eq!(deinterleave_bytes(&dst), (vec![1, 3, 5], vec![2, 4, 6]));

        let mut wdst = [0u8; 8];
        interleave_words_16(&mut wdst, &[0x10, 0x11, 0x20, 0x21], &[0x30, 0x31, 0x40, 0x41]);
        assert_eq!(wdst, [0x10, 0x11, 0x30, 0x31, 0x20, 0x21, 0x40, 0x41]);
    }
}
