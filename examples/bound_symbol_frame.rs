#[path = "../tests/support/bound_frame.rs"]
mod fixture;
fn main() {
    let root = std::path::PathBuf::from(std::env::args().nth(1).expect("new output directory"));
    let allowed = std::fs::canonicalize(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../work/target-binding"
    ))
    .unwrap();
    assert_eq!(
        std::fs::canonicalize(root.parent().unwrap()).unwrap(),
        allowed
    );
    assert!(std::fs::symlink_metadata(&root).is_err());
    std::fs::create_dir(&root).unwrap();
    let mut f = fixture::Frame::new();
    fixture::Frame::ppm(&root.join("baseline.ppm"), &f.draw()[..]);
    f.begin_highlight();
    for frame in 0..=100 {
        if frame == 75 {
            f.restore_white()
        }
        if frame > 0 {
            f.advance(0.016)
        }
        if frame % 2 == 0 {
            fixture::Frame::ppm(&root.join(format!("frame-{frame:03}.ppm")), &f.draw()[..]);
        }
    }
    let g = &f.capture.app.game;
    std::fs::write(root.join("capture.json"),format!("{{\"scope\":\"Host diagnostic over a genuine local paid-round snapshot; literal target-bound symbol recipes, explicitly dispatched clock and union win mask; not normal Game activation, original phase timing, GPU pixels or device FPS\",\"seed\":{},\"game_now_ms\":{},\"win_mask\":{},\"round_win_minor\":{},\"credits_minor\":{},\"dt_seconds\":0.016,\"capture_every_updates\":2,\"updates\":100,\"completion_count\":{},\"pending_players\":{}}}\n",f.capture.seed,f.capture.now,g.result.mask,g.round_win,g.credits,f.completions.len(),f.players.active_players())).unwrap();
}
