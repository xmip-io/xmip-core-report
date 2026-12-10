//! The installation as the Firewall & Proxy Quest's tests compose it
//! (ADR-0072, amendments 2026-12-08 and 2026-12-10; ADR-0079): a node
//! sliced from a cluster's file with every crossing its nodes make, behind
//! the firewall that file names; what the nodes attempted across it; the
//! proxy settings beside it; and what a probe through a proxy met.

use configure::slice;
use xfirewall::{Firewall, every_crossing};
use xproxy::Proxies;

use super::Composed;

impl Composed {
    /// The node `node` of the cluster's file `cluster`, sliced, with every
    /// crossing each of its nodes makes, behind the firewall `firewall`
    /// declares where one does, and each node's own `[proxy]`.
    ///
    /// # Panics
    /// Where the file, its slice or the firewall does not read: a test's
    /// mistake.
    #[must_use]
    pub fn sliced(cluster: &str, node: &str, firewall: Option<&str>) -> Self {
        let firewall = firewall.map(|text| Firewall::read(text).expect("the firewall reads"));
        Self {
            cluster: Some(cluster.to_string()),
            crossings: every_crossing(cluster, firewall.as_ref()).expect("crossed"),
            firewall,
            proxied: xproxy::configured(cluster).expect("each node's [proxy]"),
            ..Self::configured(&slice(cluster, node).expect("sliced"))
        }
    }

    /// What the nodes attempted, as a publication says it.
    #[must_use]
    pub fn attempted(mut self, attempted: Vec<observe::Crossing>) -> Self {
        self.attempted = Some(attempted);
        self
    }

    /// The proxy settings the file `text` declares beside the cluster's.
    ///
    /// # Panics
    /// Where the settings do not read: a test's mistake.
    #[must_use]
    pub fn proxies(mut self, text: &str) -> Self {
        self.proxies = Some(Proxies::read(text).expect("the settings read"));
        self
    }

    /// What every probe through a proxy meets: `met`.
    #[must_use]
    pub fn met(mut self, met: xproxy::Probed) -> Self {
        self.met = Some(met);
        self
    }
}
