//! An installation as a test composes it, placed once for every test of
//! this crate and of each regulation module (the `test-support` feature): a
//! configuration read from TOML, each Location's wire by its name, and each
//! data domain kept as said; and the rule every regulation's words are held
//! to.

use std::collections::BTreeMap;

use configure::{ConfiguredLocation, XmipConfigurationDocument, parse_toml};
use xcore::settings::Applies;

use crate::quest::{AtRest, Installation, Quest, Wire};
use crate::regulation::{Probed, Regulation, RegulationQuest, Regulations};

/// The `[service]` every test's configuration opens with: node `d`.
pub const HEAD: &str = "[service]\nname = \"n\"\ncluster_name = \"c\"\nnode_name = \"d\"\n";

/// A Receive Location `in` and a Send Location `out`.
pub const LOCATIONS: &str = "[[receive_locations]]\nname = \"in\"\naddress = \"https://h/in\"\n\
                             [[send_locations]]\nname = \"out\"\naddress = \"sftp://h/out\"\n";

/// The installation: every wire undeclared and every domain sealed unless
/// said otherwise.
pub struct Composed {
    configuration: XmipConfigurationDocument,
    wires: BTreeMap<&'static str, Wire>,
    at_rest: BTreeMap<&'static str, AtRest>,
}

impl Composed {
    /// The node `d` with `tables` after its `[service]`.
    ///
    /// # Panics
    /// Where the tables do not read as a node's configuration.
    #[must_use]
    pub fn of(tables: &str) -> Self {
        Self {
            configuration: parse_toml(&format!("{HEAD}{tables}")).expect("parses"),
            wires: BTreeMap::new(),
            at_rest: BTreeMap::new(),
        }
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
}

/// Hold every regulation of `regulations` to its words, over installations
/// that reach each kind of finding — Locations on both sides; a database on
/// a server someone else runs; the audit kept and every domain on the
/// Storage nodes the node lists: each names each of its requirements once
/// and cites it, and nothing its title, its requirements or what they find
/// say judges whether an installation meets it (ADR-0072 clause 8). The one
/// rule Xmip's own regulations and each regulation module's are held to.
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
        // operator certificate is a secret, not a verdict.
        for said in words {
            let lower = said.to_lowercase();
            for verdict in ["complian", "conform", "certifie", "certification"] {
                assert!(!lower.contains(verdict), "{name}: '{said}' judges");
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
