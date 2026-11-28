//! Original-art texture player. Genuine textures, source geometry/timing, and explicitly
//! documented target RGB565A8/projection conversions. No game state or outcomes.
pub const MAX_ITEMS: usize = 34;
pub const STICKY_FRAMES: usize = 25;
pub const SIDE: usize = 96;
pub const LINE_WIDTH: usize = 709;
pub const LINE_HEIGHT: usize = 34;
pub const ROW_BYTES: usize = LINE_WIDTH * 3;
pub const ROW_CACHE_BYTES: usize = ROW_BYTES * 2;
use crate::body_player::decode_raw_lz4;
pub use crate::body_player::{ReadAt, SliceReader};
pub const STICKY_DICTIONARY_BYTES: usize = 13_479;
pub const STICKY_DECODED_BYTES: usize = 13_488;
pub const COMPRESSED_BYTES: usize = 10_574;
fn read<R: ReadAt>(
    reader: &mut R,
    offset: usize,
    target: &mut [u8],
) -> Result<(), Error<R::Error>> {
    let offset = u32::try_from(offset).map_err(|_| Error::Bounds)?;
    reader.read_exact_at(offset, target).map_err(Error::Read)
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Read(E),
    Header,
    Bounds,
    Buffer,
    Lz4,
    Rle,
    Kind,
}
#[derive(Clone, Copy, Default)]
struct Item {
    offset: usize,
    packed: usize,
    decoded: usize,
}
pub struct Player<'a, R: ReadAt> {
    reader: R,
    dictionary: &'a [u8],
    items: [Item; MAX_ITEMS],
    pub count: usize,
    pub width: usize,
    pub height: usize,
    pub kind: u16,
    pub fps: u16,
    pub max_compressed: usize,
    pub max_decoded: usize,
}
fn word(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn dword(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}
impl<'a, R: ReadAt> Player<'a, R> {
    /// Allows a read-only metrics view of a counting hardware reader.
    pub fn reader(&self) -> &R {
        &self.reader
    }
    pub fn open(mut reader: R, dictionary: &'a mut [u8]) -> Result<Self, Error<R::Error>> {
        let mut h = [0; 64];
        read(&mut reader, 0, &mut h)?;
        if &h[..8] != b"WAUTHFX1"
            || word(&h, 12) != 1
            || dword(&h, 8) != (reader.len() as usize)
            || dword(&h, 24) != 64
            || dword(&h, 56) != 12
        {
            return Err(Error::Header);
        }
        let (kind, width, height, fps, count) = (
            word(&h, 14),
            word(&h, 16) as usize,
            word(&h, 18) as usize,
            word(&h, 20),
            word(&h, 22) as usize,
        );
        if !matches!(
            (kind, width, height, fps, count),
            (1, 96, 96, 30, 25) | (2, 709, 1, 0, 34)
        ) {
            return Err(Error::Header);
        }
        let (doff, dbytes, maxc, maxd) =
            (dword(&h, 28), dword(&h, 32), dword(&h, 36), dword(&h, 40));
        if dbytes > 32768
            || dictionary.len() < dbytes
            || doff < 64 + count * 12
            || doff
                .checked_add(dbytes)
                .is_none_or(|end| end > (reader.len() as usize))
        {
            return Err(Error::Buffer);
        }
        read(&mut reader, doff, &mut dictionary[..dbytes])?;
        let mut items = [Item::default(); MAX_ITEMS];
        let mut bytes = [0; 12];
        for (i, item) in items[..count].iter_mut().enumerate() {
            read(&mut reader, 64 + i * 12, &mut bytes)?;
            *item = Item {
                offset: dword(&bytes, 0),
                packed: dword(&bytes, 4),
                decoded: dword(&bytes, 8),
            };
            if item.offset < doff + dbytes
                || item.packed > maxc
                || item.decoded > maxd
                || item.packed == 0
                || item.decoded == 0
                || item
                    .offset
                    .checked_add(item.packed)
                    .is_none_or(|end| end > (reader.len() as usize))
            {
                return Err(Error::Bounds);
            }
        }
        Ok(Self {
            reader,
            dictionary: &dictionary[..dbytes],
            items,
            count,
            width,
            height,
            kind,
            fps,
            max_compressed: maxc,
            max_decoded: maxd,
        })
    }
    pub fn decode<'b>(
        &mut self,
        index: usize,
        compressed: &mut [u8],
        decoded: &'b mut [u8],
    ) -> Result<Frame<'b>, Error<R::Error>> {
        let item = *self
            .items
            .get(index)
            .filter(|_| index < self.count)
            .ok_or(Error::Bounds)?;
        if compressed.len() < item.packed || decoded.len() < item.decoded {
            return Err(Error::Buffer);
        }
        read(
            &mut self.reader,
            item.offset,
            &mut compressed[..item.packed],
        )?;
        let n = decode_raw_lz4(
            &compressed[..item.packed],
            &mut decoded[..item.decoded],
            self.dictionary,
        )
        .map_err(|_| Error::Lz4)?;
        if n != item.decoded {
            return Err(Error::Lz4);
        }
        if self.kind == 1 {
            validate_rle(&decoded[..n], self.width, self.height).map_err(|_| Error::Rle)?;
        } else if n != self.width * self.height * 3 {
            return Err(Error::Rle);
        }
        Ok(Frame {
            index,
            data: &decoded[..n],
            width: self.width,
            height: self.height,
            rle: self.kind == 1,
        })
    }
    /// Exact decoded prefix length for a frame/row, useful for a caller-owned
    /// single-frame cache without retaining a self-referential Frame view.
    pub fn decoded_len(&self, index: usize) -> Option<usize> {
        self.items
            .get(index)
            .filter(|_| index < self.count)
            .map(|i| i.decoded)
    }
    /// Revalidate a caller-owned decoded cache without any flash read or LZ4
    /// decode. The caller retains the index identifying its cached bytes.
    pub fn decoded_frame<'b>(
        &self,
        index: usize,
        decoded: &'b [u8],
    ) -> Result<Frame<'b>, Error<R::Error>> {
        if Some(decoded.len()) != self.decoded_len(index) {
            return Err(Error::Bounds);
        }
        if self.kind == 1 {
            validate_rle(decoded, self.width, self.height).map_err(|_| Error::Rle)?;
        } else if decoded.len() != self.width * self.height * 3 {
            return Err(Error::Rle);
        }
        Ok(Frame {
            index,
            data: decoded,
            width: self.width,
            height: self.height,
            rle: self.kind == 1,
        })
    }
    fn line_pixel(
        &mut self,
        x: usize,
        y: usize,
        compressed: &mut [u8],
        cache: &mut RowCache<'_>,
    ) -> Result<[u32; 4], Error<R::Error>> {
        if self.kind != 2 || x >= LINE_WIDTH || y >= LINE_HEIGHT {
            return Err(Error::Kind);
        }
        let slot = if let Some(slot) = cache.keys[..cache.slots]
            .iter()
            .position(|&key| key == Some(y))
        {
            slot
        } else {
            let slot = cache.next;
            let start = slot * ROW_BYTES;
            let frame = self.decode(y, compressed, &mut cache.arena[start..start + ROW_BYTES])?;
            if frame.rle {
                return Err(Error::Kind);
            }
            cache.keys[slot] = Some(y);
            cache.next = (slot + 1) % cache.slots;
            slot
        };
        Ok(unpack(&cache.arena[slot * ROW_BYTES + x * 3..][..3]))
    }
    /// Bilinear sampling uses the same8-bit fractional weight policy as the
    /// existing numeric player. This is a target raster conversion, not GPU identity.
    pub fn sample_line(
        &mut self,
        u: f32,
        v: f32,
        compressed: &mut [u8],
        cache: &mut RowCache<'_>,
    ) -> Result<[u32; 4], Error<R::Error>> {
        if !u.is_finite() || !v.is_finite() {
            return Err(Error::Bounds);
        }
        let tx = u * LINE_WIDTH as f32 - 0.5;
        let ty = v * LINE_HEIGHT as f32 - 0.5;
        let x = floor(tx);
        let y = floor(ty);
        let fx = ((tx - x as f32) * 256.).clamp(0., 256.) as u32;
        let fy = ((ty - y as f32) * 256.).clamp(0., 256.) as u32;
        let clampx = |x: i32| x.clamp(0, LINE_WIDTH as i32 - 1) as usize;
        let clampy = |y: i32| y.clamp(0, LINE_HEIGHT as i32 - 1) as usize;
        let c = [
            self.line_pixel(clampx(x), clampy(y), compressed, cache)?,
            self.line_pixel(clampx(x + 1), clampy(y), compressed, cache)?,
            self.line_pixel(clampx(x), clampy(y + 1), compressed, cache)?,
            self.line_pixel(clampx(x + 1), clampy(y + 1), compressed, cache)?,
        ];
        let weights = [
            (256 - fx) * (256 - fy),
            fx * (256 - fy),
            (256 - fx) * fy,
            fx * fy,
        ];
        Ok(core::array::from_fn(|k| {
            (c[0][k] * weights[0]
                + c[1][k] * weights[1]
                + c[2][k] * weights[2]
                + c[3][k] * weights[3]
                + 32768)
                >> 16
        }))
    }
    /// Endpoints are canonical target symbol anchors. Derive the perpendicular
    /// in source WORLD coordinates before anisotropic target projection.
    pub fn draw_line_segment(
        &mut self,
        p0: [f32; 2],
        p1: [f32; 2],
        pose: LinePose,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        clip: Rect,
        compressed: &mut [u8],
        cache: &mut RowCache<'_>,
    ) -> Result<usize, Error<R::Error>> {
        let q = line_quad(p0, p1);
        self.draw_line_quad(q, pose, dst, stride, height, clip, compressed, cache)
    }
    /// Draw the actual caller-projected source mesh. The segment convenience
    /// wrapper above retains its frozen canonical geometry; native model-owner
    /// projection must not silently reuse the shifted symbol-renderer origin.
    pub fn draw_line_quad(
        &mut self,
        q: Quad,
        pose: LinePose,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        clip: Rect,
        compressed: &mut [u8],
        cache: &mut RowCache<'_>,
    ) -> Result<usize, Error<R::Error>> {
        if stride.checked_mul(height).is_none_or(|n| n > dst.len())
            || stride == 0
            || height == 0
            || q.origin
                .iter()
                .chain(q.x_axis.iter())
                .chain(q.y_axis.iter())
                .any(|v| !v.is_finite())
        {
            return Err(Error::Bounds);
        }
        let [a, c] = q.x_axis;
        let [b, d] = q.y_axis;
        let determinant = a * d - b * c;
        if determinant == 0. || !determinant.is_finite() {
            return Err(Error::Bounds);
        }
        let corners = [
            q.origin,
            [q.origin[0] + a, q.origin[1] + c],
            [q.origin[0] + b, q.origin[1] + d],
            [q.origin[0] + a + b, q.origin[1] + c + d],
        ];
        let left = corners
            .iter()
            .map(|p| floor(p[0]))
            .min()
            .unwrap()
            .max(clip.left)
            .max(0);
        let right = corners
            .iter()
            .map(|p| ceil(p[0]))
            .max()
            .unwrap()
            .min(clip.right)
            .min(stride as i32);
        let top = corners
            .iter()
            .map(|p| floor(p[1]))
            .min()
            .unwrap()
            .max(clip.top)
            .max(0);
        let bottom = corners
            .iter()
            .map(|p| ceil(p[1]))
            .max()
            .unwrap()
            .min(clip.bottom)
            .min(height as i32);
        let inv = 1. / determinant;
        let mut count = 0;
        for y in top..bottom {
            for x in left..right {
                let dx = x as f32 + 0.5 - q.origin[0];
                let dy = y as f32 + 0.5 - q.origin[1];
                let u = (d * dx - b * dy) * inv;
                let v = (-c * dx + a * dy) * inv;
                if u >= 0. && u < 1. && v >= 0. && v < 1. {
                    let mut rgba = self.sample_line(u, v, compressed, cache)?;
                    rgba[3] = (rgba[3] as f32 * pose.alpha(u, v) + 0.5).clamp(0., 255.) as u32;
                    if rgba[3] > 0 {
                        let at = y as usize * stride + x as usize;
                        dst[at] = over(dst[at], rgba, 255);
                        count += 1;
                    }
                }
            }
        }
        Ok(count)
    }
}
pub struct RowCache<'a> {
    arena: &'a mut [u8],
    keys: [Option<usize>; 8],
    next: usize,
    slots: usize,
}
impl<'a> RowCache<'a> {
    /// Caller arena selects2..8 retained native rows. Larger caches may reduce
    /// diagonal sampling reads; no device performance claim is made.
    pub fn new(arena: &'a mut [u8]) -> Option<Self> {
        let slots = (arena.len() / ROW_BYTES).min(8);
        (slots >= 2).then_some(Self {
            arena,
            keys: [None; 8],
            next: 0,
            slots,
        })
    }
    pub fn slots(&self) -> usize {
        self.slots
    }
}
#[derive(Clone, Copy)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
/// Frozen asset/source fixture coordinates, independent of runtime placement.
pub const SOURCE_GRID: Rect = Rect {
    left: 80,
    top: 103,
    right: 385,
    bottom: 378,
};
pub const GRID: Rect = SOURCE_GRID;
pub const RUNTIME_GRID: Rect = Rect {
    left: crate::layout::REEL_X,
    top: crate::layout::REEL_Y,
    right: crate::layout::REEL_X + crate::layout::REEL_WIDTH,
    bottom: crate::layout::REEL_Y + crate::layout::REEL_HEIGHT,
};
/// Ideal age-based phase only. Production source cadence uses
/// win_presentation::TileClock, including its loop/end/delay update behavior.
pub fn sticky_frame(elapsed_us: u64, super_turbo: bool) -> Option<usize> {
    let delay = if super_turbo { 0 } else { 100_000 };
    if elapsed_us < delay {
        None
    } else {
        Some((((elapsed_us - delay) as u128 * 30 / 1_000_000) % 25) as usize)
    }
}
pub fn sticky_origin(column: u8, row: u8) -> Option<[i32; 2]> {
    (column < 5 && row < 5).then_some([
        80 + i32::from(column) * 61 - 17,
        103 + i32::from(row) * 55 - 21,
    ])
}
/// Live game placement includes the source Reel renderer's world translation;
/// sticky_origin remains the frozen source-coordinate fixture API.
pub fn runtime_sticky_origin(column: u8, row: u8) -> Option<[i32; 2]> {
    (column < 5 && row < 5).then_some([
        crate::layout::REEL_X
            + i32::from(column) * crate::layout::REEL_PITCH_X
            + crate::layout::WIN_DX,
        crate::layout::REEL_Y
            + i32::from(row) * crate::layout::REEL_PITCH_Y
            + crate::layout::WIN_DY,
    ])
}
pub struct Frame<'a> {
    index: usize,
    data: &'a [u8],
    pub width: usize,
    pub height: usize,
    rle: bool,
}
impl Frame<'_> {
    /// Logical pack frame ordinal, retained across checked cache restoration.
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn is_sticky(&self) -> bool {
        self.rle && self.width == SIDE && self.height == SIDE
    }
    pub fn visit(&self, mut f: impl FnMut(usize, usize, &[u8])) {
        if !self.rle {
            for (y, row) in self.data.chunks_exact(self.width * 3).enumerate() {
                f(0, y, row);
            }
            return;
        }
        let mut at = 0;
        for y in 0..self.height {
            let mut x = 0;
            while x < self.width {
                let op = self.data[at];
                at += 1;
                let n = usize::from(op & 127) + 1;
                if op & 128 == 0 {
                    f(x, y, &self.data[at..at + n * 3]);
                    at += n * 3;
                }
                x += n;
            }
        }
    }
    pub fn copy_rgb565a8(&self, target: &mut [u8]) -> bool {
        if target.len() < self.width * self.height * 3 {
            return false;
        }
        target[..self.width * self.height * 3].fill(0);
        self.visit(|x, y, b| {
            target[(y * self.width + x) * 3..(y * self.width + x) * 3 + b.len()].copy_from_slice(b)
        });
        true
    }
    pub fn draw(
        &self,
        dst: &mut [u16],
        stride: usize,
        height: usize,
        origin: [i32; 2],
        clip: Rect,
        opacity: u8,
    ) -> bool {
        if stride == 0
            || height == 0
            || stride.checked_mul(height).is_none_or(|n| n > dst.len())
            || clip.right < clip.left
            || clip.bottom < clip.top
        {
            return false;
        }
        self.visit(|x, y, bytes| {
            let yy = origin[1] + y as i32;
            if yy < 0 || yy >= height as i32 || yy < clip.top || yy >= clip.bottom {
                return;
            }
            for (i, p) in bytes.chunks_exact(3).enumerate() {
                let xx = origin[0] + x as i32 + i as i32;
                if xx < 0 || xx >= stride as i32 || xx < clip.left || xx >= clip.right {
                    continue;
                }
                let at = yy as usize * stride + xx as usize;
                dst[at] = over(dst[at], unpack(p), opacity);
            }
        });
        true
    }
}
fn unpack(p: &[u8]) -> [u32; 4] {
    let c = word(p, 0);
    [
        u32::from(c >> 11) * 255 / 31,
        u32::from((c >> 5) & 63) * 255 / 63,
        u32::from(c & 31) * 255 / 31,
        u32::from(p[2]),
    ]
}
fn over(dst: u16, src: [u32; 4], opacity: u8) -> u16 {
    let a = (src[3] * u32::from(opacity) + 127) / 255;
    if a == 0 {
        return dst;
    }
    let old = [
        u32::from(dst >> 11) * 255 / 31,
        u32::from((dst >> 5) & 63) * 255 / 63,
        u32::from(dst & 31) * 255 / 31,
    ];
    let c = core::array::from_fn::<_, 3, _>(|i| (src[i] * a + old[i] * (255 - a) + 127) / 255);
    ((c[0] >> 3) as u16) << 11 | ((c[1] >> 2) as u16) << 5 | (c[2] >> 3) as u16
}
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub origin: [f32; 2],
    pub x_axis: [f32; 2],
    pub y_axis: [f32; 2],
}
pub fn line_quad(p0: [f32; 2], p1: [f32; 2]) -> Quad {
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let sx = 61. / 0.55;
    let sy = 55. / 0.5;
    let a = 709. * 0.7 / 512.;
    let b = 34. * 0.7 / 512.;
    let x_axis = [a * dx, a * dy];
    let y_axis = [b * (-dy * sx / sy), b * (dx * sy / sx)];
    Quad {
        origin: [
            (p0[0] + p1[0]) * 0.5 - (x_axis[0] + y_axis[0]) * 0.5,
            (p0[1] + p1[1]) * 0.5 - (x_axis[1] + y_axis[1]) * 0.5,
        ],
        x_axis,
        y_axis,
    }
}
#[derive(Clone, Copy)]
pub struct LinePose {
    pub progress: f32,
    pub direction: i8,
}
impl LinePose {
    /// Literal ProgressShader HXSL formula, direction y=0, smoothness1/256.
    pub fn alpha(self, u: f32, v: f32) -> f32 {
        let s = 1. / 256.;
        let edge = 1. - self.progress.clamp(0., 1.);
        let x = if self.direction < 0 { u } else { 1. - u };
        smooth(edge - s, edge + s, x) * smooth(-s, s, v)
    }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn floor(x: f32) -> i32 {
    let n = x as i32;
    if x < n as f32 { n.saturating_sub(1) } else { n }
}
fn ceil(x: f32) -> i32 {
    let n = x as i32;
    if x > n as f32 { n.saturating_add(1) } else { n }
}
fn validate_rle(bytes: &[u8], width: usize, height: usize) -> Result<(), ()> {
    let mut at = 0;
    for _ in 0..height {
        let mut x = 0;
        while x < width {
            let op = *bytes.get(at).ok_or(())?;
            at += 1;
            let n = usize::from(op & 127) + 1;
            x += n;
            if x > width {
                return Err(());
            }
            if op & 128 == 0 {
                at = at.checked_add(n * 3).ok_or(())?;
                if at > bytes.len() {
                    return Err(());
                }
            }
        }
    }
    if at == bytes.len() { Ok(()) } else { Err(()) }
}
/// Source Full mode spans all five column anchors (four textured segments),
/// independent of a winning-count3/4/5. Caller retains actual presentation/depth
/// ordering; this helper does not select a line or invent a lifetime.
pub fn payline_segments(rows: [u8; 5]) -> Option<[[[f32; 2]; 2]; 4]> {
    if rows.iter().any(|&row| row >= 5) {
        return None;
    }
    Some(core::array::from_fn(|column| {
        [
            [
                111.0 + column as f32 * 61.0,
                130.0 + f32::from(rows[column]) * 55.0,
            ],
            [
                111.0 + (column + 1) as f32 * 61.0,
                130.0 + f32::from(rows[column + 1]) * 55.0,
            ],
        ]
    }))
}
/// Legacy symbol-origin alignment helper. Original G_ line meshes attach to
/// the model owner, separately from the shifted symbol renderer. This unused
/// convenience is not an authoritative native line-camera projection.
pub fn runtime_payline_segments(rows: [u8; 5]) -> Option<[[[f32; 2]; 2]; 4]> {
    let mut segments = payline_segments(rows)?;
    let dx = (crate::layout::REEL_X - SOURCE_GRID.left) as f32;
    let dy = (crate::layout::REEL_Y - SOURCE_GRID.top) as f32;
    for segment in &mut segments {
        for point in segment {
            point[0] += dx;
            point[1] += dy;
        }
    }
    Some(segments)
}
