#![forbid(unsafe_code)]
use probe_contract::ReleasePacket;
pub fn parse_bounded(input: &str) -> Result<ReleasePacket, String> {
    if input.len() > 128_000 {
        return Err("packet exceeds 128KB".into());
    }
    let packet: ReleasePacket =
        serde_json::from_str(input).map_err(|e| format!("invalid packet: {e}"))?;
    packet.validate().map_err(|e| e.to_string())?;
    Ok(packet)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown() {
        assert!(parse_bounded(r#"{"release_id":"x","budget_minutes":30,"ship_threshold":0.8,"capabilities":[],"failures":[],"raw":"secret"}"#).is_err());
    }
}
