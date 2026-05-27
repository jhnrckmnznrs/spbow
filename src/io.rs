use crate::config::{DIAGRAM_CSV_HAS_HEADERS, SPACING_CSV_HAS_HEADERS};
use crate::error::AppResult;
use crate::types::{Diagram, SpacingDiagram};

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Recursively collects all CSV files in a directory.
pub fn collect_csv_files<P: AsRef<Path>>(root: P) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_type().is_file()
                && e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map_or(false, |ext| ext.eq_ignore_ascii_case("csv"))
        })
        .map(|e| e.into_path())
        .collect();

    files.sort();
    files
}

/// Loads the dataset: scans directory for CSV diagrams, loads spacing metadata,
/// and attaches spacing to each diagram.
pub fn load_dataset<R, S>(
    root: R,
    spacing_csv: Option<S>,
    remove_h0: bool,
) -> AppResult<Vec<SpacingDiagram>>
where
    R: AsRef<Path>,
    S: AsRef<Path>,
{
    let spacing_path = spacing_csv.as_ref().map(|p| p.as_ref().to_path_buf());

    let spacing_map = match spacing_path.as_ref() {
        Some(path) => load_spacing(path)?,
        None => HashMap::new(),
    };

    let spacing_was_provided = spacing_path.is_some();
    let spacing_canonical = spacing_path.as_ref().and_then(|p| p.canonicalize().ok());

    let mut dataset = Vec::new();
    let mut missing_spacing_count = 0usize;

    let mut files = collect_csv_files(root);

    // Avoid accidentally reading spacing.csv as a persistence diagram.
    if let Some(spacing_canonical) = spacing_canonical {
        files.retain(|p| match p.canonicalize() {
            Ok(canon) => canon != spacing_canonical,
            Err(_) => true,
        });
    }

    for path in files {
        let diagram = read_diagram(&path, remove_h0)?;

        let voxel_spacing = if spacing_was_provided {
            match spacing_for_path(&path, &spacing_map) {
                Some(v) => v,
                None => {
                    missing_spacing_count += 1;
                    1.0
                }
            }
        } else {
            1.0
        };

        dataset.push(SpacingDiagram {
            path,
            diagram,
            voxel_spacing,
        });
    }

    if spacing_was_provided && missing_spacing_count > 0 {
        eprintln!(
            "Warning: {} diagram(s) had no spacing entry; defaulted voxel spacing to 1.0",
            missing_spacing_count
        );
    }

    Ok(dataset)
}

pub fn load_spacing<P: AsRef<Path>>(path: P) -> AppResult<HashMap<String, f64>> {
    let file = File::open(path.as_ref())?;

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(SPACING_CSV_HAS_HEADERS)
        .from_reader(file);

    let mut map = HashMap::new();

    for (i, result) in rdr.records().enumerate() {
        let record = result?;
        let row = i + 1;

        let filename = record
            .get(0)
            .ok_or_else(|| format!("Missing filename column in spacing CSV at row {}", row))?
            .trim()
            .to_string();

        if filename.is_empty() {
            return Err(format!("Empty filename in spacing CSV at row {}", row).into());
        }

        let voxel_spacing: f64 = record
            .get(1)
            .ok_or_else(|| format!("Missing spacing column in spacing CSV at row {}", row))?
            .trim()
            .parse()
            .map_err(|e| format!("Invalid spacing value at row {}: {}", row, e))?;

        if !voxel_spacing.is_finite() || voxel_spacing <= 0.0 {
            return Err(format!(
                "Invalid voxel spacing at row {}: {}. Expected a positive finite value.",
                row, voxel_spacing
            )
            .into());
        }

        map.insert(filename, voxel_spacing);
    }

    Ok(map)
}

/// Extracts base filename without extension.
pub fn base_name(path: &Path) -> Option<String> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
}

fn spacing_for_path(path: &Path, spacing_map: &HashMap<String, f64>) -> Option<f64> {
    let stem = base_name(path)?;
    let csv_filename = path.file_name().and_then(|s| s.to_str());

    spacing_map
        .get(&format!("{stem}.tif"))
        .copied()
        .or_else(|| spacing_map.get(&format!("{stem}.tiff")).copied())
        .or_else(|| spacing_map.get(&stem).copied())
        .or_else(|| csv_filename.and_then(|name| spacing_map.get(name).copied()))
}

pub fn read_diagram(path: &Path, remove_h0: bool) -> AppResult<Diagram> {
    let file = File::open(path)?;

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(DIAGRAM_CSV_HAS_HEADERS)
        .from_reader(file);

    let mut data = Vec::new();

    for (i, result) in rdr.records().enumerate() {
        let record = result?;
        let row = i + 1;

        let birth: f64 = record
            .get(0)
            .ok_or_else(|| format!("Missing birth value at row {} in {:?}", row, path))?
            .trim()
            .parse()
            .map_err(|e| format!("Invalid birth value at row {} in {:?}: {}", row, path, e))?;

        let death: f64 = record
            .get(1)
            .ok_or_else(|| format!("Missing death value at row {} in {:?}", row, path))?
            .trim()
            .parse()
            .map_err(|e| format!("Invalid death value at row {} in {:?}: {}", row, path, e))?;

        if !birth.is_finite() {
            return Err(format!(
                "Non-finite birth value at row {} in {:?}: {}",
                row, path, birth
            )
            .into());
        }

        if death.is_nan() || death.is_sign_negative() && death.is_infinite() {
            return Err(format!(
                "Invalid death value at row {} in {:?}: {}",
                row, path, death
            )
            .into());
        }

        if death.is_finite() && death < birth {
            return Err(format!(
                "death < birth at row {} in {:?}: birth={}, death={}",
                row, path, birth, death
            )
            .into());
        }

        if !death.is_finite() && !remove_h0 {
            return Err(format!(
                "Infinite death found at row {} in {:?}, but REMOVE_H0_INFINITE_CLASSES=false",
                row, path
            )
            .into());
        }

        data.push((birth, death));
    }

    let data = if remove_h0 {
        remove_infinite_class(&data)?
    } else {
        data
    };

    let mut diagram = Vec::with_capacity(data.len());

    for (birth, death) in data {
        let persistence = death - birth;

        if !persistence.is_finite() {
            return Err(format!(
                "Non-finite persistence in {:?}: birth={}, death={}, persistence={}",
                path, birth, death, persistence
            )
            .into());
        }

        if persistence < 0.0 {
            return Err(format!(
                "Negative persistence in {:?}: birth={}, death={}, persistence={}",
                path, birth, death, persistence
            )
            .into());
        }

        diagram.push((birth, persistence));
    }

    Ok(diagram)
}

/// Removes one infinite-class representative.
///
/// The original code selected the point with the smallest birth and, on ties,
/// largest death. This keeps the behavior unchanged.
pub fn remove_infinite_class(diagram: &[(f64, f64)]) -> AppResult<Vec<(f64, f64)>> {
    if diagram.is_empty() {
        return Err("Cannot remove H0 infinite class from an empty diagram".into());
    }

    let mut best_idx = 0usize;
    let mut best_birth = diagram[0].0;
    let mut best_death = diagram[0].1;

    for (i, &(birth, death)) in diagram.iter().enumerate() {
        if birth < best_birth || (birth == best_birth && death > best_death) {
            best_birth = birth;
            best_death = death;
            best_idx = i;
        }
    }

    Ok(diagram
        .iter()
        .enumerate()
        .filter_map(|(i, &point)| if i == best_idx { None } else { Some(point) })
        .collect())
}
