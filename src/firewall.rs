//! The Firewall Quest (ADR-0072, amendment 2026-12-08; the owner,
//! 2026-12-08: *Open and closed, what are Xmip banging*): every crossing
//! the cluster's nodes make, open or closed as the firewall its environment
//! declares, and what Xmip attempted across each.
//!
//! A security review board asks for it before Xmip is permitted onto a
//! network (ADR-0072 clause 5). Its rows are derived, never authored: every
//! TCP port and every path a file-based Location touches, inbound and
//! outbound, as the cluster's file places them and its firewall opens them
//! (`xfirewall::crossings`), handed in by whoever composes the
//! installation (ADR-0068), with what the nodes attempted across each as
//! they publish it (`observe::Crossing`): how many attempts, how many
//! refused, and the last. Each row comes to a [`State`] — refused,
//! undeclared, unused, used, closed, not declared or not counted — and the
//! rows are set out in that order, so what Xmip knocked on and was refused,
//! and what it reached with no opening naming it, come first. It answers as
//! every opened Report does, a [`Sheet`] (amendment 2026-12-09): the
//! cluster's nodes with their tally, a row per crossing, its detail what
//! the firewall declares of it, and one crossing in full, the figures the
//! nodes counted behind it.

use serde_json::Value;

use crate::catalog::{Data, Probe, Report};
use crate::finding::Behind;
use crate::quest::{Installation, Quest};
use crate::sheet::{Line, Sheet};

mod found;

pub use found::{Counted, Found, State};

/// The Firewall Quest's name, and the Firewall Report's.
pub const NAME: &str = "Firewall";

/// Why a crossing is not declared where no firewall is.
pub const UNDECLARED: &str = "no firewall is declared beside the cluster's file";

/// Why nothing is counted where no publication was handed in.
pub const UNCOUNTED: &str = "no publication was given, so no attempt is counted";

/// What a row of the Firewall Report, and of the Proxy Report beside it,
/// is.
pub const ROW: &str = "crossing";

/// What a row's detail is called: what the firewall declares of it.
const DETAIL: &str = "firewall";

/// Its levels.
const LEVELS: &[&str] = &[
    "the cluster's nodes, with a tally of each state",
    "a row per crossing",
    "one crossing in full",
];

/// Every state's words, in the order a tally counts them.
const STATES: [&str; State::ALL.len()] = {
    let mut words = [""; State::ALL.len()];
    let mut at = 0;
    while at < words.len() {
        words[at] = State::ALL[at].words();
        at += 1;
    }
    words
};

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
        ROW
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
        installation.crossings().map_err(str::to_string)?;
        answered(
            (
                installation.firewall().is_some(),
                installation.attempted().is_some(),
            ),
            &FirewallQuest.probe(installation),
        )
        .answered(row)
    }
}

/// What the Firewall Quest found, as every opened Report answers: its
/// title, saying whether a firewall was `declared` and the attempts
/// `counted`, and a row per crossing, its detail what the firewall
/// declares of it.
fn answered((declared, counted): (bool, bool), found: &[Found]) -> Sheet {
    let mut title =
        "Every crossing the cluster's nodes make, open or closed, and what Xmip attempted"
            .to_string();
    for (said, why) in [(declared, UNDECLARED), (counted, UNCOUNTED)] {
        if !said {
            title = format!("{title}; {why}");
        }
    }
    Sheet {
        title,
        row: ROW,
        detail: DETAIL,
        states: &STATES,
        lines: unique(found.iter().map(line).collect()),
    }
}

/// One row: the crossing by its name, what the firewall declares of it,
/// its state, and in full the figures the nodes counted across it and
/// when it was last attempted.
fn line(one: &Found) -> Line {
    let mut says = one.says.clone();
    let mut behind = Vec::new();
    if let Some(counted) = one.counted {
        behind.push(Behind::figure(&one.node, "attempts", counted.attempts));
        behind.push(Behind::figure(&one.node, "refused", counted.refused));
        if let Some(last) = counted.last() {
            says = format!("{says}; last attempted {last}");
        }
    }
    Line {
        name: crossing(&one.node, one.direction, &one.protocol, &one.place, &one.peer),
        detail: one.declared.words().to_string(),
        state: one.state.words(),
        says,
        behind,
        actions: Vec::new(),
    }
}

/// A crossing's name, as the Firewall and the Proxy Reports name a row:
/// the node, its direction, the protocol, the port or path, and the other
/// side, each said where it is known.
#[must_use]
pub fn crossing(node: &str, direction: &str, protocol: &str, place: &str, peer: &str) -> String {
    [node, direction, protocol, place, peer]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// `lines` with every name unique, as a row is opened by its name: a name
/// taken before is said again with its count, `(2)`.
#[must_use]
pub fn unique(mut lines: Vec<Line>) -> Vec<Line> {
    let mut taken = std::collections::BTreeMap::<String, usize>::new();
    for line in &mut lines {
        let count = taken.entry(line.name.clone()).or_default();
        *count += 1;
        if *count > 1 {
            line.name = format!("{} ({count})", line.name);
        }
    }
    lines
}

#[cfg(test)]
mod tests;
