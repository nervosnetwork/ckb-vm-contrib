# CKB-FIPS202 Rust Bindings

Rust bindings for the optimized FIPS202 implementation for CKB-VM.

Use `Keccak256` for Ethereum hashes and `Sha3_256` for FIPS 202 SHA3-256.
Both expose `new()`, `update(&[u8])` and `finalize(&mut [u8; 32])`, with
different padding suffixes.

## Performance benchmark

The project we compared is [sha3](https://crates.io/crates/sha3).

```sh
# Shake128
$ cargo run --release --example ckb_opt_fips202_shake128 # All cycles: 149207038(142.3M)
$ cargo run --release --example sha3_shake128            # All cycles: 496003644(473.0M)

# Shake256
$ cargo run --release --example ckb_opt_fips202_shake256 # All cycles: 149207046(142.3M)
$ cargo run --release --example sha3_shake256            # All cycles: 487403648(464.8M)

# Sha3-256
$ cargo run --release --example ckb_opt_fips202_sha3_256 # All cycles: 151031529(144.0M)
$ cargo run --release --example sha3_256                 # All cycles: 255403524(243.6M)

# Sha3-512
$ cargo run --release --example ckb_opt_fips202_sha3_512 # All cycles: 190982005(182.1M)
$ cargo run --release --example sha3_512                 # All cycles: 244129047(232.8M)
```

Our research found that in the sha3 crate's Shake128 and Shake256 implementations, the performance bottleneck is in the [finalize_xof](https://docs.rs/sha3/0.11.0/sha3/struct.Shake128.html#method.finalize_xof) method, while the rest of the implementation performs similarly to ckb_opt_fips202. In typical hash-tree scenarios, ckb_opt_fips202 has a clear advantage, delivering nearly a 3.3x performance improvement.
