//! Where, and for how long, what Xmip keeps is kept, as a node's
//! configuration says it: read once here for every requirement that asks
//! (ADR-0072).
//!
//! Encryption at rest (GDPR), who holds the keys and where data is kept
//! (the exposure requirements), the logs a deployer keeps (the AI Act) and
//! the access logs a care provider keeps (PDL) all ask the same three
//! things: which data domains this node keeps itself, which a database
//! server someone else runs keeps, and which the Storage nodes it lists
//! keep.

use crate::finding::Behind;
use crate::quest::{AtRest, Installation};

/// What closes, today, every requirement asking how long Xmip keeps
/// something: the retention schedule and the archive are their owners'
/// (ADR-0040).
pub const RETENTION_OUTSIDE: &str = "Record in the retention schedule how long each flow's data \
                                     may be kept, and have the archive's owner archive and \
                                     remove what a node's Storage keeps beyond it, as Xmip \
                                     leaves what becomes of archived data to that owner \
                                     (ADR-0040).";

/// Why a node's configuration says nothing of how long Xmip keeps what it
/// keeps.
pub const NO_RETENTION_SAID: &str = "A node keeps what it holds and reads no retention window: \
                                     archiving by a window is not a step of the node, so its \
                                     configuration says nothing of how long what Xmip keeps \
                                     is kept.";

/// Where each of a node's data domains is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The domains sealed on this node's embedded Storage node.
    pub sealed: Vec<&'static str>,
    /// Each domain on a database server someone else runs, as its
    /// `<domain>.storage` setting.
    pub servers: Vec<Behind>,
    /// The domains the Storage nodes this node lists keep.
    pub listed: Vec<&'static str>,
    /// The Storage nodes the node lists, as the `storage.nodes` setting.
    pub nodes: Behind,
}

impl Kept {
    /// Where `installation` keeps each of its data domains.
    #[must_use]
    pub fn of(installation: &dyn Installation) -> Self {
        let configuration = installation.configuration();
        let mut kept = Self {
            sealed: Vec::new(),
            servers: Vec::new(),
            listed: Vec::new(),
            nodes: Behind::setting(
                "storage.nodes",
                configuration
                    .storage
                    .nodes
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        };
        for (domain, _) in configuration.domains() {
            match installation.at_rest(domain) {
                AtRest::Sealed => kept.sealed.push(domain),
                AtRest::Server(word) => kept
                    .servers
                    .push(Behind::setting(format!("{domain}.storage"), word)),
                AtRest::StorageNodes => kept.listed.push(domain),
            }
        }
        kept
    }

    /// Whether the Storage nodes the node lists keep any of its domains.
    #[must_use]
    pub fn lists_nodes(&self) -> bool {
        !self.listed.is_empty()
    }
}

/// Where the node's audit is kept, as the settings behind a finding: its
/// `[audit] storage`, where the node names one.
#[must_use]
pub fn audit_storage(installation: &dyn Installation) -> Vec<Behind> {
    installation
        .configuration()
        .audit
        .iter()
        .map(|audit| Behind::setting("audit.storage", audit.storage.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::Composed;

    #[test]
    fn each_domain_is_where_its_installation_says() {
        let composed = Composed::of(
            "[runtime]\nstorage = \"postgresql\"\nconnection = \"host=db-1\"\n\
             [storage]\nnodes = [\"storage-1.example:7443\"]\n",
        )
        .kept("runtime", AtRest::Server("postgresql"))
        .kept("audit", AtRest::StorageNodes);
        let kept = Kept::of(&composed);
        assert_eq!(kept.sealed, ["administration"]);
        assert_eq!(
            kept.servers,
            [Behind::setting("runtime.storage", "postgresql")]
        );
        assert_eq!(kept.listed, ["audit"]);
        assert!(kept.lists_nodes());
        assert_eq!(
            kept.nodes,
            Behind::setting("storage.nodes", "storage-1.example:7443")
        );
    }
}
