//! An installation as a test composes it, placed once for every test of
//! this crate and of each Report's module beneath it (ADR-0072, amendment
//! 2026-12-09): a configuration read from TOML, each Location's wire by its
//! name, each data domain kept as said, each certificate read and what the
//! node publishes; and a list of Reports as a test composes it.

use std::collections::BTreeMap;

use abi::operate::audit;
use configure::{ConfiguredLocation, XmipConfigurationDocument, parse_toml};
use xcore::settings::Applies;

use observe::Publication;

use crate::catalog::{Data, Listed, Reports};
use crate::quest::{AtRest, HeldCertificate, Installation, Quest, Wire};
use crate::regulation::{Probed, RegulationQuest, RegulationReport, Regulations};

/// A list as a test composes it: a Report a reader of its own presents,
/// `Audit`; the Regulation Report a Quest probes; and one not built yet,
/// `Firewall`, in that order. Xmip's own list is composed above the
/// Reports, by the runtime.
///
/// # Panics
/// Never: each is named once.
#[must_use]
pub fn reports() -> Reports {
    let audit = Listed {
        name: "Audit",
        covers: "What every Xmip program recorded.",
        data: Data::Existing(Some(audit::AUDIT_READ_ENTRYPOINT)),
    };
    let firewall = Listed {
        name: "Firewall",
        covers: "Every port and path a node opens or reaches.",
        data: Data::Quest(None),
    };
    Reports::default()
        .with(Box::new(audit))
        .and_then(|reports| reports.with(Box::new(RegulationReport::default())))
        .and_then(|reports| reports.with(Box::new(firewall)))
        .expect("each is named once")
}

/// The `[service]` every test's configuration opens with: node `d`.
pub const HEAD: &str = "[service]\nname = \"n\"\ncluster_name = \"c\"\nnode_name = \"d\"\n";

/// A Receive Location `in` and a Send Location `out`.
pub const LOCATIONS: &str = "[[receive_locations]]\nname = \"in\"\naddress = \"https://h/in\"\n\
                             [[send_locations]]\nname = \"out\"\naddress = \"sftp://h/out\"\n";

/// The installation: every wire undeclared, every domain sealed, no
/// certificate read and the node not running unless said otherwise.
pub struct Composed {
    configuration: XmipConfigurationDocument,
    wires: BTreeMap<&'static str, Wire>,
    at_rest: BTreeMap<&'static str, AtRest>,
    certificates: Vec<HeldCertificate>,
    publication: Option<Publication>,
}

impl Composed {
    /// The node `d` with `tables` after its `[service]`.
    ///
    /// # Panics
    /// Where the configuration does not read: a test's mistake.
    #[must_use]
    pub fn of(tables: &str) -> Self {
        Self {
            configuration: parse_toml(&format!("{HEAD}{tables}")).expect("parses"),
            wires: BTreeMap::new(),
            at_rest: BTreeMap::new(),
            certificates: Vec::new(),
            publication: None,
        }
    }

    /// The node running, publishing `publication`.
    pub fn publishing(mut self, publication: Publication) -> Self {
        self.publication = Some(publication);
        self
    }

    /// The certificate `held` read, after those read before it.
    pub fn holding(mut self, held: HeldCertificate) -> Self {
        self.certificates.push(held);
        self
    }

    /// The Location `name`'s wire declared `wire`.
    pub fn wire(mut self, name: &'static str, wire: Wire) -> Self {
        self.wires.insert(name, wire);
        self
    }

    /// The data domain `domain` kept `at_rest`.
    pub fn kept(mut self, domain: &'static str, at_rest: AtRest) -> Self {
        self.at_rest.insert(domain, at_rest);
        self
    }

    /// What the GDPR Quest finds of it.
    pub fn probed(&self) -> Probed {
        self.probed_by("GDPR")
    }

    /// What the Quest given `regulation` finds of it.
    pub fn probed_by(&self, regulation: &str) -> Probed {
        let regulations = Regulations::standard();
        RegulationQuest::of(&regulations, regulation)
            .expect("held")
            .probe(self)
    }
}

impl Installation for Composed {
    fn configuration(&self) -> &XmipConfigurationDocument {
        &self.configuration
    }

    fn wire(&self, location: &ConfiguredLocation, _: Applies) -> Wire {
        self.wires
            .get(location.name.as_str())
            .copied()
            .unwrap_or(Wire::Undeclared)
    }

    fn at_rest(&self, domain: &str) -> AtRest {
        self.at_rest.get(domain).copied().unwrap_or(AtRest::Sealed)
    }

    fn certificates(&self) -> Vec<HeldCertificate> {
        self.certificates.clone()
    }

    fn publication(&self) -> Result<Publication, String> {
        self.publication
            .clone()
            .ok_or_else(|| "node d does not answer here".to_string())
    }
}
