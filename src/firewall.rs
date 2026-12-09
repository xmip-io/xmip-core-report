//! The Firewall Quest (ADR-0072, amendment 2026-12-08; the owner,
//! 2026-12-08: *Open and closed, what are Xmip banging*): every crossing
//! the cluster's nodes make, open or closed as the firewall its environment
//! declares, and what Xmip attempted across each.
//!
//! A security review board asks for it before Xmip is permitted onto a
//! network (ADR-0072 clause 5). Its rows are derived, never authored: every
//! TCP port and every path a file-based Location touches, inbound and
//! outbound, as the cluster's file places them and its firewall opens them
//! (`configure::firewall::crossings`), handed in by whoever composes the
//! installation (ADR-0068), with what the nodes attempted across each as
//! they publish it (`observe::Crossing`): how many attempts, how many
//! refused, and the last. Each row comes to a [`State`] — refused,
//! undeclared, unused, used, closed, not declared or not counted — and the
//! rows are set out in that order, so what Xmip knocked on and was refused,
//! and what it reached with no opening naming it, come first. It reads at
//! two levels: the cluster's nodes with their tally, and a row per
//! crossing, each in full.

use serde_json::{Value, json};

use crate::answer::columns;
use crate::catalog::{Data, Probe, Report};
use crate::quest::{Installation, Quest};

mod found;

pub use found::{Counted, Found, State};

/// The Firewall Quest's name, and the Firewall Report's.
pub const NAME: &str = "Firewall";

/// Why a crossing is not declared where no firewall is.
pub const UNDECLARED: &str = "no firewall is declared beside the cluster's file";

/// Why nothing is counted where no publication was handed in.
pub const UNCOUNTED: &str = "no publication was given, so no attempt is counted";

/// Its levels: each row is already in full, so there is no third.
const LEVELS: &[&str] = &[
    "the cluster's nodes, with a tally of each state",
    "a row per crossing, in full",
];

/// The columns of a row, in order: the member, its heading, what it means.
const COLUMNS: [(&str, &str, &str); 10] = [
    ("node", "Node", "The node that opens or reaches"),
    (
        "direction",
        "Direction",
        "Inbound: the other side reaches the node. Outbound: the node reaches the other side",
    ),
    (
        "protocol",
        "Protocol",
        "What crosses: tcp, the protocol a Location's opening declares, or the scheme of the \
         address an attempt crossed to",
    ),
    (
        "place",
        "Port or path",
        "The TCP port, or the path a file-based Location touches",
    ),
    (
        "peer",
        "Other side",
        "The node or far end on the other side",
    ),
    (
        "firewall",
        "Firewall",
        "What the firewall declares of it: open, closed or not declared",
    ),
    (
        "attempts",
        "Attempts",
        "How many times Xmip attempted it; empty where its attempts are not counted",
    ),
    (
        "refused",
        "Refused",
        "How many of the attempts were refused; empty where they are not counted",
    ),
    (
        "last",
        "Last attempt",
        "When Xmip last attempted it, in UTC; empty where it never did",
    ),
    (
        "state",
        "State",
        "Refused, undeclared (attempted, no opening names it), unused (open, never attempted), \
         used, closed (shut, never attempted), not declared, or not counted",
    ),
];

/// The Firewall Quest.
#[derive(Clone, Copy, Debug, Default)]
pub struct FirewallQuest;

impl Quest for FirewallQuest {
    type Found = Vec<Found>;

    fn name(&self) -> &'static str {
        NAME
    }

    /// Each crossing declared and counted, and each attempt no crossing is
    /// at; none where the crossings could not be told, which opening the
    /// Report refuses in words.
    fn probe(&self, installation: &dyn Installation) -> Vec<Found> {
        found::found(
            installation.crossings().unwrap_or_default(),
            installation.firewall(),
            installation.attempted(),
        )
    }
}

/// The Firewall Report: what the Firewall Quest finds, a row a crossing.
#[derive(Clone, Copy, Debug, Default)]
pub struct FirewallReport;

impl Report for FirewallReport {
    fn name(&self) -> &'static str {
        NAME
    }

    fn covers(&self) -> &'static str {
        "Every TCP and UDP port, every path a file-based Location touches and every protocol \
         a node opens or reaches, inbound and outbound, open or closed, and what Xmip \
         attempted across each."
    }

    fn data(&self) -> Data<'_> {
        Data::Quest(Some(self))
    }
}

impl Probe for FirewallReport {
    fn parameter(&self) -> Option<(&str, Vec<&str>)> {
        None
    }

    fn row(&self) -> &'static str {
        "crossing"
    }

    fn levels(&self) -> &[&str] {
        LEVELS
    }

    fn open(
        &self,
        installation: &dyn Installation,
        _: Option<&str>,
        row: Option<&str>,
    ) -> Result<Value, String> {
        if let Some(row) = row {
            return Err(format!(
                "the {NAME} Report shows each crossing in full in its rows and opens none \
                 further, '{row}' included"
            ));
        }
        installation.crossings().map_err(str::to_string)?;
        Ok(answered(
            (
                installation.firewall().is_some(),
                installation.attempted().is_some(),
            ),
            &FirewallQuest.probe(installation),
        ))
    }
}

/// What the Firewall Quest found: its title, saying whether a firewall was
/// `declared` and the attempts `counted`, a tally of each state's words and
/// count, the columns, and a row per crossing.
fn answered((declared, counted): (bool, bool), found: &[Found]) -> Value {
    let mut title =
        "Every crossing the cluster's nodes make, open or closed, and what Xmip attempted"
            .to_string();
    for (said, why) in [(declared, UNDECLARED), (counted, UNCOUNTED)] {
        if !said {
            title = format!("{title}; {why}");
        }
    }
    let tally: Vec<Value> = State::ALL
        .iter()
        .map(|state| {
            let count = found.iter().filter(|one| one.state == *state).count();
            json!({ "state": state.words(), "count": count })
        })
        .collect();
    let rows: Vec<Value> = found
        .iter()
        .map(|one| {
            let counted = one.counted.as_ref();
            json!({
                "node": one.node, "direction": one.direction, "protocol": one.protocol,
                "place": one.place, "peer": one.peer, "firewall": one.declared.words(),
                "attempts": counted.map(|counted| counted.attempts),
                "refused": counted.map(|counted| counted.refused),
                "last": counted.and_then(Counted::last),
                "state": one.state.words(), "says": one.says,
            })
        })
        .collect();
    json!({ "title": title, "tally": tally, "columns": columns(&COLUMNS), "rows": rows })
}

#[cfg(test)]
mod tests;
