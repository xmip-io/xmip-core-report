//! An installation as a test composes it, placed once for every test of
//! this crate: a configuration read from TOML, each Location's wire by its
//! name, each data domain kept as said, and, sliced from a cluster's file,
//! every crossing its nodes make, the firewall that file names and what
//! the nodes attempted across it, the proxy settings beside it, each node's
//! own `[proxy]` and what a probe through a proxy met.

use std::collections::BTreeMap;

use configure::{
    ConfiguredLocation, ProxyConfiguration, XmipConfigurationDocument, parse_toml, slice,
};
use xcore::settings::Applies;
use xfirewall::{Crossing, Firewall, every_crossing};
use xproxy::{Judged, Proxies};

use crate::quest::{AtRest, Installation, Quest, Wire};
use crate::regulation::{Probed, RegulationQuest, Regulations};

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
    crossings: Vec<Crossing>,
    firewall: Option<Firewall>,
    attempted: Option<Vec<observe::Crossing>>,
    proxies: Option<Proxies>,
    proxied: Vec<(String, ProxyConfiguration)>,
    met: Option<xproxy::Probed>,
}

impl Composed {
    /// The node `d` with `tables` after its `[service]`.
    pub fn of(tables: &str) -> Self {
        Self {
            configuration: parse_toml(&format!("{HEAD}{tables}")).expect("parses"),
            wires: BTreeMap::new(),
            at_rest: BTreeMap::new(),
            crossings: Vec::new(),
            firewall: None,
            attempted: None,
            proxies: None,
            proxied: Vec::new(),
            met: None,
        }
    }

    /// The node `node` of the cluster's file `cluster`, sliced, with every
    /// crossing each of its nodes makes, behind the firewall `firewall`
    /// declares where one does.
    pub fn sliced(cluster: &str, node: &str, firewall: Option<&str>) -> Self {
        let firewall = firewall.map(|text| Firewall::read(text).expect("the firewall reads"));
        Self {
            configuration: parse_toml(&slice(cluster, node).expect("sliced")).expect("parses"),
            wires: BTreeMap::new(),
            at_rest: BTreeMap::new(),
            crossings: every_crossing(cluster, firewall.as_ref()).expect("crossed"),
            firewall,
            attempted: None,
            proxies: None,
            proxied: xproxy::configured(cluster).expect("each node's [proxy]"),
            met: None,
        }
    }

    /// The Location `name`'s wire declared `wire`.
    pub fn wire(mut self, name: &'static str, wire: Wire) -> Self {
        self.wires.insert(name, wire);
        self
    }

    /// What the nodes attempted, as a publication says it.
    pub fn attempted(mut self, attempted: Vec<observe::Crossing>) -> Self {
        self.attempted = Some(attempted);
        self
    }

    /// The proxy settings the file `text` declares beside the cluster's.
    pub fn proxies(mut self, text: &str) -> Self {
        self.proxies = Some(Proxies::read(text).expect("the settings read"));
        self
    }

    /// What every probe through a proxy meets: `met`.
    pub fn met(mut self, met: xproxy::Probed) -> Self {
        self.met = Some(met);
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

    fn crossings(&self) -> Result<&[Crossing], &str> {
        Ok(&self.crossings)
    }

    fn firewall(&self) -> Option<&Firewall> {
        self.firewall.as_ref()
    }

    fn attempted(&self) -> Option<&[observe::Crossing]> {
        self.attempted.as_deref()
    }

    fn proxies(&self) -> Result<Option<&Proxies>, &str> {
        Ok(self.proxies.as_ref())
    }

    fn proxied(&self) -> &[(String, ProxyConfiguration)] {
        &self.proxied
    }

    /// What the test said a probe meets, where the crossing goes through a
    /// proxy; never a connection.
    fn probed_through(&self, judged: &Judged) -> xproxy::Probed {
        match (&judged.through, &self.met) {
            (Some(_), Some(met)) => met.clone(),
            (Some(_), None) => xproxy::Probed::NotProbed("the test probes nothing".to_string()),
            (None, _) => xproxy::probed(judged, None, None),
        }
    }
}
