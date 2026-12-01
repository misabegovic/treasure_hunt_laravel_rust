use serde::Serialize;

/// A route progress bar: start ━━━━ X, with a tick per clue when there are few enough.
#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub solved: usize,
    pub total: u64,
    pub pct: u64,
    pub ticks: Vec<f64>,
}

impl Progress {
    pub fn new(solved: usize, total: u64) -> Self {
        let pct = if total > 0 {
            ((solved as f64 / total as f64) * 100.0).round() as u64
        } else {
            0
        };
        let ticks = if total > 0 && total <= 12 {
            (1..total)
                .map(|i| ((i as f64 / total as f64) * 10_000.0).round() / 100.0)
                .collect()
        } else {
            Vec::new()
        };

        Self {
            solved,
            total,
            pct,
            ticks,
        }
    }
}
