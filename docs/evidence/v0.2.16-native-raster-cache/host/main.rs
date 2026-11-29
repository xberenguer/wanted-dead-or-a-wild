#[path = "../kernel.rs"]
#[allow(dead_code)]
mod probe;
fn main() {
    let mut frame = vec![0u32; probe::PIXELS];
    let frame = <&mut [u32; probe::PIXELS]>::try_from(frame.as_mut_slice()).unwrap();
    let mut baseline = None;
    for cached in [false, true] {
        let r = if cached {
            probe::measure::<true>(frame, || 1, || {})
        } else {
            probe::measure::<false>(frame, || 1, || {})
        };
        assert_eq!(
            (
                r.errors,
                r.mismatches,
                r.coverage_mismatches,
                r.max_texel_delta
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(
            (r.fragments, r.triangles, r.nonzero, r.compared),
            (138140, 50, 50733, 217156)
        );
        assert_eq!(r.reciprocal_hits + r.reciprocal_divides, 138140);
        if cached {
            assert_eq!((r.reciprocal_hits, r.reciprocal_divides), (135386, 2754));
        } else {
            assert_eq!((r.reciprocal_hits, r.reciprocal_divides), (0, 138140));
        }
        if let Some(old) = baseline {
            assert_eq!(old, r.checksum);
        }
        baseline = Some(r.checksum);
        println!(
            r#"{{"passed":true,"scope":"Host complete encoded-frame/oracle preflight; native instruction substituted, no native timing or Game FPS","cached_branch":{},"fragments":{},"triangles":{},"shaded":{},"polls":{},"nonzero":{},"compared":{},"checksum":{}}}"#,
            cached, r.fragments, r.triangles, r.shaded, r.polls, r.nonzero, r.compared, r.checksum
        );
    }
}
