//! The Firewall Quest (ADR-0072, amendment 2026-12-08): every crossing a
//! node makes, each tried as the firewall its environment declares meets
//! it.
//!
//! A security review board asks for it before Xmip is permitted onto a
//! network (ADR-0072 clause 5). Its rows are derived, never authored: every
//! TCP port and every path a file-based Location touches, inbound and
//! outbound, as the cluster's file places them and its firewall opens them
//! (`configure::firewall::crossings`), handed in by whoever composes the
//! installation (ADR-0068). The Quest tries each, a far end's crossing from
//! every far end on its side, so the one its opening names is let through
//! and every other is refused (`configure::firewall::Firewall::tried`, the
//! one check the System Tests enforce as local processes too). It reads at
//! two levels: the node with its tally, and a row per crossing, each in
//! full. Where no firewall is declared, nothing is tried.

use configure::firewall::{Crossing, Tried};
use serde_json::{Value, json};

use crate::answer::columns;
use crate::catalog::{Data, Probe, Report};
use crate::quest::{Installation, Quest};

/// The Firewall Quest's name, and the Firewall Report's.
pub const NAME: &str = "Firewall";

/// What an untried crossing says where no firewall is declared.
pub const UNDECLARED: &str =
    "no firewall is declared beside the cluster's file, so nothing was tried";

/// Its levels: each row is already in full, so there is no third.
const LEVELS: &[&str] = &[
    "the node, with a tally of what trying each crossing found",
    "a row per crossing, in full",
];

/// The columns of a row, in order: the member, its heading, what it means.
const COLUMNS: [(&str, &str, &str); 6] = [
    ("node", "Node", "The node that opens or reaches"),
    (
        "direction",
        "Direction",
        "Inbound: the peer reaches the node. Outbound: the node reaches the peer",
    ),
    (
        "protocol",
        "Protocol",
        "What crosses: tcp, or the protocol a Location's opening declares",
    ),
    (
        "place",
        "Port or path",
        "The TCP port, or the path a file-based Location touches",
    ),
    ("peer", "Peer", "The node or far end on the other side"),
    (
        "state",
        "Result",
        "What trying it found: open, reachable, refused or not tried",
    ),
];

/// One crossing tried: what it is, what trying it found, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub crossing: Crossing,
    pub tried: Tried,
    pub says: String,
}

/// The Firewall Quest.
#[derive(Clone, Copy, Debug, Default)]
pub struct FirewallQuest;

impl Quest for FirewallQuest {
    type Found = Vec<Found>;

    fn name(&self) -> &'static str {
        NAME
    }

    /// Each crossing tried; none where they could not be told, which
    /// opening the Report refuses in words.
    fn probe(&self, installation: &dyn Installation) -> Vec<Found> {
        installation
            .crossings()
            .unwrap_or_default()
            .iter()
            .map(|crossing| {
                let (tried, says) = installation.firewall().map_or_else(
                    || (Tried::NotTried, UNDECLARED.to_string()),
                    |firewall| firewall.tried(crossing),
                );
                Found {
                    crossing: crossing.clone(),
                    tried,
                    says,
                }
            })
            .collect()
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
         a node opens or reaches, inbound and outbound."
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
        let node = &installation.configuration().service.node_name;
        Ok(answered(
            node,
            installation.firewall().is_some(),
            &FirewallQuest.probe(installation),
        ))
    }
}

/// What the Firewall Quest found of `node`: its title, a tally of each
/// result's words and count, the columns, and a row per crossing.
fn answered(node: &str, declared: bool, found: &[Found]) -> Value {
    let title = if declared {
        format!("Every crossing {node} makes, tried against the firewall its environment declares")
    } else {
        format!("Every crossing {node} makes; {UNDECLARED}")
    };
    let tally: Vec<Value> = Tried::ALL
        .iter()
        .map(|tried| {
            let count = found.iter().filter(|one| one.tried == *tried).count();
            json!({ "state": tried.words(), "count": count })
        })
        .collect();
    let rows: Vec<Value> = found
        .iter()
        .map(|one| {
            let crossing = &one.crossing;
            json!({
                "node": crossing.node, "direction": crossing.direction.word(),
                "protocol": crossing.protocol, "place": crossing.place.to_string(),
                "peer": crossing.peer, "state": one.tried.words(), "says": one.says,
            })
        })
        .collect();
    json!({ "title": title, "tally": tally, "columns": columns(&COLUMNS), "rows": rows })
}

#[cfg(test)]
mod tests;
