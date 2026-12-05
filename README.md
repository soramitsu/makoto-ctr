# Makoto CTR

This Kamotsu library implements the 16-byte Ctr32BE counter-block layout used by Iroha's SM4-GCM implementation. `ctr32_be::block_at(&initial, position)` copies the first 12 bytes and adds the 32-bit position to the last four bytes in big-endian order modulo 2³². For example, GCM's initial block ends in 1, and position 1 yields the first payload counter ending in 2.

The caller encrypts each counter block with its selected block cipher and enforces the mode's payload limits. The library has no runtime dependencies or I/O capabilities.

## Verification

```sh
kamotsu --package conformance test --native
python3 conformance/compare.py
```

The conformance harness compares all 16 bytes for 195 counter and position combinations against RustCrypto `ctr = 0.10.1`, including carries at every suffix byte and full suffix wraparound. Licensed under Apache-2.0.
