use crate::error::AppResult;
use crate::types::{Diagram, Point, SpacingDiagram};

use ndarray::Array2;
use rayon::prelude::*;

/// Applies voxel spacing to a single diagram.
/// Returns a pure Diagram with spacing absorbed.
pub fn apply_spacing(sample: &SpacingDiagram) -> Diagram {
    sample
        .diagram
        .iter()
        .map(|&(b, p)| (b * sample.voxel_spacing, p * sample.voxel_spacing))
        .collect()
}

/// Applies spacing to the whole dataset in parallel.
pub fn to_scaled_diagrams(dataset: &[SpacingDiagram]) -> Vec<Diagram> {
    dataset.par_iter().map(apply_spacing).collect()
}

pub fn flatten_diagrams(diagrams: &[Diagram]) -> Vec<Point> {
    diagrams
        .iter()
        .flat_map(|d| d.iter().map(|&(b, p)| [b, p]))
        .collect()
}

pub fn points_to_array(points: &[Point]) -> Array2<f64> {
    let mut arr = Array2::<f64>::zeros((points.len(), 2));

    for (i, p) in points.iter().enumerate() {
        arr[[i, 0]] = p[0];
        arr[[i, 1]] = p[1];
    }

    arr
}

pub fn validate_points(points: &[Point], label: &str) -> AppResult<()> {
    if points.is_empty() {
        return Err(format!("{} contains no points", label).into());
    }

    for (i, p) in points.iter().enumerate() {
        if !p[0].is_finite() || !p[1].is_finite() {
            return Err(format!(
                "{} contains non-finite point at index {}: {:?}",
                label, i, p
            )
            .into());
        }

        if p[1] < 0.0 {
            return Err(format!(
                "{} contains negative persistence at index {}: {:?}",
                label, i, p
            )
            .into());
        }
    }

    Ok(())
}
