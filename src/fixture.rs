//! An installation as a test composes it, placed once for every test of
//! this crate and of each Report's module beneath it (ADR-0072, amendment
//! 2026-12-09): a configuration read from TOML, each Location's wire by its
//! name, each data domain kept as said, each certificate read and what the
//! node publishes; and a list of Reports as a test composes it. Built only
//! for tests, by the `test-support` feature.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use abi::operate::audit;
use configure::{ConfiguredLocation, XmipConfigurationDocument, parse_toml};
use xcore::settings::Applies;

use observe::Publication;

use crate::catalog::{Data, Listed, Reports};
use crate::quest::{AtRest, HeldCertificate, Installation, Quest, Wire};
use crate::regulation::{Probed, RegulationQuest, RegulationReport, Regulations};

/// Xmip's own regulations, held for every test: what a Quest finds
/// borrows its regulation's words.
static STANDARD: LazyLock<Regulations> = LazyLock::new(Regulations::standard);

/// A list as a test composes it: a Report a reader of its own presents,
/// `Audit`; the Regulation Report a Quest probes; and one not built yet,
/// `Firewall`, in that order. Xmip's own list is composed above the
/// Reports, by the runtime.
///
/// # Panics
/// Never: each is named once.
#[must_use]
#[expect(
    clippy::expect_used,
    reason = "the three names are this function's own and differ, so the list refuses none"
)]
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
        .expect("each Report should be named once")
}

/// The `[service]` every test's configuration opens with: node `d`.
pub const HEAD: &str = "[service]\nname = \"n\"\ncluster_name = \"c\"\nnode_name = \"d\"\n";

/// A Receive Location `in` and a Send Location `out`.
pub const LOCATIONS: &str = "[[receive_locations]]\nname = \"in\"\naddress = \"https://h/in\"\n\
                             [[send_locations]]\nname = \"out\"\naddress = \"sftp://h/out\"\n";

/// The installation: every wire undeclared, every domain sealed, no
/// certificate read and the node not running unless said otherwise.
#[derive(Debug)]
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
    #[expect(
        clippy::expect_used,
        reason = "a test writes the tables it composes; tables that do not read are its mistake"
    )]
    pub fn of(tables: &str) -> Self {
        Self {
            configuration: parse_toml(&format!("{HEAD}{tables}"))
                .expect("the test's tables should read"),
            wires: BTreeMap::new(),
            at_rest: BTreeMap::new(),
            certificates: Vec::new(),
            publication: None,
        }
    }

    /// The node running, publishing `publication`.
    #[must_use]
    pub fn publishing(mut self, publication: Publication) -> Self {
        self.publication = Some(publication);
        self
    }

    /// The certificate `held` read, after those read before it.
    #[must_use]
    pub fn holding(mut self, held: HeldCertificate) -> Self {
        self.certificates.push(held);
        self
    }

    /// The Location `name`'s wire declared `wire`.
    #[must_use]
    pub fn wire(mut self, name: &'static str, wire: Wire) -> Self {
        self.wires.insert(name, wire);
        self
    }

    /// The data domain `domain` kept `at_rest`.
    #[must_use]
    pub fn kept(mut self, domain: &'static str, at_rest: AtRest) -> Self {
        self.at_rest.insert(domain, at_rest);
        self
    }

    /// What the GDPR Quest finds of it.
    #[must_use]
    pub fn probed(&self) -> Probed<'_> {
        self.probed_by("GDPR")
    }

    /// What the Quest given `regulation` finds of it.
    ///
    /// # Panics
    /// Where Xmip holds no regulation named `regulation`: a test's mistake.
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "a test names the regulation it probes; one Xmip does not hold is its mistake"
    )]
    pub fn probed_by(&self, regulation: &str) -> Probed<'_> {
        RegulationQuest::of(&STANDARD, regulation)
            .expect("the test should name a regulation Xmip holds")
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
            .ok_or_else(|| "node d does not answer here".to_owned())
    }
}
