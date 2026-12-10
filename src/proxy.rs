//! The Proxy Quest (ADR-0079; the owner, 2026-12-09: *Firewall reporting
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
//! verdicts, what IT is to look at first. It answers as every opened Report
//! does, a [`Sheet`] (ADR-0072, amendment 2026-12-09): the cluster's nodes
//! with a tally of each verdict, a row per crossing, named as the Firewall
//! Report names it, its detail what the probe met, and one crossing in
//! full, the proxy it crosses and who said the settings it is judged by.

use serde_json::Value;
use xproxy::{Judged, Probed, Verdict};

use crate::catalog::{Data, Probe, Report};
use crate::firewall::{ROW, crossing, unique};
use crate::quest::{Installation, Quest};
use crate::sheet::{Line, Sheet};

/// The Proxy Quest's name, and the Proxy Report's.
pub const NAME: &str = "Proxy";

/// Why a crossing is not judged where no settings are.
pub const UNDECLARED: &str =
    "no proxy settings are declared beside the cluster's file or in a node's [proxy]";

/// What a row's detail is called: what a probe through its proxy met.
const DETAIL: &str = "probed";

/// Its levels.
const LEVELS: &[&str] = &[
    "the cluster's nodes, with a tally of each verdict",
    "a row per crossing",
    "one crossing in full",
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
        let declared = installation.proxies().map_err(str::to_string)?.is_some()
            || !installation.proxied().is_empty();
        answered(declared, &ProxyQuest.probe(installation)).answered(row)
    }
}

/// What the Proxy Quest found, as every opened Report answers: its title,
/// saying whether any settings were `declared`, and a row per crossing,
/// its state its verdict and its detail what the probe met.
fn answered(declared: bool, found: &[Found]) -> Sheet {
    let mut title =
        "Every crossing the cluster's nodes make, reached or accepted within the proxy settings"
            .to_string();
    if !declared {
        title = format!("{title}; {UNDECLARED}");
    }
    Sheet {
        title,
        row: ROW,
        detail: DETAIL,
        states: &Verdict::WORDS,
        lines: unique(found.iter().map(line).collect()),
    }
}

/// One row: the crossing by its name, what the probe met, its verdict,
/// and in full why, the proxy it crosses and who said the settings.
fn line(found: &Found) -> Line {
    let Found { judged, probed } = found;
    let crossing_of = &judged.crossing;
    let mut says = format!("{}; {}", judged.why, probed.why());
    if let Some(proxy) = judged.verdict.proxy() {
        says = format!("{says}; its proxy {proxy}");
    }
    if let Some(said_by) = judged.said_by {
        says = format!("{says}; said by {}", said_by.words());
    }
    Line {
        name: crossing(
            &crossing_of.node,
            crossing_of.direction.word(),
            &crossing_of.protocol,
            &crossing_of.place.to_string(),
            &crossing_of.peer,
        ),
        detail: probed.words().to_string(),
        state: judged.verdict.words(),
        says,
        behind: Vec::new(),
        actions: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
