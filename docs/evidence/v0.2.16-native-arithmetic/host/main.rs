#[path = "../kernel.rs"]
#[allow(dead_code)]
mod probe;
fn main() {
    let d = probe::direct(|| {});
    assert_eq!(
        (
            d.tested,
            d.mismatches,
            d.distinguisher_hw,
            d.distinguisher_soft
        ),
        (10020, 0, 0xa8800000, 0xa8800000)
    );
    let mut out = vec![0u32; probe::OUTPUT_WORDS];
    let out = <&mut [u32; probe::OUTPUT_WORDS]>::try_from(out.as_mut_slice()).unwrap();
    let soft = probe::measure::<false>(out, || 1, || {});
    let hardware = probe::measure::<true>(out, || 1, || {});
    assert_eq!(
        (soft.errors, soft.mismatches, soft.words, soft.checksum),
        (0, 0, 12420, hardware.checksum)
    );
    assert_eq!(
        (hardware.errors, hardware.mismatches, hardware.words),
        (0, 0, 12420)
    );
    println!(
        r#"{{"passed":true,"scope":"Host protocol/oracle preflight with software substitution, not device hardware math or timing","words":12420,"checksum":{},"direct_cases":10020}}"#,
        hardware.checksum
    );
}
