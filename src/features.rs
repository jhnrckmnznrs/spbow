pub fn normalize(mut v: Vec<f64>) -> Vec<f64> {
    // Power normalization: sqrt.
    for x in &mut v {
        if !x.is_finite() || *x < 0.0 {
            *x = 0.0;
        } else {
            *x = x.sqrt();
        }
    }

    // L2 normalization.
    let norm: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();

    if norm.is_finite() && norm > 0.0 {
        for x in &mut v {
            *x /= norm;
        }
    }

    v
}
