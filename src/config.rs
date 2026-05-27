// ======================================================
// CONFIG
// ======================================================

pub const ROOT_DIR: &str = "../PhD/images/pers_diag_2/original";
pub const SPACING_CSV: Option<&str> = Some("./spacing.csv");
pub const OUTPUT_CSV: &str = "grayfeatures2.csv";

pub const REMOVE_H0_INFINITE_CLASSES: bool = false;

// Set this carefully.
// If your persistence CSV files are plain numeric rows with no header,
// this must be false.
pub const DIAGRAM_CSV_HAS_HEADERS: bool = false;

// If spacing.csv has a header like filename,spacing, keep this true.
// If it has no header, set false.
pub const SPACING_CSV_HAS_HEADERS: bool = true;

pub const GMM_K: usize = 25;
pub const GMM_N_RUNS: usize = 10;
pub const GMM_MAX_POINTS: usize = 50_000;

pub const PERSISTENCE_Q_LOW: f64 = 0.05;
pub const PERSISTENCE_Q_HIGH: f64 = 0.95;

pub const RANDOM_SEED: u64 = 42;
pub const MIN_COV_DET: f64 = 1e-12;
