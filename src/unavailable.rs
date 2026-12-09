//! A requirement Xmip cannot support yet (ADR-0072 clause 7): shown as a
//! gap whose action says it is not yet available in Xmip, never left out
//! and never answered by guess.

use crate::finding::{Action, Finding};
use crate::quest::Installation;
use crate::regulation::Requirement;

/// A requirement Xmip cannot support yet: always a gap, its one action
/// saying so.
pub struct Unavailable {
    /// What it asks, in a few words.
    pub name: &'static str,
    /// Where its regulation says it.
    pub citation: &'static str,
    /// What Xmip cannot do yet.
    pub says: &'static str,
    /// What is not yet available in Xmip, ending in those words.
    pub action: &'static str,
}

impl Requirement for Unavailable {
    fn name(&self) -> &'static str {
        self.name
    }

    fn citation(&self) -> &'static str {
        self.citation
    }

    fn probe(&self, _: &dyn Installation) -> Finding {
        Finding::gap(self.says, Vec::new(), vec![Action::not_yet(self.action)])
    }
}
