//! An installation as a test composes it, placed once for every test of
//! this crate and of each Report's module beneath it, each regulation
//! module among them (ADR-0072, amendment 2026-12-09): a configuration read
//! from TOML, each Location's wire by its name, each data domain kept as
//! said, each certificate read, what the node publishes, and the cluster's
//! file it was sliced from with the mechanisms linked; a list of Reports as
//! a test composes it; and the rule every regulation's words are held to.

use std::collections::BTreeMap;

use abi::operate::audit;
use configure::{ConfiguredLocation, XmipConfigurationDocument, parse_toml};
use xcore::settings::Applies;
use xcore::{Mechanism, Mechanisms};

use observe::Publication;

use crate::catalog::{Data, Listed, Reports};
use crate::quest::{AtRest, HeldCertificate, Installation, Quest, Wire};
use crate::regulation::{Probed, Regulation, RegulationQuest, RegulationReport, Regulations};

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
    cluster: Option<String>,
    mechanisms: Vec<Mechanism>,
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
            cluster: None,
            mechanisms: Vec::new(),
        }
    }

    /// The cluster's file `cluster`, sliced for its first node, the program
    /// composing it linking `mechanisms`: a test's stand-ins
    /// (`xcore::mechanism::stand_in`).
    ///
    /// # Panics
    /// Where the file does not read as a cluster's: a test's mistake.
    #[must_use]
    pub fn cluster(cluster: &str, mechanisms: Vec<Mechanism>) -> Self {
        let nodes = configure::cluster::nodes(cluster).expect("reads");
        let slice = configure::slice(cluster, &nodes[0]).expect("slices");
        Self {
            configuration: parse_toml(&slice).expect("parses"),
            wires: BTreeMap::new(),
            at_rest: BTreeMap::new(),
            certificates: Vec::new(),
            publication: None,
            cluster: Some(cluster.to_string()),
            mechanisms,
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

    /// What the Quest given `regulation` alone finds of it: a regulation
    /// module's.
    ///
    /// # Panics
    /// Never: one regulation is always held alone.
    #[must_use]
    pub fn probed_with(&self, regulation: Box<dyn Regulation>) -> Probed {
        let name = regulation.name().to_string();
        let regulations = Regulations::default().with(regulation).expect("held alone");
        self.probed_among(&regulations, &name)
    }

    /// What the Quest given the regulation `name` among `regulations` finds
    /// of it.
    ///
    /// # Panics
    /// Where none of `regulations` is named so.
    #[must_use]
    pub fn probed_among(&self, regulations: &Regulations, name: &str) -> Probed {
        RegulationQuest::of(regulations, name)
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

    fn cluster(&self) -> Option<&str> {
        self.cluster.as_deref()
    }

    fn mechanisms(&self) -> &dyn Mechanisms {
        &self.mechanisms
    }
}

/// Hold every regulation of `regulations` to its words, over installations
/// that reach each kind of finding — Locations on both sides; a database on
/// a server someone else runs; the audit kept and every domain on the
/// Storage nodes the node lists: each names each of its requirements once
/// and cites it, nothing its title, its requirements or what they find say
/// judges whether an installation meets it (ADR-0072 clause 8), and what it
/// presents says what Xmip does, never what it will (the owner,
/// 2026-12-09). The one rule each regulation module is held to.
///
/// # Panics
/// Where one is not, naming it and what it said.
pub fn held_to_its_words(regulations: &Regulations) {
    let installations = [
        Composed::of(LOCATIONS),
        Composed::of("").kept("runtime", AtRest::Server("postgresql")),
        Composed::of("[audit]\nstorage = \"sqlite\"\nconnection = \"a.sqlite\"\n")
            .kept("runtime", AtRest::StorageNodes),
    ];
    for name in regulations.names() {
        let regulation = regulations.named(name).expect("held");
        let mut words = vec![regulation.title().to_string()];
        for installation in &installations {
            let probed = installation.probed_among(regulations, name);
            let rows: Vec<_> = probed.rows().collect();
            assert!(!rows.is_empty(), "{name}: it has requirements");
            assert!(
                rows.iter().all(|row| !row.citation.is_empty()),
                "{name}: each requirement cites where it is said"
            );
            let mut named: Vec<&str> = rows.iter().map(|row| row.name).collect();
            named.sort_unstable();
            named.dedup();
            assert_eq!(named.len(), rows.len(), "{name}: a name is unique");
            for found in rows.iter().filter_map(|row| probed.requirement(row.name)) {
                words.push(found.name.clone());
                words.push(found.finding.says().to_string());
                words.extend(
                    found
                        .finding
                        .actions()
                        .iter()
                        .map(|action| format!("{action:?}")),
                );
            }
        }
        // Compliant, conformant and certified, in each of their forms; an
        // operator certificate is a secret, not a verdict. And no "not
        // yet", no "cannot yet".
        for said in words {
            let lower = said.to_lowercase();
            for verdict in ["complian", "conform", "certifie", "certification"] {
                assert!(!lower.contains(verdict), "{name}: '{said}' judges");
            }
            for promise in ["not yet", "cannot yet", "yet available"] {
                assert!(!lower.contains(promise), "{name}: '{said}' promises");
            }
        }
    }
}

/// A regulation as a module adds one, for this crate's own tests, which
/// hold none of Xmip's (ADR-0072, amendment 2026-12-09): the wire, where
/// each domain is kept, and a record behind what is always so.
#[cfg(test)]
pub struct Sample;

#[cfg(test)]
const SAMPLED: &[&dyn crate::regulation::Requirement] = &[
    &crate::encryption_in_transit::EncryptionInTransit {
        citation: "Article 1",
    },
    &sample::AtRestSampled,
    &sample::Offline,
];

#[cfg(test)]
impl Regulation for Sample {
    fn name(&self) -> &'static str {
        "Sample"
    }

    fn title(&self) -> &'static str {
        "A sample regulation a module adds, Articles 1 to 3"
    }

    fn requirements(&self) -> &[&dyn crate::regulation::Requirement] {
        SAMPLED
    }
}

#[cfg(test)]
mod sample {
    use crate::finding::{Action, Behind, Finding};
    use crate::kept::Kept;
    use crate::quest::Installation;
    use crate::regulation::Requirement;

    /// Where each domain is kept: a gap closed outside Xmip where a server
    /// someone else runs keeps one.
    pub struct AtRestSampled;

    impl Requirement for AtRestSampled {
        fn name(&self) -> &'static str {
            "Encryption at rest"
        }

        fn citation(&self) -> &'static str {
            "Article 2"
        }

        fn probe(&self, installation: &dyn Installation) -> Finding {
            let kept = Kept::of(installation);
            if kept.servers.is_empty() {
                return Finding::evidence("Xmip seals every record it keeps.", Vec::new());
            }
            Finding::gap(
                "A database server someone else runs keeps a domain.",
                kept.servers,
                vec![Action::outside("Encrypt the domain on its server.")],
            )
        }
    }

    /// Always so, by a record of Xmip's own.
    pub struct Offline;

    impl Requirement for Offline {
        fn name(&self) -> &'static str {
            "Nothing sent unasked"
        }

        fn citation(&self) -> &'static str {
            "Article 3"
        }

        fn probe(&self, _: &dyn Installation) -> Finding {
            Finding::evidence(
                "Xmip sends nothing its configuration does not ask for.",
                vec![Behind::Record("ADR-0045".to_string())],
            )
        }
    }
}
