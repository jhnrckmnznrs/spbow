use crate::error::AppResult;
use crate::types::Point;

use rand_xoshiro::rand_core::RngCore;

pub fn persistence_weight(p: f64, a: f64, b: f64) -> f64 {
    if b <= a {
        return if p >= b { 1.0 } else { 0.0 };
    }

    if p < a {
        0.0
    } else if p < b {
        (p - a) / (b - a)
    } else {
        1.0
    }
}

pub fn persistence_quantiles(points: &[Point], q_low: f64, q_high: f64) -> AppResult<(f64, f64)> {
    if points.is_empty() {
        return Err("Cannot compute quantiles from empty point set".into());
    }

    if !(0.0..=1.0).contains(&q_low) || !(0.0..=1.0).contains(&q_high) || q_low > q_high {
        return Err(format!("Invalid quantile range: q_low={}, q_high={}", q_low, q_high).into());
    }

    let mut persistences: Vec<f64> = points.iter().map(|p| p[1]).collect();

    for (i, p) in persistences.iter().enumerate() {
        if !p.is_finite() {
            return Err(format!("Non-finite persistence at index {}: {}", i, p).into());
        }
    }

    persistences.sort_by(|a, b| a.total_cmp(b));

    let n = persistences.len();

    let low_idx = ((q_low * (n as f64 - 1.0)).round() as usize).min(n - 1);
    let high_idx = ((q_high * (n as f64 - 1.0)).round() as usize).min(n - 1);

    Ok((persistences[low_idx], persistences[high_idx]))
}

fn random_f64<R: RngCore + ?Sized>(rng: &mut R) -> f64 {
    // Convert random u64 to f64 in [0, 1).
    const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
    ((rng.next_u64() >> 11) as f64) * SCALE
}

fn shuffle_in_place<T, R: RngCore + ?Sized>(items: &mut [T], rng: &mut R) {
    if items.len() <= 1 {
        return;
    }

    for i in (1..items.len()).rev() {
        let j = (random_f64(rng) * ((i + 1) as f64)) as usize;
        items.swap(i, j);
    }
}

pub fn weighted_sample_points<R: RngCore + ?Sized>(
    points: &[Point],
    sample_size: usize,
    a: f64,
    b: f64,
    rng: &mut R,
) -> Vec<Point> {
    if points.is_empty() || sample_size == 0 {
        return Vec::new();
    }

    let target = sample_size.min(points.len());

    let mut selected = vec![false; points.len()];
    let mut selected_indices = Vec::new();

    for (i, &p) in points.iter().enumerate() {
        let persistence = p[1];
        let w = persistence_weight(persistence, a, b).clamp(0.0, 1.0);

        if random_f64(rng) < w {
            selected[i] = true;
            selected_indices.push(i);
        }
    }

    if selected_indices.len() > target {
        shuffle_in_place(&mut selected_indices, rng);
        selected_indices.truncate(target);
    }

    // Fallback: if weighted sampling gave too few points, fill uniformly
    // from the unselected points so GMM training still has enough data.
    if selected_indices.len() < target {
        let need = target - selected_indices.len();

        let mut remaining_indices: Vec<usize> = selected
            .iter()
            .enumerate()
            .filter_map(|(i, was_selected)| if !*was_selected { Some(i) } else { None })
            .collect();

        shuffle_in_place(&mut remaining_indices, rng);

        selected_indices.extend(remaining_indices.into_iter().take(need));
    }

    shuffle_in_place(&mut selected_indices, rng);

    selected_indices.into_iter().map(|i| points[i]).collect()
}
