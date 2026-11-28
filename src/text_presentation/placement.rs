//! Original gd.start mask-area midpoint and CountupConfig position. Coordinates
//! are local to the actual model owner; camera/ancestor fitting is separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Mask,
    Geometry,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub area: [u8; 4],
    pub position: [f64; 3],
}
pub fn from_mask(mask: u32, cell_size: [f64; 2], offset: [f64; 3]) -> Result<Placement, Error> {
    if mask == 0 || mask & !((1 << 25) - 1) != 0 {
        return Err(Error::Mask);
    }
    if cell_size.iter().any(|v| !v.is_finite() || *v <= 0.) || offset.iter().any(|v| !v.is_finite())
    {
        return Err(Error::Geometry);
    }
    let mut min = [4u8; 2];
    let mut max = [0u8; 2];
    for i in 0..25 {
        if mask & (1 << i) != 0 {
            let p = [(i % 5) as u8, (i / 5) as u8];
            for k in 0..2 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
    }
    // Keep the literal Grid.position arithmetic and gd's midpoint order.
    let point = |p: [u8; 2]| {
        [
            0.5 * cell_size[0] + f64::from(p[0]) * cell_size[0] - cell_size[0] * 5. * 0.5,
            -(0.5 * cell_size[1] + f64::from(p[1]) * cell_size[1] - cell_size[1] * 5. * 0.5),
        ]
    };
    let first = point(min);
    let last = point(max);
    let position = [
        0.5 * (first[0] + last[0]) + offset[0],
        0.5 * (first[1] + last[1]) + offset[1],
        offset[2] + 0.1,
    ];
    if position.iter().any(|v| !v.is_finite()) {
        return Err(Error::Geometry);
    }
    Ok(Placement {
        area: [min[0], min[1], max[0] - min[0] + 1, max[1] - min[1] + 1],
        position,
    })
}
