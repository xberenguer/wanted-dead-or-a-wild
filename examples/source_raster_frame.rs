#[path = "../tests/support/raster_frame.rs"]
mod fixture;
fn main() {
    let directory = std::path::PathBuf::from(std::env::args().nth(1).expect("output directory"));
    std::fs::create_dir_all(&directory).unwrap();
    let c = fixture::capture();
    fixture::ppm(&directory.join("source-raster.ppm"), &c.pixels[..]);
    fixture::ppm(&directory.join("legacy.ppm"), &c.legacy[..]);
    let report = format!(
        "{{\"scope\":\"Host static paid snapshot; captured source camera plus declared round fit; not original GPU/gameplay timing/native FPS acceptance\",\"seed\":{},\"now_ms\":{},\"credits_minor\":{},\"stake_minor\":{},\"grid\":{:?},\"packet_count\":{},\"fragments\":{},\"region_tests\":{},\"certified_fragments\":{},\"fallback_fragments\":{},\"repeat_draw_identical\":true,\"draw_mutated_money_rng_or_bindings\":false}}\n",
        c.seed,
        c.now,
        c.app.game.credits,
        c.app.game.bet(),
        c.app.game.grid,
        c.packet_count,
        c.fragments,
        c.region_stats.region_tests,
        c.region_stats.certified_fragments,
        c.region_stats.fallback_fragments
    );
    std::fs::write(directory.join("capture.json"), report).unwrap();
}
