use crate::config::{GMM_N_RUNS, MIN_COV_DET, RANDOM_SEED};
use crate::error::AppResult;
use crate::points::{points_to_array, validate_points};
use crate::types::Point;

use linfa::prelude::*;
use linfa::DatasetBase;
use linfa_clustering::GaussianMixtureModel;
use rand_xoshiro::rand_core::SeedableRng;
use rand_xoshiro::Xoshiro256Plus;

pub fn build_gmm(points: &[Point], k: usize) -> AppResult<GaussianMixtureModel<f64>> {
    validate_points(points, "GMM training points")?;

    if k == 0 {
        return Err("GMM_K must be greater than 0".into());
    }

    if points.len() < k {
        return Err(format!(
            "Too few points for GMM: got {}, need at least k={}",
            points.len(),
            k
        )
        .into());
    }

    let data = points_to_array(points);
    let dataset = DatasetBase::from(data);

    let rng = Xoshiro256Plus::seed_from_u64(RANDOM_SEED);

    let model = GaussianMixtureModel::params(k)
        .n_runs(GMM_N_RUNS.try_into().unwrap())
        .tolerance(1e-4)
        .with_rng(rng)
        .fit(&dataset)
        .map_err(|e| format!("GMM fitting failed: {}", e))?;

    Ok(model)
}

/// Determinant of a 2x2 matrix.
fn det2(a: [[f64; 2]; 2]) -> f64 {
    a[0][0] * a[1][1] - a[0][1] * a[1][0]
}

/// Inverse of a 2x2 matrix.
/// Caller must ensure determinant is safely nonzero.
fn inv2(a: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
    let d = det2(a);

    [
        [a[1][1] / d, -a[0][1] / d],
        [-a[1][0] / d, a[0][0] / d],
    ]
}

/// Multivariate Gaussian PDF for 2D.
fn gaussian_pdf(x: &Point, mean: &Point, cov: &[[f64; 2]; 2]) -> f64 {
    let det = det2(*cov);

    if !det.is_finite() || det <= MIN_COV_DET {
        return 0.0;
    }

    let inv = inv2(*cov);

    let dx0 = x[0] - mean[0];
    let dx1 = x[1] - mean[1];

    let md =
        dx0 * (inv[0][0] * dx0 + inv[0][1] * dx1) + dx1 * (inv[1][0] * dx0 + inv[1][1] * dx1);

    if !md.is_finite() {
        return 0.0;
    }

    // Correct 2D Gaussian normalization:
    // 1 / ((2*pi) * sqrt(det))
    let norm = 1.0 / (2.0 * std::f64::consts::PI * det.sqrt());

    let value = norm * (-0.5 * md).exp();

    if value.is_finite() {
        value
    } else {
        0.0
    }
}

/// Soft GMM bag-of-words feature using posterior responsibilities.
///
/// For each point x:
/// score_i = weight_i * N(x | mean_i, cov_i)
/// gamma_i = score_i / sum_j score_j
///
/// Then v_i += gamma_i.
pub fn spbow_feature(points: &[Point], gmm: &GaussianMixtureModel<f64>) -> Vec<f64> {
    let k = gmm.means().shape()[0];

    let means = gmm.means();
    let covs = gmm.covariances();
    let weights = gmm.weights();

    let mut v = vec![0.0; k];

    for x in points {
        if !x[0].is_finite() || !x[1].is_finite() {
            continue;
        }

        let mut scores = vec![0.0; k];

        for i in 0..k {
            let mean = [means[[i, 0]], means[[i, 1]]];

            let cov = [
                [covs[[i, 0, 0]], covs[[i, 0, 1]]],
                [covs[[i, 1, 0]], covs[[i, 1, 1]]],
            ];

            scores[i] = weights[i] * gaussian_pdf(x, &mean, &cov);
        }

        let denom: f64 = scores.iter().sum();

        if denom.is_finite() && denom > 0.0 {
            for i in 0..k {
                v[i] += scores[i] / denom;
            }
        }
    }

    v
}
