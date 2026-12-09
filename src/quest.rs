//! The Quest seam (ADR-0072): what every Quest is, and what it probes.
//!
//! A Report presents existing data; a Quest probes for data to present in
//! a Report (the owner, 2026-11-07; `doc/terminology.md`, *Report and
//! Quest*). Every Quest — the Regulation Quest first, then the Firewall,
//! Proxy, Security, Resilience and Dependency Quests (ADR-0072, amendment
//! 2026-11-12; ADR-0078) — is a [`Quest`], and probes an [`Installation`] handed to
//! it (ADR-0068). A Quest reads what it probes and changes nothing: the
//! actions it offers are the operator's to apply.

use configure::{ConfiguredLocation, ProxyConfiguration, XmipConfigurationDocument};
use xcore::settings::Applies;
use xfirewall::{Crossing, Firewall};
use xproxy::{Judged, Probed, Proxies};

/// A Quest: it probes an installation and returns what it found, the data
/// a Report presents.
pub trait Quest {
    /// What it found.
    type Found;

    /// Its name, as an operator chooses it: `Regulation`.
    fn name(&self) -> &str;

    /// Probe `installation`. It reads and changes nothing.
    fn probe(&self, installation: &dyn Installation) -> Self::Found;
}

/// What a Quest probes: one node's configuration, and what the capabilities
/// that own a fact say of it. Whoever composes — the runtime, a surface, a
/// test — implements it and hands it in (ADR-0068); a Quest never reads a
/// file or looks a technology up by name.
pub trait Installation {
    /// The node's configuration, as configure reads it.
    fn configuration(&self) -> &XmipConfigurationDocument;

    /// What `location`'s technology declares of its wire, on `side`.
    fn wire(&self, location: &ConfiguredLocation, side: Applies) -> Wire;

    /// How the data domain `domain` — `runtime`, `administration` or
    /// `audit`, as [`XmipConfigurationDocument::domains`] names it — is kept
    /// at rest, as Xmip Storage reads its table.
    fn at_rest(&self, domain: &str) -> AtRest;

    /// Every crossing each node of the cluster makes, as the cluster's file
    /// places its work and its firewall opens it
    /// (`xfirewall::crossings`); none where the node was not
    /// probed over a cluster's file. Why they could not be told, where the
    /// firewall the file names could not be read or its work not placed:
    /// the Firewall Quest's alone to refuse over, so every other Quest
    /// probes the file all the same.
    fn crossings(&self) -> Result<&[Crossing], &str>;

    /// The firewall the cluster's environment declares, where it declares
    /// one (`xfirewall::named`).
    fn firewall(&self) -> Option<&Firewall>;

    /// What the nodes attempted across the firewall, as the publication
    /// handed in says (`observe::Crossing`); none where no publication was
    /// handed in, so nothing is counted.
    fn attempted(&self) -> Option<&[observe::Crossing]>;

    /// The proxy settings the cluster's environment declares beside its
    /// file, standing in for the infrastructure's own, where it declares
    /// them (`xproxy::beside`). Why they could not be read: the Proxy
    /// Quest's alone to refuse over.
    fn proxies(&self) -> Result<Option<&Proxies>, &str>;

    /// Each node's own `[proxy]`, as the cluster's file gives it or a node's
    /// own file holds it (`xproxy::configured`); a node with none is left
    /// out.
    fn proxied(&self) -> &[(String, ProxyConfiguration)];

    /// `judged` probed through the proxy its settings put it through, from
    /// where the installation is composed (`xproxy::probed`): never around
    /// the proxy, and not probed where it goes through none.
    fn probed_through(&self, judged: &Judged) -> Probed;
}

/// What a Location's technology declares of its wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    /// The technology encrypts what crosses it, as the Location is entered.
    Encrypted,
    /// The technology sends it in the clear, as the Location is entered.
    Plain,
    /// The technology declares nothing of its wire.
    Undeclared,
}

/// How a data domain's records are kept at rest (ADR-0063, amendment
/// 2026-10-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtRest {
    /// On this node's embedded Storage node: every record sealed by Xmip
    /// before its engine sees it.
    Sealed,
    /// On a database server IT runs, named by its `storage` word: its
    /// encryption at rest is IT's.
    Server(&'static str),
    /// Not on this node: the Storage nodes it lists keep it.
    StorageNodes,
}

/// Every Location of `configuration` with its side: each Receive Location,
/// then each Send Location, in the order the file gives them. The one order
/// every requirement that reads the Locations shows them in.
#[must_use]
pub fn locations(configuration: &XmipConfigurationDocument) -> Vec<(Applies, &ConfiguredLocation)> {
    configuration
        .receive_locations
        .iter()
        .map(|location| (Applies::Receive, location))
        .chain(sends(configuration))
        .collect()
}

/// Every Send Location of `configuration` with its side, in the order the
/// file gives them.
pub fn sends(
    configuration: &XmipConfigurationDocument,
) -> impl Iterator<Item = (Applies, &ConfiguredLocation)> {
    configuration
        .send_locations
        .iter()
        .map(|location| (Applies::Send, location))
}
