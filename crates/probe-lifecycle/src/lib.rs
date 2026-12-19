#![forbid(unsafe_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Imported,
    Derived,
    Selected,
    Rehearsed,
    Exported,
}
pub fn advance(from: State, to: State) -> Result<State, &'static str> {
    use State::*;
    match (from, to) {
        (Imported, Derived)
        | (Derived, Selected)
        | (Selected, Rehearsed)
        | (Rehearsed, Exported) => Ok(to),
        _ => Err("non-monotonic flight lifecycle"),
    }
}
pub fn terminal(s: State) -> bool {
    matches!(s, State::Exported)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_rejected() {
        assert!(advance(State::Imported, State::Selected).is_err());
    }
}
