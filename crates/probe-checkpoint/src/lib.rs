#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
pub const REVISION: &str = "bbf365f7d7f40d04fefa815d42f01cb44efa0e29";
pub fn checkpoint(release: &str, manifest: &str) -> Result<String, &'static str> {
    if release.trim().is_empty() || manifest.len() < 8 {
        return Err("checkpoint requires release and manifest");
    };
    let mut h = Sha256::new();
    h.update(b"open-claude-code:checkpoint:v1");
    h.update(release);
    h.update(manifest);
    Ok(format!("{:x}", h.finalize()))
}
pub fn matches(receipt: &str, recomputed: &str) -> bool {
    receipt.len() == 64 && receipt == recomputed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_manifest_rejects() {
        assert!(checkpoint("r", "tiny").is_err())
    }
}
