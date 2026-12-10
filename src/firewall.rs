//! The Firewall & Proxy Report and its Quest (ADR-0072, amendments
//! 2026-12-08 and 2026-12-10; ADR-0079): every crossing the cluster's nodes
//! make or accept, open or blocked, by the firewall, the proxy or both, and
//! why. The owner, 2026-12-10: *A user, developer, operator just wants to
//! know what is blocked and why. Firewall or Proxy*; and, naming it,
//! *Firewall & Proxy report, please keep things short and singular*.
//!
//! A security review board asks for it before Xmip is permitted onto a
//! network (ADR-0072 clause 5). Its rows are derived, never authored: every
//! TCP port and every path a file-based Location touches, inbound and
//! outbound, as the cluster's file places them (`xfirewall::crossings`),
//! handed in by whoever composes the installation (ADR-0068). Each is tried
//! against the firewall the environment declares ([`tried`]) and judged
//! within the proxy settings, reach or accept (`xproxy::judged`), the two
//! judgments composed in one place ([`found`]), with what the nodes
//! attempted across it as they publish it (`observe::Crossing`). Each row
//! comes to a [`State`], and the rows are set out in that order, what is
//! blocked first. It answers as every opened Report does, a [`Sheet`]
//! (amendment 2026-12-09): the cluster's nodes with their tally, a row per
//! crossing, its cause what the firewall declares and what the proxy
//! settings say, and one crossing in full — the figures the nodes counted
//! behind it, and, where it goes through a proxy, what a probe through
//! that proxy met, the far end's certificate its own or an inspecting
//! proxy's. Only the crossing opened in full is probed, so the list answers
//! from what is declared and counted, never from a network.

use serde_json::Value;
use xfirewall::Crossing;

use crate::catalog::{Data, Probe, Report};
use crate::finding::Behind;
use crate::quest::{Installation, Quest};
use crate::sheet::{Line, Sheet};

mod found;
mod tried;

pub use found::{Found, State};
pub use tried::{Counted, Tried};

/// The Report's name, and its Quest's.
pub const NAME: &str = "Firewall & Proxy";

/// Why the firewall declares nothing, where no firewall is.
pub const NO_FIREWALL: &str = "no firewall is declared beside the cluster's file";

/// Why the proxy settings say nothing, where none are.
pub const NO_PROXY: &str =
    "no proxy settings are declared beside the cluster's file or in a node's [proxy]";

/// Why nothing is counted where no publication was handed in.
pub const UNCOUNTED: &str = "no publication was given, so no attempt is counted";

/// What a row is.
pub const ROW: &str = "crossing";

/// What a row's detail is called: what blocks it or lets it through.
const DETAIL: &str = "cause";

/// Its levels.
const LEVELS: &[&str] = &[
    "the cluster's nodes, with a tally of each state",
    "a row per crossing",
    "one crossing in full, probed through its proxy",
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

/// The Firewall & Proxy Quest.
#[derive(Clone, Copy, Debug, Default)]
pub struct FirewallQuest;

impl Quest for FirewallQuest {
    type Found<'a>
        = Vec<Found>
    where
        Self: 'a;

    fn name(&self) -> &'static str {
        NAME
    }

    /// Each crossing tried, counted and judged, each attempt no crossing is
    /// at, and each trusted proxy no crossing is accepted through; none
    /// where the crossings could not be told, and judged within each node's
    /// own `[proxy]` alone where the settings beside the file could not be
    /// read, which opening the Report refuses in words.
    fn probe<'a>(&self, installation: &'a dyn Installation) -> Vec<Found>
    where
        Self: 'a,
    {
        let tried = tried::tried(
            installation.crossings().unwrap_or_default(),
            installation.firewall(),
            installation.attempted(),
        );
        let crossings: Vec<Crossing> = tried.iter().map(|one| one.crossing.clone()).collect();
        let proxies = installation.proxies().ok().flatten();
        let judged = xproxy::judged(&crossings, proxies, installation.proxied());
        found::found(tried, judged)
    }
}

/// The Firewall & Proxy Report: what its Quest finds, a row a crossing.
#[derive(Clone, Copy, Debug, Default)]
pub struct FirewallReport;

impl Report for FirewallReport {
    fn name(&self) -> &'static str {
        NAME
    }

    fn covers(&self) -> &'static str {
        "Every crossing a node makes or accepts, open or blocked, by the firewall, the proxy or \
         both, and why; what Xmip attempted across it; and, through a proxy, the far end's \
         certificate, its own or an inspecting proxy's."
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
        let proxies = installation.proxies().map_err(str::to_string)?;
        let given = Given {
            firewall: installation.firewall().is_some(),
            proxy: proxies.is_some() || !installation.proxied().is_empty(),
            counted: installation.attempted().is_some(),
        };
        let found = FirewallQuest.probe(installation);
        let mut sheet = answered(given, &found);
        let named = row.and_then(|row| sheet.lines.iter().position(|line| line.name == row));
        if let Some(at) = named {
            probed(installation, &found[at], &mut sheet.lines[at]);
        }
        sheet.answered(row)
    }
}

/// What was declared and handed in beside the crossings: a firewall, proxy
/// settings and the attempts.
#[derive(Clone, Copy)]
struct Given {
    firewall: bool,
    proxy: bool,
    counted: bool,
}

/// What the Quest found, as every opened Report answers: its title, saying
/// what was not `given`, and a row per crossing, its detail its cause.
fn answered(given: Given, found: &[Found]) -> Sheet<'_> {
    let mut title = "Every crossing the cluster's nodes make or accept, open or blocked, by the \
                     firewall or the proxy, and what Xmip attempted"
        .to_string();
    for (said, why) in [
        (given.firewall, NO_FIREWALL),
        (given.proxy, NO_PROXY),
        (given.counted, UNCOUNTED),
    ] {
        if !said {
            title = format!("{title}; {why}");
        }
    }
    Sheet {
        title: title.into(),
        row: ROW,
        detail: DETAIL,
        states: &STATES,
        lines: unique(found.iter().map(line).collect()),
    }
}

/// One row: the crossing by its name, its cause, its state, and in full
/// what the firewall declares and the proxy settings say of it, and the
/// figures the nodes counted across it and when it was last attempted.
fn line(one: &Found) -> Line<'_> {
    let judged = &one.judged;
    let mut says = one.tried.as_ref().map_or_else(
        || judged.why.clone(),
        |tried| format!("{}; {}", tried.says, judged.why),
    );
    if let Some(proxy) = judged.verdict.proxy() {
        says = format!("{says}; its proxy {proxy}");
    }
    if let Some(said_by) = judged.said_by {
        says = format!("{says}; said by {}", said_by.words());
    }
    let node = &one.crossing().node;
    let mut behind = Vec::new();
    if let Some(counted) = one.counted() {
        behind.push(Behind::figure(node, "attempts", counted.attempts));
        behind.push(Behind::figure(node, "refused", counted.refused));
        if let Some(last) = counted.last() {
            says = format!("{says}; last attempted {last}");
        }
    }
    let of = one.crossing();
    Line {
        name: crossing(
            node,
            of.direction.word(),
            &of.protocol,
            &of.place.to_string(),
            &of.peer,
        )
        .into(),
        detail: one.cause().into(),
        state: one.state.words(),
        says: says.into(),
        behind,
        actions: Vec::new(),
    }
}

/// `line`, the row of `one` opened in full, with what a probe through its
/// proxy met, from where the installation is composed: the proxy reached,
/// the tunnel opened and the far end's certificate. Never around the
/// proxy, and nothing where it goes through none.
fn probed(installation: &dyn Installation, one: &Found, line: &mut Line<'_>) {
    if one.judged.through.is_none() {
        return;
    }
    let probed = installation.probed_through(&one.judged);
    line.says = format!(
        "{}; probed through its proxy, {}: {}",
        line.says,
        probed.words(),
        probed.why()
    )
    .into();
}

/// A crossing's name, as the Report names a row: the node, its direction,
/// the protocol, the port or path, and the other side, each said where it
/// is known.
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
pub fn unique(mut lines: Vec<Line<'_>>) -> Vec<Line<'_>> {
    let mut taken = std::collections::BTreeMap::<String, usize>::new();
    for line in &mut lines {
        let count = taken.entry(line.name.to_string()).or_default();
        *count += 1;
        if *count > 1 {
            line.name = format!("{} ({count})", line.name).into();
        }
    }
    lines
}

#[cfg(test)]
mod tests;
