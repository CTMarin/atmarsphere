#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObservationTime {
    pub timestamp: i64,
    pub lmst_sol: u32,
    pub ltst_sol: u32,
    pub lmst_seconds: f64,
    pub ltst_seconds: f64,
}
