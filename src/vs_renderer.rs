//! Composes genuine source VS bodies and multiplier layers over landed reels.
//! Owned arenas allow firmware PSRAM allocation and bounded SRAM flash staging.
use crate::{
    body_player::{self, Player, ReadAt, Winner},
    duel::Sequence,
    game::{Game, Phase},
    numeric_overlay::{self, DrawParams, GlyphCache, NumericPlayer},
    render::{PIXELS, REEL_PITCH_X, W},
    vs_final_cache::{self, Cache, Key},
};
pub const FINAL_CACHE_SLOTS: usize = vs_final_cache::SLOTS;
pub const FINAL_CACHE_BYTES: usize = vs_final_cache::BYTES + crate::underlay::BYTES;
pub const COMPOSITE_BYTES: usize = PIXELS * 2;
/// Integer native pixel translation of an existing authored body frame. This
/// preserves source art but does not claim subpixel GPU resampling equivalence.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub dx: i32,
    pub dy: i32,
}
pub trait Placements {
    fn placement(&mut self, outgoing: bool, index: usize) -> Option<Placement>;
}
struct LegacyPlacements;
impl Placements for LegacyPlacements {
    fn placement(&mut self, _: bool, _: usize) -> Option<Placement> {
        Some(Placement { dx: 0, dy: 0 })
    }
}

pub const GLYPH_CACHE_BYTES: usize = 26 * numeric_overlay::MAX_CACHED_GLYPH_BYTES;
pub struct Renderer<'a, B: ReadAt, M: ReadAt, G: ReadAt> {
    pub body: Player<'a, B>,
    pub numeric: NumericPlayer<M, G>,
    compressed: &'a mut [u8],
    decoded: &'a mut [u8],
    glyph_cache: GlyphCache<'a, 26>,
    final_cache: Cache<'a>,
    background_rows: crate::underlay::Rows<'a>,
    composite: &'a mut [u16; PIXELS],
    grid: body_player::Rect,
    pub frames: u32,
    pub errors: u32,
    pub body_us: u64,
    pub numeric_us: u64,
    pub select_us: u64,
    pub numeric_pixels: usize,
    skip_grid: crate::game::Grid,
    skip_actions: [crate::duel::Duel; 5],
    skip_count: u8,
    skip_epoch: u32,
    skip_mask: u32,
    skip_valid: bool,
}
impl<'a, B: ReadAt, M: ReadAt, G: ReadAt> Renderer<'a, B, M, G> {
    pub fn new(
        body: Player<'a, B>,
        numeric: NumericPlayer<M, G>,
        compressed: &'a mut [u8],
        decoded: &'a mut [u8],
        glyphs: &'a mut [u8],
        finals: &'a mut [u8],
        composite: &'a mut [u16; PIXELS],
    ) -> Option<Self> {
        if compressed.len() < body_player::MAX_COMPRESSED_BYTES
            || decoded.len() < body_player::MAX_RLE_BYTES
            || finals.len() < FINAL_CACHE_BYTES
        {
            return None;
        }
        composite.fill(0);
        let (finals, background_rows) = finals.split_at_mut(vs_final_cache::BYTES);
        Some(Self {
            body,
            numeric,
            compressed,
            decoded,
            glyph_cache: GlyphCache::new(glyphs).ok()?,
            final_cache: Cache::new(finals)?,
            background_rows: crate::underlay::Rows::new(background_rows),
            composite,
            grid: body_player::RUNTIME_GRID,
            frames: 0,
            errors: 0,
            body_us: 0,
            numeric_us: 0,
            select_us: 0,
            numeric_pixels: 0,
            skip_grid: [[0; 5]; 5],
            skip_actions: [crate::duel::Duel::EMPTY; 5],
            skip_count: 0,
            skip_epoch: 0,
            skip_mask: 0,
            skip_valid: false,
        })
    }
    /// Replay immutable source-raster fixtures at their original80/103 origin.
    /// Live rendering uses new(), including the corrected source Reel transform.
    pub fn new_source(
        body: Player<'a, B>,
        numeric: NumericPlayer<M, G>,
        compressed: &'a mut [u8],
        decoded: &'a mut [u8],
        glyphs: &'a mut [u8],
        finals: &'a mut [u8],
        composite: &'a mut [u16; PIXELS],
    ) -> Option<Self> {
        let mut renderer = Self::new(
            body, numeric, compressed, decoded, glyphs, finals, composite,
        )?;
        renderer.grid = body_player::SOURCE_GRID;
        Some(renderer)
    }
    pub fn grid(&self) -> body_player::Rect {
        self.grid
    }
    pub fn draw(&mut self, game: &Game, now: u32, pixels: &mut [u16; PIXELS]) -> bool {
        self.draw_profiled(game, now, pixels, || 0)
    }
    /// Skip a landed icon only if EVERY visible ink pixel will be overwritten
    /// by its completed, fully opaque source body. Keep actual transparent
    /// underlay and source overflow; no whole-column blanking or guessed box.
    pub fn occluded_symbols(&mut self, game: &Game, sprites: &[u8]) -> u32 {
        if !matches!(game.phase, Phase::Ready | Phase::Duel | Phase::Award)
            || sprites.len() < 17 * 64 * 64 * 2
        {
            return 0;
        }
        let count = game.duels.completed.min(game.duels.count);
        let epoch = self.final_cache.epoch();
        if self.skip_valid
            && self.skip_grid == game.grid
            && self.skip_actions == game.duels.actions
            && self.skip_count == count
            && self.skip_epoch == epoch
        {
            return self.skip_mask;
        }
        let mut flags = 0u32;
        for action in &game.duels.actions[..count as usize] {
            let Some(slot) = self.final_cache.for_action(*action) else {
                continue;
            };
            let column = usize::from(action.column);
            let origin = self.grid.left + column as i32 * REEL_PITCH_X;
            let coverage = self.final_cache.mask(slot);
            for row in 0..5 {
                let symbol = usize::from(game.grid[row][column]);
                if symbol >= 17 {
                    continue;
                }
                let mut covered = true;
                'pixels: for yy in 0..64 {
                    for xx in 0..64 {
                        let px = origin + crate::layout::STATIC_DX + xx as i32;
                        let py = self.grid.top
                            + row as i32 * crate::layout::REEL_PITCH_Y
                            + crate::layout::STATIC_DY
                            + yy as i32;
                        if px < self.grid.left
                            || px >= self.grid.right
                            || py < self.grid.top
                            || py >= self.grid.bottom
                        {
                            continue;
                        }
                        let at = (symbol * 64 * 64 + yy * 64 + xx) * 2;
                        if u16::from_le_bytes([sprites[at], sprites[at + 1]]) == 0xf81f {
                            continue;
                        }
                        if !vs_final_cache::opaque(
                            coverage,
                            origin,
                            self.grid.top,
                            px as usize,
                            py as usize,
                        ) {
                            covered = false;
                            break 'pixels;
                        }
                    }
                }
                if covered {
                    flags |= 1 << (row * 5 + column);
                }
            }
        }
        self.skip_grid = game.grid;
        // This union is rebuilt only when completed source bodies/cache keys
        // change, never as a per-pixel mask test in the regular frame loop.
        let slots: [Option<(usize, i32)>; 5] = core::array::from_fn(|i| {
            if i >= count as usize {
                return None;
            }
            let action = game.duels.actions[i];
            self.final_cache.for_action(action).map(|slot| {
                (
                    slot,
                    self.grid.left + i32::from(action.column) * REEL_PITCH_X,
                )
            })
        });
        for y in 0..crate::underlay::ROWS {
            let mut ranges = [[0u16; 2]; crate::underlay::MAX_SPANS];
            let mut n = 0;
            let mut x = 0u16;
            let covered = |x: u16| {
                slots.iter().flatten().any(|&(slot, origin)| {
                    vs_final_cache::opaque(
                        self.final_cache.mask(slot),
                        origin,
                        self.grid.top,
                        (self.grid.left + i32::from(x)) as usize,
                        (self.grid.top as usize) + y,
                    )
                })
            };
            let mut fallback = false;
            while x < crate::underlay::WIDTH {
                while x < crate::underlay::WIDTH && covered(x) {
                    x += 1;
                }
                if x == crate::underlay::WIDTH {
                    break;
                }
                let start = x;
                while x < crate::underlay::WIDTH && !covered(x) {
                    x += 1;
                }
                if n == ranges.len() {
                    fallback = true;
                    break;
                }
                ranges[n] = [start, x];
                n += 1;
            }
            if fallback {
                self.background_rows.set(y, &[[0, crate::underlay::WIDTH]]);
            } else {
                self.background_rows.set(y, &ranges[..n]);
            }
        }
        self.skip_actions = game.duels.actions;
        self.skip_count = count;
        self.skip_epoch = epoch;
        self.skip_mask = flags;
        self.skip_valid = true;
        flags
    }
    pub fn background_rows(&self, game: &Game) -> Option<&crate::underlay::Rows<'a>> {
        (matches!(game.phase, Phase::Ready | Phase::Duel | Phase::Award)
            && game.duels.completed > 0
            && self.skip_valid
            && self.skip_grid == game.grid
            && self.skip_actions == game.duels.actions
            && self.skip_count == game.duels.completed.min(game.duels.count)
            && self.skip_epoch == self.final_cache.epoch())
        .then_some(&self.background_rows)
    }
    pub fn draw_profiled(
        &mut self,
        game: &Game,
        now: u32,
        pixels: &mut [u16; PIXELS],
        clock: impl FnMut() -> u64,
    ) -> bool {
        self.draw_profiled_with_placements(game, now, pixels, clock, &mut LegacyPlacements)
    }
    /// Caller selects one coherent owner snapshot for BOTH backings and body.
    /// None suppresses a detached/disposed overlay and all its numeric layers.
    pub fn draw_profiled_with_placements(
        &mut self,
        game: &Game,
        now: u32,
        pixels: &mut [u16; PIXELS],
        clock: impl FnMut() -> u64,
        placements: &mut impl Placements,
    ) -> bool {
        self.draw_profiled_sequences(
            game.phase,
            &game.duels,
            &game.outgoing_duels,
            now,
            pixels,
            clock,
            placements,
        )
    }
    /// Presentation ownership may outlive logical Game sequence resets on bonus
    /// entry/exit. These borrowed inputs cannot change settlement or outcome state.
    pub fn draw_profiled_sequences(
        &mut self,
        phase: Phase,
        sequence: &crate::duel::Sequence,
        outgoing: &crate::duel::Fade,
        now: u32,
        pixels: &mut [u16; PIXELS],
        clock: impl FnMut() -> u64,
        placements: &mut impl Placements,
    ) -> bool {
        if phase == Phase::Summary {
            self.body_us = 0;
            self.numeric_us = 0;
            self.select_us = 0;
            self.numeric_pixels = 0;
            return true;
        }
        self.draw_sequences_alpha(
            phase, sequence, outgoing, now, pixels, 255, clock, placements,
        )
    }
    pub fn draw_result_fade(
        &mut self,
        game: &Game,
        now: u32,
        pixels: &mut [u16; PIXELS],
        opacity: u8,
        clock: impl FnMut() -> u64,
    ) -> bool {
        self.draw_result_fade_sequences(
            &game.duels,
            now,
            pixels,
            opacity,
            clock,
            &mut LegacyPlacements,
        )
    }
    /// Original result-entry alpha on each VS body and numeral layer. Kept
    /// separate from ordinary draw admission: Summary is visible only while
    /// the feature-exit owner explicitly admits the first250ms.
    pub fn draw_result_fade_sequences(
        &mut self,
        sequence: &crate::duel::Sequence,
        now: u32,
        pixels: &mut [u16; PIXELS],
        opacity: u8,
        clock: impl FnMut() -> u64,
        placements: &mut impl Placements,
    ) -> bool {
        self.draw_sequences_alpha(
            Phase::Summary,
            sequence,
            &crate::duel::Fade::EMPTY,
            now,
            pixels,
            opacity,
            clock,
            placements,
        )
    }
    fn draw_sequences_alpha(
        &mut self,
        phase: Phase,
        sequence: &crate::duel::Sequence,
        outgoing: &crate::duel::Fade,
        now: u32,
        pixels: &mut [u16; PIXELS],
        opacity: u8,
        mut clock: impl FnMut() -> u64,
        placements: &mut impl Placements,
    ) -> bool {
        self.body_us = 0;
        self.numeric_us = 0;
        self.select_us = 0;
        self.numeric_pixels = 0;
        if !matches!(
            phase,
            Phase::Ready | Phase::Spin | Phase::Duel | Phase::Award | Phase::Summary
        ) {
            return true;
        }
        let mut okay = true;
        if phase == Phase::Spin {
            let alpha = outgoing.alpha(now);
            if alpha != 0 {
                okay &= self.sequence(
                    &outgoing.sequence,
                    now,
                    alpha,
                    pixels,
                    &mut clock,
                    true,
                    placements,
                );
            }
        }
        okay &= self.sequence(
            sequence, now, opacity, pixels, &mut clock, false, placements,
        );
        self.frames = self.frames.wrapping_add(1);
        if !okay {
            self.errors = self.errors.saturating_add(1);
        }
        okay
    }
    fn sequence(
        &mut self,
        sequence: &Sequence,
        now: u32,
        alpha: u8,
        pixels: &mut [u16; PIXELS],
        clock: &mut impl FnMut() -> u64,
        outgoing: bool,
        placements: &mut impl Placements,
    ) -> bool {
        for (index, action) in sequence.started().iter().enumerate() {
            let Some(placement) = placements.placement(outgoing, index) else {
                continue;
            };
            let select_at = clock();
            let winner = if action.bottom_wins {
                Winner::Bottom
            } else {
                Winner::Top
            };
            let Some(clip) = self.body.clip_for(action.row, winner) else {
                return false;
            };
            let time = if index < sequence.completed as usize {
                u64::from(body_player::DURATION_US)
            } else {
                u64::from(sequence.progress_at(now))
            };
            let Ok(selection) = self.body.at_time(clip, time, body_player::Rate::NORMAL) else {
                return false;
            };
            let origin_x = self.grid.left + i32::from(action.column) * REEL_PITCH_X + placement.dx;
            let origin_y = self.grid.top + placement.dy;
            let body_at = clock();
            self.select_us += body_at.saturating_sub(select_at);
            // Existing final composite cache is anchored vertically. A moving
            // owner uses raw authored RGBA, so no shifted cache/mask is reused.
            if placement.dx != 0 || placement.dy != 0 {
                let raw_slot = if selection.finished {
                    self.final_cache.find(Key {
                        frame: selection.frame_id,
                        column: action.column,
                        winner: action.winner,
                        loser: action.loser,
                        row: action.row,
                        bottom_wins: action.bottom_wins,
                    })
                } else {
                    None
                };
                let frame = if let Some(slot) = raw_slot {
                    self.body
                        .cached_frame(selection.frame_id, self.final_cache.raw(slot))
                        .ok()
                } else {
                    self.body
                        .decode(selection, self.compressed, self.decoded)
                        .ok()
                };
                let Some(frame) = frame else {
                    return false;
                };
                if frame
                    .blit_rgb565_alpha(
                        pixels,
                        W,
                        W,
                        origin_x + body_player::BODY_X_OFFSET,
                        origin_y,
                        self.grid,
                        alpha,
                    )
                    .is_err()
                {
                    return false;
                }
                let numeric_at = clock();
                self.body_us += numeric_at.saturating_sub(body_at);
                match self.numeric.draw(
                    selection,
                    DrawParams {
                        winner_value: action.winner,
                        opponent_value: action.loser,
                        origin_x,
                        origin_y,
                        opacity: alpha,
                        clip: self.grid,
                    },
                    pixels,
                    W,
                    W,
                    self.compressed,
                    &mut self.glyph_cache,
                ) {
                    Ok(stats) => self.numeric_pixels += stats.blended_pixels,
                    Err(_) => return false,
                }
                self.numeric_us += clock().saturating_sub(numeric_at);
                continue;
            }
            let mut cached_slot = None;
            if selection.finished {
                let key = Key {
                    frame: selection.frame_id,
                    column: action.column,
                    winner: action.winner,
                    loser: action.loser,
                    row: action.row,
                    bottom_wins: action.bottom_wins,
                };
                let slot = if let Some(slot) = self.final_cache.find(key) {
                    slot
                } else {
                    let Ok(frame) = self.body.decode(selection, self.compressed, self.decoded)
                    else {
                        return false;
                    };
                    let slot = self.final_cache.reserve(&frame);
                    if frame
                        .blit_rgb565(
                            self.composite,
                            W,
                            W,
                            origin_x + body_player::BODY_X_OFFSET,
                            self.grid.top,
                            self.grid,
                        )
                        .is_err()
                    {
                        return false;
                    }
                    if self
                        .numeric
                        .draw(
                            selection,
                            DrawParams {
                                winner_value: action.winner,
                                opponent_value: action.loser,
                                origin_x,
                                origin_y: self.grid.top,
                                opacity: 255,
                                clip: self.grid,
                            },
                            self.composite,
                            W,
                            W,
                            self.compressed,
                            &mut self.glyph_cache,
                        )
                        .is_err()
                    {
                        return false;
                    }
                    self.final_cache
                        .bake(slot, key, self.composite, origin_x, self.grid.top);
                    slot
                };
                if alpha == 255 {
                    self.final_cache.blit(slot, pixels, origin_x, self.grid);
                    cached_slot = Some(slot);
                } else {
                    let Ok(frame) = self
                        .body
                        .cached_frame(selection.frame_id, self.final_cache.raw(slot))
                    else {
                        return false;
                    };
                    if frame
                        .blit_rgb565_alpha(
                            pixels,
                            W,
                            W,
                            origin_x + body_player::BODY_X_OFFSET,
                            self.grid.top,
                            self.grid,
                            alpha,
                        )
                        .is_err()
                    {
                        return false;
                    }
                }
            } else {
                let Ok(frame) = self.body.decode(selection, self.compressed, self.decoded) else {
                    return false;
                };
                if frame
                    .blit_rgb565_alpha(
                        pixels,
                        W,
                        W,
                        origin_x + body_player::BODY_X_OFFSET,
                        self.grid.top,
                        self.grid,
                        alpha,
                    )
                    .is_err()
                {
                    return false;
                }
            }
            let numeric_at = clock();
            self.body_us += numeric_at.saturating_sub(body_at);
            let mask = cached_slot.map(|slot| self.final_cache.mask(slot));
            let drawn = self.numeric.draw_masked(
                selection,
                DrawParams {
                    winner_value: action.winner,
                    opponent_value: action.loser,
                    origin_x,
                    origin_y: self.grid.top,
                    opacity: alpha,
                    clip: self.grid,
                },
                pixels,
                W,
                W,
                self.compressed,
                &mut self.glyph_cache,
                |x, y| {
                    mask.is_none_or(|mask| {
                        !vs_final_cache::opaque(mask, origin_x, self.grid.top, x, y)
                    })
                },
            );
            self.numeric_us += clock().saturating_sub(numeric_at);
            match drawn {
                Ok(stats) => self.numeric_pixels += stats.blended_pixels,
                Err(_) => return false,
            }
        }
        true
    }
}
