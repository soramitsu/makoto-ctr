//! Produce exact Ctr32BE counter blocks through the RustCrypto mode implementation.
use ctr::{CtrFlavor, cipher::consts::U16, flavors::Ctr32BE};
fn main() {
    let suffixes = [
        0u32, 1, 0xfe, 0xff, 0x0100, 0xfeff, 0xffff, 0x00ffffff, 0x7fffffff, 0x80000000,
        0xff000000, 0xfffffffe, 0xffffffff,
    ];
    let positions = [
        0u32, 1, 2, 3, 0x7f, 0xff, 0x100, 0xffff, 0x10000, 0x1000000, 0x7fffffff, 0x80000000,
        0xfffffffd, 0xfffffffe, 0xffffffff,
    ];
    for (s, suffix) in suffixes.iter().enumerate() {
        let mut input = [0u8; 16];
        for (i, v) in input[..12].iter_mut().enumerate() {
            *v = (0x9d + s * 91 + i * 37) as u8;
        }
        input[12..].copy_from_slice(&suffix.to_be_bytes());
        let mut state = <Ctr32BE as CtrFlavor<U16>>::from_nonce(&input.into());
        for position in positions {
            <Ctr32BE as CtrFlavor<U16>>::set_from_backend(&mut state, position);
            let block = <Ctr32BE as CtrFlavor<U16>>::current_block(&state);
            println!(
                "{}",
                block
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
