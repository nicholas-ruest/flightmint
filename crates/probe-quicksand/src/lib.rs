#![forbid(unsafe_code)]
pub const REVISION: &str = "2b7bb5d59973c5e95dc4f2ce26fb6f995e783d6c";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub image: String,
    pub pull: String,
    pub home: String,
    pub mounts: Vec<String>,
}
pub fn validate(e: &Envelope) -> Result<(), &'static str> {
    if !["missing", "always", "never"].contains(&e.pull.as_str()) {
        return Err("invalid pull policy");
    };
    if e.image.trim().is_empty() {
        return Err("image identity required");
    };
    if e.mounts
        .iter()
        .any(|m| m == &e.home || m.starts_with(&(e.home.clone() + "/")))
    {
        return Err("host mount overlaps managed home");
    };
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlap_rejects() {
        let e = Envelope {
            image: "sha256:x".into(),
            pull: "never".into(),
            home: "/q".into(),
            mounts: vec!["/q/cache".into()],
        };
        assert!(validate(&e).is_err())
    }
}
