use blake2b_differential::Blake2bHarness;
use ckb_vm_differential_test::warmstart_check;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn blake2b_matches_reference(input in proptest::collection::vec(any::<u8>(), 1..1025)) {
        warmstart_check::<Blake2bHarness>(&input)?;
    }
}

#[test]
fn long_offset_input_matches_reference() {
    let input = (0..602).map(|i| i as u8).collect::<Vec<_>>();
    warmstart_check::<Blake2bHarness>(&input).unwrap();
}
