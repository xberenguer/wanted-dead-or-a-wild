//! Bound source tile stage: real artwork, shader and raster, without a clock.
//! Callers still own linked shader stages, actual pass tests and color commit.
use super::{art, raster, sampler, shader, uv};
use crate::tile_animation::Material;

#[derive(Clone, Copy)]
pub struct Input<'a, 'pixels> {
    pub mapping: &'a uv::Mapping,
    pub image: &'a art::Image<'pixels>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Packed(art::Packed),
    Rgba([f64; 4]),
}
impl Color {
    /// Commit color only after the caller's actual depth/stencil/discard tests.
    pub fn blend(
        self,
        target: &mut raster::Rgb565<'_>,
        x: usize,
        y: usize,
    ) -> Result<(), raster::Error> {
        match self {
            Self::Packed(p) => target.blend_packed(x, y, p),
            Self::Rgba(c) => target.blend(x, y, c),
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum Error<E> {
    Binding,
    Geometry(raster::Error),
    Shader(shader::Error),
    Artwork(art::Error),
    Pixel(E),
    Sink(E),
}
/// Draw exactly the one/two contiguous diffuse slots currently bound to Packet.
/// Inputs must retain their actual slot and selected image identity. No missing
/// slot is compacted, no frame is selected by elapsed time and no tint is ignored.
/// `pixel` supplies the actual incoming pixelColor from preceding shader stages;
/// `sink` retains fragment geometry for the caller's real pass tests. Other
/// linked shader stages must still execute, including any later color changes.
/// Errors may follow partial output; the caller must discard an incomplete frame.
pub fn packet<E>(
    packet: &sampler::Packet,
    camera: sampler::Camera,
    inputs: &[Input<'_, '_>],
    globals: shader::Globals,
    state: raster::State,
    pixel: impl FnMut(&raster::Fragment) -> Result<[f64; 4], E>,
    sink: impl FnMut(&raster::Fragment, Color) -> Result<(), E>,
) -> Result<raster::Stats, Error<E>> {
    packet_impl::<false, E>(packet, camera, inputs, globals, state, pixel, sink)
}
/// Bound static/tile material path with no preceding non-white color stage.
/// Apply the actual current material Color uniform through the shader's
/// incoming pixelColor; the texture stage performs its original RGBA multiply.
/// This is not admission for additional unexecuted linked shaders/pass tests.
pub fn packet_material<E>(
    packet: &sampler::Packet,
    camera: sampler::Camera,
    inputs: &[Input<'_, '_>],
    globals: shader::Globals,
    state: raster::State,
    sink: impl FnMut(&raster::Fragment, Color) -> Result<(), E>,
) -> Result<raster::Stats, Error<E>> {
    packet_impl::<false, E>(
        packet,
        camera,
        inputs,
        globals,
        state,
        |_| Ok(packet.surface.color()),
        sink,
    )
}
/// Experimental opt-in sampler. Native measurements show a gain on certified
/// coordinates and substantial overhead at uncertain boundaries; use only with
/// workload evidence. The ordinary packet entry retains reference sampling.
pub fn packet_bounded<E>(
    packet: &sampler::Packet,
    camera: sampler::Camera,
    inputs: &[Input<'_, '_>],
    globals: shader::Globals,
    state: raster::State,
    pixel: impl FnMut(&raster::Fragment) -> Result<[f64; 4], E>,
    sink: impl FnMut(&raster::Fragment, Color) -> Result<(), E>,
) -> Result<raster::Stats, Error<E>> {
    packet_impl::<true, E>(packet, camera, inputs, globals, state, pixel, sink)
}
fn packet_impl<const BOUNDED: bool, E>(
    packet: &sampler::Packet,
    camera: sampler::Camera,
    inputs: &[Input<'_, '_>],
    globals: shader::Globals,
    state: raster::State,
    mut pixel: impl FnMut(&raster::Fragment) -> Result<[f64; 4], E>,
    mut sink: impl FnMut(&raster::Fragment, Color) -> Result<(), E>,
) -> Result<raster::Stats, Error<E>> {
    if !(1..=2).contains(&inputs.len()) {
        return Err(Error::Binding);
    }
    for i in 0..2 {
        match inputs.get(i) {
            Some(input)
                if packet.surface.diffuse(i as u8) == Some(input.mapping.tile)
                    && input.image.tile() == input.mapping.tile => {}
            None if packet.surface.diffuse(i as u8).is_none() => {}
            _ => return Err(Error::Binding),
        }
    }
    let program = shader::Program::bound(
        &inputs[0].mapping.uniforms,
        inputs.get(1).map(|input| &input.mapping.uniforms),
        globals,
    );
    let samplers = if BOUNDED {
        [
            art::bounded::Sampler::new(inputs[0].image),
            inputs
                .get(1)
                .and_then(|input| art::bounded::Sampler::new(input.image)),
        ]
    } else {
        [None, None]
    };
    let read = |index: usize, uv| {
        if !BOUNDED {
            return inputs[index].image.sample_packed(uv);
        }
        match &samplers[index] {
            Some(sampler) => sampler.sample_packed(uv),
            None => inputs[index].image.sample_packed(uv),
        }
    };
    raster::packet_spans(packet, camera, &program, state, |f| {
        let incoming = pixel(&f).map_err(Error::Pixel)?;
        let color = if inputs.len() == 1 && incoming == [1.; 4] {
            let sample = match program
                .single_texture_uv(f.varying)
                .map_err(Error::Shader)?
            {
                Some(uv) => read(0, uv).map_err(Error::Artwork)?,
                None => art::Packed::TRANSPARENT,
            };
            Color::Packed(sample)
        } else {
            let color = program
                .shade(f.varying, incoming, |i, uv| {
                    read(i, uv).map(art::Packed::rgba)
                })
                .map_err(|e| match e {
                    shader::DrawError::Program(e) => Error::Shader(e),
                    shader::DrawError::Sample(e) => Error::Artwork(e),
                })?;
            Color::Rgba(color)
        };
        sink(&f, color).map_err(Error::Sink)
    })
    .map_err(|e| match e {
        raster::DrawError::Geometry(e) => Error::Geometry(e),
        raster::DrawError::Sink(e) => e,
    })
}

/// Counters for the experimental region path, separate from native frame rate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionStats {
    pub raster: raster::Stats,
    pub region_tests: usize,
    pub certified_fragments: usize,
    pub fallback_fragments: usize,
}
/// Experimental color-only entry for ONE texture and an incoming white pixel.
/// The caller must establish that no preceding/later linked shader changes the
/// sample, and apply its actual coordinate-only stencil/pass tests in `sink`.
/// Depth Always is required: the source driver disables depth testing/writing
/// for it. Call packet() when real fragment metadata or other shader stages are
/// needed. All covered pixels, including transparent samples, reach the sink in
/// the same order as packet(); uncertain mappings use its exact reference math.
/// This entry has not yet demonstrated a physical-device frame-rate benefit.
pub fn packet_white_regions<E>(
    packet: &sampler::Packet,
    camera: sampler::Camera,
    input: Input<'_, '_>,
    globals: shader::Globals,
    state: raster::State,
    mut sink: impl FnMut(usize, usize, art::Packed) -> Result<(), E>,
) -> Result<RegionStats, Error<E>> {
    use raster::{DrawError, mapping::Plan};
    if packet.surface.color() != [1.; 4]
        || !packet.pass.depth_always
        || packet.surface.diffuse(0) != Some(input.mapping.tile)
        || packet.surface.diffuse(1).is_some()
        || input.image.tile() != input.mapping.tile
    {
        return Err(Error::Binding);
    }
    let program = shader::Program::bound(&input.mapping.uniforms, None, globals);
    let mut stats = RegionStats::default();
    stats.raster = raster::packet_triangles(packet, camera, &program, state, |triangle| {
        stats.region_tests += 1;
        let plan = Plan::new(triangle, input.image, &input.mapping.uniforms);
        let mut count = 0;
        triangle.spans(|y, range| {
            for x in range {
                let packed = match plan.as_ref().and_then(|p| p.sample(x, y)) {
                    Some(p) => {
                        stats.certified_fragments += 1;
                        p
                    }
                    None => {
                        stats.fallback_fragments += 1;
                        let f = triangle.fragment(x, y).map_err(DrawError::Geometry)?;
                        match program
                            .single_texture_uv(f.varying)
                            .map_err(|e| DrawError::Sink(Error::Shader(e)))?
                        {
                            Some(uv) => input
                                .image
                                .sample_packed(uv)
                                .map_err(|e| DrawError::Sink(Error::Artwork(e)))?,
                            None => art::Packed::TRANSPARENT,
                        }
                    }
                };
                sink(x as usize, y as usize, packed)
                    .map_err(|e| DrawError::Sink(Error::Sink(e)))?;
                count += 1;
            }
            Ok::<(), DrawError<Error<E>>>(())
        })?;
        Ok(count)
    })
    .map_err(|e| match e {
        DrawError::Geometry(e) => Error::Geometry(e),
        DrawError::Sink(e) => e,
    })?;
    Ok(stats)
}

/// Experimental direct color compositor for the unmodified white, single-tile
/// INITIAL_PASS with no material/inherited stencil operations or other linked
/// color stages. The caller owns that pipeline admission and real draw order.
/// It performs only ordinary alpha color commit: no fragment/event callback is
/// promised. Consequently exact zero-color-effect samples can be skipped.
/// Use packet() for full metadata/stencil/linked stages, or packet_white_regions()
/// when every covered fragment must reach a sink. Unsupported local pass or
/// binding state fails before writes; uncertain addresses use the reference.
/// `poll` may service audio; it must not mutate the borrowed rendering inputs.
/// As with other painters, discard the frame if an error follows partial output.
pub fn packet_blend_white_regions(
    packet: &sampler::Packet,
    camera: sampler::Camera,
    input: Input<'_, '_>,
    globals: shader::Globals,
    state: raster::State,
    target: &mut raster::Rgb565<'_>,
    mut poll: impl FnMut(),
) -> Result<RegionStats, Error<raster::Error>> {
    use raster::{DrawError, mapping::Plan};
    if packet.surface.color() != [1.; 4]
        || packet.pass != super::INITIAL_PASS
        || packet.surface.stencil.is_some()
        || packet.surface.diffuse(0) != Some(input.mapping.tile)
        || packet.surface.diffuse(1).is_some()
        || input.image.tile() != input.mapping.tile
    {
        return Err(Error::Binding);
    }
    if state.extent != target.extent() {
        return Err(Error::Geometry(raster::Error::Input));
    }
    let program = shader::Program::bound(&input.mapping.uniforms, None, globals);
    let mut stats = RegionStats::default();
    let mut since_poll = 0usize;
    stats.raster = raster::packet_triangles(packet, camera, &program, state, |triangle| {
        stats.region_tests += 1;
        let plan = Plan::new(triangle, input.image, &input.mapping.uniforms);
        let mut count = 0;
        triangle.spans(|y, range| {
            let n = (range.end - range.start) as usize;
            if let Some(plan) = &plan {
                plan.blend_row(target, y, range).map_err(|e| match e {
                    DrawError::Geometry(e) => DrawError::Geometry(e),
                    DrawError::Sink(e) => DrawError::Sink(Error::Artwork(e)),
                })?;
                stats.certified_fragments += n;
                since_poll += n;
                if since_poll >= 256 {
                    poll();
                    since_poll %= 256;
                }
            } else {
                for x in range {
                    let f = triangle.fragment(x, y).map_err(DrawError::Geometry)?;
                    let packed = match program
                        .single_texture_uv(f.varying)
                        .map_err(|e| DrawError::Sink(Error::Shader(e)))?
                    {
                        Some(uv) => input
                            .image
                            .sample_packed(uv)
                            .map_err(|e| DrawError::Sink(Error::Artwork(e)))?,
                        None => art::Packed::TRANSPARENT,
                    };
                    target
                        .blend_packed(x as usize, y as usize, packed)
                        .map_err(DrawError::Geometry)?;
                    since_poll += 1;
                    if since_poll >= 256 {
                        poll();
                        since_poll = 0;
                    }
                }
                stats.fallback_fragments += n;
            }
            count += n;
            Ok::<(), DrawError<Error<raster::Error>>>(())
        })?;
        Ok(count)
    })
    .map_err(|e| match e {
        DrawError::Geometry(e) => Error::Geometry(e),
        DrawError::Sink(e) => e,
    })?;
    Ok(stats)
}
