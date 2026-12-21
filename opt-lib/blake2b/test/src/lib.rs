#![cfg_attr(target_arch = "riscv64", no_std)]
#![cfg_attr(target_arch = "riscv64", no_main)]

#[cfg(target_arch = "riscv64")]
use alloc::vec::Vec;

#[cfg(target_arch = "riscv64")]
fn bytes_mut(storage: &mut [u64]) -> &mut [u8] {
    let len = storage.len() * core::mem::size_of::<u64>();
    unsafe { core::slice::from_raw_parts_mut(storage.as_mut_ptr().cast::<u8>(), len) }
}

ckb_vm_differential_test::harness! {
    name:      Blake2bHarness,
    input:     Vec<u8>,
    output:    ([u8; 32], [u8; 32]),
    port:      |m: &Vec<u8>| {
        let payload = &m[1..];
        let mut message_storage = [0u64; 129];
        let message = bytes_mut(&mut message_storage);
        message[1..1 + payload.len()].copy_from_slice(payload);
        let input = &message[1..1 + payload.len()];

        let mut params = ckb_opt_blake2b::blake2b_params();
        params.digest(32);
        let mut one_shot = ckb_opt_blake2b::blake2b(params);
        one_shot.update(input);
        let mut one_shot_digest = [0u8; 32];
        one_shot.digest(&mut one_shot_digest);

        let mut params = ckb_opt_blake2b::blake2b_params();
        params.digest(32);
        let mut split = ckb_opt_blake2b::blake2b(params);
        let split_at = payload.len().min(1);
        split.update(&input[..split_at]);
        let rest = &payload[split_at..];
        let mut split_storage = [0u64; 129];
        let split_data = bytes_mut(&mut split_storage);
        split_data[..rest.len()].copy_from_slice(rest);
        split.update(&split_data[..rest.len()]);
        let mut split_digest = [0u8; 32];
        split.digest(&mut split_digest);

        (one_shot_digest, split_digest)
    },
    reference: |m: &Vec<u8>| {
        use blake2::digest::{Update, VariableOutput};

        let mut h = blake2::Blake2bVar::new(32).unwrap();
        h.update(&m[1..]);
        let mut digest = [0u8; 32];
        h.finalize_variable(&mut digest).unwrap();
        (digest, digest)
    },
}

ckb_vm_differential_test::entry!(Blake2bHarness);
