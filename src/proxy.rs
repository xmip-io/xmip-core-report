//! The Proxy Quest (ADR-0078; the owner, 2026-12-09: *Firewall reporting
//! is crucial. Another report adjacent to firewall is Proxy*; *Xmip may
//! reach, but firewall and proxy settings make the rules for reach of
//! Xmip*; *Reach or accept*): every crossing the cluster's nodes make,
//! judged within the proxy settings, and each one through a proxy probed
//! through it.
//!
//! Beside the Firewall Quest, and over the same crossings
//! (`xfirewall::crossings`): each outbound crossing reached through a
//! proxy, blocked by it, bypassing it, not through the proxy the
//! infrastructure puts it through, or reached directly; each inbound one
//! accepted through a trusted proxy, from an untrusted one, or directly;
//! and each trusted proxy no crossing is accepted through. The settings are
//! the infrastructure's — the stand-in the environment declares beside the
//! cluster's file (`xproxy::beside`) — and each node's own `[proxy]` where
//! IT named one (`xproxy::configured`), judged once (`xproxy::judged`) and
//! handed in by whoever composes the installation (ADR-0068). Each crossing
//! through a proxy is probed through it from there: the proxy reached, the
//! tunnel opened, and the far end's certificate its own or, behind an
//! inspecting proxy, another's. The rows are set out in the order of their
//! verdicts, what IT is to look at first, and read at two levels: the
//! cluster's nodes with their tally, and a row per crossing, each in full.

use serde_json::{Value, json};
use xproxy::{Judged, Probed, Verdict};

use crate::answer::columns;
use crate::catalog::{Data, Probe, Report};
use crate::quest::{Installation, Quest};

/// The Proxy Quest's name, and the Proxy Report's.
pub const NAME: &str = "Proxy";

/// Why a crossing is not judged where no settings are.
pub const UNDECLARED: &str =
    "no proxy settings are declared beside the cluster's file or in a node's [proxy]";

/// Its levels: each row is already in full, so there is no third.
const LEVELS: &[&str] = &[
    "the cluster's nodes, with a tally of each verdict and each probe",
    "a row per crossing, in full",
];

/// The columns of a row, in order: the member, its heading, what it means.
const COLUMNS: [(&str, &str, &str); 9] = [
    ("node", "Node", "The node that reaches or accepts"),
    (
        "direction",
        "Direction",
        "Outbound: the node reaches the other side. Inbound: the node accepts the other side",
    ),
    (
        "protocol",
        "Protocol",
        "What crosses: tcp, the protocol a Location's opening declares, or how a trusted \
         proxy tells whom a connection is for",
    ),
    (
        "place",
        "Port or path",
        "The TCP port, the path a file-based Location touches, or the addresses a trusted proxy \
         connects from",
    ),
    (
        "peer",
        "Other side",
        "The node or far end on the other side, or the trusted proxy's name",
    ),
    (
        "proxy",
        "Proxy",
        "The proxy it crosses, or the trusted proxy the row is; empty where none",
    ),
    (
        "said_by",
        "Said by",
        "Who said the settings it is judged by: the node's configuration, where IT named a \
         proxy there, or the infrastructure's settings",
    ),
    (
        "verdict",
        "Verdict",
        "Blocked, not through its proxy, accepted from an untrusted proxy, trusted unused, \
         bypassing, reached through, accepted through, reached directly, accepted directly, \
         inside the cluster, or not declared",
    ),
    (
        "probed",
        "Probed",
        "What a probe through the proxy met: the tunnel opened and the far end's certificate \
         its own or another's, as an inspecting proxy's is, the tunnel refused, the proxy \
         unreachable, or not probed",
    ),
];

/// One row: a crossing judged within the proxy settings, and what a probe
/// through its proxy met.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub judged: Judged,
    pub probed: Probed,
}

/// The Proxy Quest.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProxyQuest;

impl Quest for ProxyQuest {
    type Found = Vec<Found>;

    fn name(&self) -> &'static str {
        NAME
    }

    /// Each crossing judged and probed, and each trusted proxy no crossing
    /// is accepted through, in the order of their verdicts; none where the
    /// crossings could not be told, which the Report refuses in words, and
    /// judged within each node's own `[proxy]` alone where the settings
    /// beside the file could not be read.
    fn probe(&self, installation: &dyn Installation) -> Vec<Found> {
        let crossings = installation.crossings().unwrap_or_default();
        let proxies = installation.proxies().ok().flatten();
        let mut found: Vec<Found> = xproxy::judged(crossings, proxies, installation.proxied())
            .into_iter()
            .map(|judged| Found {
                probed: installation.probed_through(&judged),
                judged,
            })
            .collect();
        found.sort_by_key(|one| one.judged.verdict.rank());
        found
    }
}

/// The Proxy Report: what the Proxy Quest finds, a row a crossing.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProxyReport;

impl Report for ProxyReport {
    fn name(&self) -> &'static str {
        NAME
    }

    fn covers(&self) -> &'static str {
        "Every crossing the cluster's nodes make, reached or accepted within the proxy \
         settings: through a proxy, blocked, bypassing it or directly; and each probed through \
         its proxy, the far end's certificate its own or an inspecting proxy's."
    }

    fn data(&self) -> Data<'_> {
        Data::Quest(Some(self))
    }
}

impl Probe for ProxyReport {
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
        let declared = installation.proxies().map_err(str::to_string)?.is_some()
            || !installation.proxied().is_empty();
        Ok(answered(declared, &ProxyQuest.probe(installation)))
    }
}

/// What the Proxy Quest found: its title, saying whether any settings were
/// `declared`, a tally of each verdict's words and count, then each probe's,
/// the columns, and a row per crossing.
fn answered(declared: bool, found: &[Found]) -> Value {
    let mut title =
        "Every crossing the cluster's nodes make, reached or accepted within the proxy settings"
            .to_string();
    if !declared {
        title = format!("{title}; {UNDECLARED}");
    }
    let verdicts = Verdict::WORDS.iter().map(|words| {
        let count = found
            .iter()
            .filter(|one| one.judged.verdict.words() == *words)
            .count();
        json!({ "state": words, "count": count })
    });
    let probes = Probed::WORDS.iter().map(|words| {
        let count = found
            .iter()
            .filter(|one| one.probed.words() == *words)
            .count();
        json!({ "state": words, "count": count })
    });
    let tally: Vec<Value> = verdicts.chain(probes).collect();
    let rows: Vec<Value> = found.iter().map(row).collect();
    json!({ "title": title, "tally": tally, "columns": columns(&COLUMNS), "rows": rows })
}

/// One row as the answer says it.
fn row(found: &Found) -> Value {
    let Found { judged, probed } = found;
    let crossing = &judged.crossing;
    json!({
        "node": crossing.node, "direction": crossing.direction.word(),
        "protocol": crossing.protocol, "place": crossing.place.to_string(),
        "peer": crossing.peer, "proxy": judged.verdict.proxy(),
        "said_by": judged.said_by.map(|source| source.words()), "verdict": judged.verdict.words(),
        "probed": probed.words(), "says": format!("{}; {}", judged.why, probed.why()),
    })
}

#[cfg(test)]
mod tests;
