#![forbid(unsafe_code)]
use probe_contract::Probe;
pub const REVISION: &str = "200c03a47043b5d1303b631c5d7b4d29d9fe88fa";
pub fn signature(p: &Probe) -> Result<String, &'static str> {
    if p.capability.trim().is_empty() || p.minutes == 0 {
        return Err("incomplete evaluation signature");
    };
    Ok(format!(
        "{}:{}:{}:{:0.3}",
        p.id, p.capability, p.minutes, p.expected_flip
    ))
}
pub fn held_out(calibration_seed: u64, evaluation_seed: u64) -> Result<(), &'static str> {
    if calibration_seed == evaluation_seed {
        Err("calibration and evaluation must be disjoint")
    } else {
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_split_rejects() {
        assert!(held_out(12, 12).is_err())
    }
}
