//! The Quest seam (ADR-0072): what every Quest is, and what it probes.
//!
//! A Report presents existing data; a Quest probes for data to present in
//! a Report (the owner, 2026-11-07; `doc/terminology.md`, *Report and
//! Quest*). Every Quest — the Regulation Quest first, then the Firewall &
//! Proxy, Security, Resilience and Dependency Quests (ADR-0072, amendments
//! 2026-11-12 and 2026-12-10) — is a [`Quest`], and probes an [`Installation`]
//! handed to it (ADR-0068). A Quest reads what it probes and changes
//! nothing: the actions it offers are the operator's to apply.

use configure::{
    ApplicationSection, Bound, ConfiguredLocation, ProxyConfiguration, XmipConfigurationDocument,
};
use provision::renewal::Standing;
use xcore::settings::Applies;
use xcore::{Mechanism, Mechanisms};
use xfirewall::{Crossing, Firewall};
use xproxy::{Judged, Probed, Proxies};

use observe::Publication;

/// A Quest: it probes an installation and returns what it found, the data
/// a Report presents.
pub trait Quest {
    /// What it found, borrowing what it read from the installation it
    /// probed, for as long as `'a`.
    type Found<'a>
    where
        Self: 'a;

    /// Its name, as an operator chooses it: `Regulation`.
    fn name(&self) -> &str;

    /// Probe `installation`. It reads and changes nothing.
    fn probe<'a>(&self, installation: &'a dyn Installation) -> Self::Found<'a>
    where
        Self: 'a;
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

    /// Each certificate the node presents, as whoever composes read it where
    /// the configuration names it, at the moment it composed (ADR-0034;
    /// ADR-0072, amendment 2026-12-09): `[operate]`'s, `[provision.receive]`'s
    /// and `[storage]`'s. None where whoever composes reads no file.
    fn certificates(&self) -> Vec<HeldCertificate> {
        Vec::new()
    }

    /// What the running node publishes of itself now, as its local
    /// endpoint answers whoever composes (ADR-0072, amendment 2026-12-09):
    /// what the Throughput and latency and the Capacity Reports read.
    ///
    /// # Errors
    /// Where none is read — the node is not running here, or does not
    /// answer whoever composes — saying why.
    fn publication(&self) -> Result<Publication, String> {
        Err(format!(
            "what node {} publishes is read from it running, and nothing here reads it",
            self.configuration().service.node_name
        ))
    }

    /// Every crossing each node of the cluster makes, as the cluster's file
    /// places its work and its firewall opens it
    /// (`xfirewall::crossings`); none where the node was not
    /// probed over a cluster's file. Why they could not be told, where the
    /// firewall the file names could not be read or its work not placed:
    /// the Permission, Firewall & Proxy Quest's alone to refuse over, so every other
    /// Quest probes the file all the same.
    ///
    /// # Errors
    /// Where the crossings could not be told, saying why.
    fn crossings(&self) -> Result<&[Crossing], &str> {
        Ok(&[])
    }

    /// The firewall the cluster's environment declares, where it declares
    /// one (`xfirewall::named`).
    fn firewall(&self) -> Option<&Firewall> {
        None
    }

    /// Inventory from the selected cluster only. Never fall back to a
    /// same-named local node from another environment.
    fn deployments(&self) -> &[observe::publication::Deployment] {
        &[]
    }

    /// What the nodes attempted across the firewall, as the publication
    /// handed in says (`observe::Crossing`); none where no publication was
    /// handed in, so nothing is counted.
    fn attempted(&self) -> Option<&[observe::Crossing]> {
        None
    }

    /// The proxy settings the cluster's environment declares beside its
    /// file, standing in for the infrastructure's own, where it declares
    /// them (`xproxy::beside`). Why they could not be read: the Firewall &
    /// Proxy Quest's alone to refuse over.
    ///
    /// # Errors
    /// Where the settings beside the file could not be read, saying why.
    fn proxies(&self) -> Result<Option<&Proxies>, &str> {
        Ok(None)
    }

    /// Each node's own `[proxy]`, as the cluster's file gives it or a node's
    /// own file holds it (`xproxy::configured`); a node with none is left
    /// out.
    fn proxied(&self) -> &[(String, ProxyConfiguration)] {
        &[]
    }

    /// `judged` probed through the proxy its settings put it through, from
    /// where the installation is composed (`xproxy::probed`), asked for the
    /// one crossing opened in full: never around the proxy, and not probed
    /// where it goes through none, or where whoever composes probes
    /// nothing.
    fn probed_through(&self, _judged: &Judged) -> Probed {
        Probed::NotProbed("nothing here probes through a proxy".to_string())
    }

    /// The cluster's file the node's configuration was sliced from, where
    /// it was read from one: what the Resilience, Security and Dependency
    /// Quests read whole (ADR-0072, amendment 2026-12-09). None where a
    /// node's own document was handed in.
    fn cluster(&self) -> Option<&str> {
        None
    }

    /// The mechanisms the program composing it links, which a Location's
    /// `accept.mechanism` and a Party's identities name (ADR-0068): none
    /// where it hands in none, so every word names no mechanism.
    fn mechanisms(&self) -> &dyn Mechanisms {
        &NO_MECHANISM
    }
}

/// A certificate a node presents, as whoever composes the installation
/// read it at the moment it composed (ADR-0068).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldCertificate {
    /// What the node presents it for, the word its health is published
    /// under: `operate`, `receive`, `storage`.
    pub presented_for: String,
    /// The setting naming it: `operate.certificate`.
    pub setting: String,
    /// Where it was read: the setting's path, resolved.
    pub path: String,
    /// What it says, or why it did not read, in words.
    pub read: Result<ReadCertificate, String>,
}

/// What a certificate file's leaf says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadCertificate {
    /// Its subject's common name; empty where it has none.
    pub subject: String,
    /// Its serial, in hexadecimal.
    pub serial: String,
    /// Its standing at the moment it was read.
    pub standing: Standing,
}

/// What the node `configuration` binds: the Applications it binds, read
/// from the sections it holds, bound as a node starting binds them
/// (`configure::bind`) — the Receive and Send Locations they put on it, and
/// the Send Ports and Groups those are reached through.
///
/// # Errors
/// Where what it binds does not read, in the words a node starting by it is
/// refused in.
pub fn bound(configuration: &XmipConfigurationDocument) -> Result<Bound, String> {
    let applications = configuration
        .xmip_applications
        .iter()
        .map(ApplicationSection::application)
        .collect::<Result<Vec<_>, String>>()?;
    configure::bind(configuration, &applications).map_err(|problems| {
        format!(
            "what node {} binds does not read: {}",
            configuration.service.node_name,
            problems.join("; ")
        )
    })
}

/// The mechanisms an installation handing in none links.
static NO_MECHANISM: Vec<Mechanism> = Vec::new();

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
pub fn locations<'a>(
    configuration: &'a XmipConfigurationDocument,
    bound: &'a Bound,
) -> Vec<(Applies, &'a ConfiguredLocation)> {
    configuration
        .receive_locations
        .iter()
        .chain(&bound.receive_locations)
        .map(|location| (Applies::Receive, location))
        .chain(sends(configuration, bound))
        .collect()
}

/// Every Send Location of `configuration` with its side, in the order the
/// file gives them.
pub fn sends<'a>(
    configuration: &'a XmipConfigurationDocument,
    bound: &'a Bound,
) -> impl Iterator<Item = (Applies, &'a ConfiguredLocation)> {
    configuration
        .send_locations
        .iter()
        .chain(&bound.send_locations)
        .map(|location| (Applies::Send, location))
}
