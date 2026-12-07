//! Arbitrary bytes as a raw LZ4 block.
//!
//! An LZ4 block carries no length of its own, so the caller supplies one — and
//! that makes this the more dangerous of the two entry points. The decoder is
//! being told how much to write by one input and what to write by another, and
//! nothing forces the two to agree. The native path at least reads its length
//! from the same bytes it then validates.
//!
//! This is also the entry point a migrating caller reaches first, pointing it
//! at blocks some other library wrote.

#![no_main]

use libfuzzer_sys::fuzz_target;

/// Each 16-bit draw is worth this many output bytes, which puts the top of the
/// range at 256 KiB: four times the window, so matches that reach back the full
/// 64 KiB stay reachable. `seed.py` encodes its lengths with the same factor.
///
/// It was 97 with an 8 MiB cap. The decoder reserves `declared` before it reads
/// a byte, and almost every input here is rejected a few bytes in, so the run
/// spent its time allocating ~3 MiB buffers it never wrote: 2,700 execs/s in CI
/// against 130,000 for decode_native. The branches are the same at 256 KiB as
/// at 8 MiB; only the allocation is not.
const BYTES_PER_STEP: usize = 4;

fuzz_target!(|data: &[u8]| {
    // First two bytes choose the declared length, the rest is the block. A
    // length drawn from the same bytes as the body lets the search correlate
    // the two, which is how it finds the case where they nearly agree.
    if data.len() < 2 {
        return;
    }
    let (head, block) = data.split_at(2);
    let declared = u16::from_le_bytes([head[0], head[1]]) as usize * BYTES_PER_STEP;

    let mut out = Vec::new();
    if lzvolt::decompress_lz4(block, &mut out, declared).is_ok() {
        assert_eq!(
            out.len(),
            declared,
            "block was told {declared} bytes and produced {}",
            out.len()
        );
    }
});
