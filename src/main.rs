use rand_xoshiro::Xoshiro256Plus;
use rand_xoshiro::rand_core::SeedableRng;

use spbow::config::{
    GMM_K, GMM_MAX_POINTS, OUTPUT_CSV, PERSISTENCE_Q_HIGH, PERSISTENCE_Q_LOW, RANDOM_SEED,
    REMOVE_H0_INFINITE_CLASSES, ROOT_DIR, SPACING_CSV,
};
use spbow::error::AppResult;
use spbow::features::normalize;
use spbow::io::load_dataset;
use spbow::model::{build_gmm, spbow_feature};
use spbow::points::{flatten_diagrams, to_scaled_diagrams, validate_points};
use spbow::sampling::{persistence_quantiles, weighted_sample_points};
use spbow::types::Point;

fn main() -> AppResult<()> {
    println!("Loading diagrams from: {}", ROOT_DIR);

    let dataset = load_dataset(ROOT_DIR, SPACING_CSV, REMOVE_H0_INFINITE_CLASSES)?;

    if dataset.is_empty() {
        return Err(format!("No CSV diagrams found in {}", ROOT_DIR).into());
    }

    println!("Loaded {} diagrams", dataset.len());

    let scaled_diagrams = to_scaled_diagrams(&dataset);
    println!("Applied voxel spacing");

    let all_points = flatten_diagrams(&scaled_diagrams);

    println!("Total points = {}", all_points.len());

    validate_points(&all_points, "All persistence points")?;

    if all_points.len() < GMM_K {
        return Err(format!(
            "Too few total points for GMM: got {}, need at least GMM_K={}",
            all_points.len(),
            GMM_K
        )
        .into());
    }

    let (a, b) = persistence_quantiles(&all_points, PERSISTENCE_Q_LOW, PERSISTENCE_Q_HIGH)?;

    println!(
        "Persistence quantiles: q_low={} => {}, q_high={} => {}",
        PERSISTENCE_Q_LOW, a, PERSISTENCE_Q_HIGH, b
    );

    let mut rng = Xoshiro256Plus::seed_from_u64(RANDOM_SEED);

    let sampled_points = weighted_sample_points(&all_points, GMM_MAX_POINTS, a, b, &mut rng);

    println!("Sampled {} points for GMM", sampled_points.len());

    validate_points(&sampled_points, "Sampled GMM points")?;

    if sampled_points.len() < GMM_K {
        return Err(format!(
            "Too few sampled points for GMM: got {}, need at least GMM_K={}",
            sampled_points.len(),
            GMM_K
        )
        .into());
    }

    let gmm = build_gmm(&sampled_points, GMM_K)?;
    let k = gmm.means().shape()[0];

    println!("GMM trained with k = {}", k);

    let mut wtr = csv::Writer::from_path(OUTPUT_CSV)?;

    let header: Vec<String> = std::iter::once("filename".to_string())
        .chain((0..k).map(|i| format!("f{}", i)))
        .collect();

    wtr.write_record(&header)?;

    for (sample, diagram) in dataset.iter().zip(&scaled_diagrams) {
        let points: Vec<Point> = diagram.iter().map(|&(b, p)| [b, p]).collect();

        let features = spbow_feature(&points, &gmm);
        let features = normalize(features);

        let filename = sample
            .path
            .file_name()
            .ok_or_else(|| format!("Invalid filename for path {:?}", sample.path))?
            .to_string_lossy()
            .to_string();

        let mut row = Vec::with_capacity(k + 1);
        row.push(filename);

        row.extend(features.iter().map(|v| v.to_string()));

        wtr.write_record(&row)?;
    }

    wtr.flush()?;

    println!("Saved {}", OUTPUT_CSV);

    Ok(())
}
