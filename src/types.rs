use std::path::PathBuf;

pub type Diagram = Vec<(f64, f64)>; // (birth, persistence)
pub type Point = [f64; 2];

/// A persistence diagram together with its source path and voxel spacing metadata.
#[derive(Clone)]
pub struct SpacingDiagram {
    pub path: PathBuf,
    pub diagram: Diagram,
    pub voxel_spacing: f64,
}
