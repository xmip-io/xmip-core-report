//! A requirement a node's configuration says nothing of (ADR-0072 clause 7,
//! amendment 2026-12-09): shown as a gap that says what Xmip does, and
//! whose action is what closes it today, outside Xmip, by whoever owns it;
//! never left out and never answered by guess.

use crate::finding::{Action, Finding};
use crate::quest::Installation;
use crate::regulation::Requirement;

/// What closes, today, every requirement that needs the patient a Message
/// concerns, PDL's and the EHDS's among them: the care provider's systems
/// of record name the patient, and Xmip's audit names the Messages.
pub const PATIENT_OUTSIDE: &str = "Log, in the care provider's systems of record, which name the \
                                   patient, each reading of patient data, and match Xmip's audit \
                                   to it by the Messages and Streams each record names.";

/// A requirement closed outside Xmip: always a gap, its one action saying
/// what closes it today.
#[derive(Clone, Copy, Debug)]
pub struct ClosedOutside {
    /// What it asks, in a few words.
    pub name: &'static str,
    /// Where its regulation says it.
    pub citation: &'static str,
    /// What Xmip does, as it bears on the requirement.
    pub says: &'static str,
    /// What closes the gap today, and who does it.
    pub action: &'static str,
}

impl Requirement for ClosedOutside {
    fn name(&self) -> &'static str {
        self.name
    }

    fn citation(&self) -> &'static str {
        self.citation
    }

    fn probe<'a>(&'a self, _: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(self.says, Vec::new(), vec![Action::outside(self.action)])
    }
}
