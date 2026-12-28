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

use std::time::Duration;

use configure::storage::StorageAddress;

use crate::Action;
use crate::finding::Behind;
use crate::quest::{AtRest, Installation};

/// How long, at the least, `installation`'s node keeps its audit, by its own
/// `[retention] audit`: what every requirement asking how long the audit is
/// kept reads (ADR-0040, amendment 2026-12-28). A node whose audit the
/// Storage nodes it lists keep says nothing of them.
#[must_use]
pub fn audit_window(installation: &dyn Installation) -> Option<Duration> {
    let kept_here = installation.at_rest("audit") == AtRest::Sealed;
    let window = installation.configuration().retention.audit();
    window.filter(|_| kept_here)
}

/// The settings behind how long the audit is kept: `[retention] audit`,
/// where the node says it, and `[audit] storage`, where it names one.
#[must_use]
pub fn audit_kept(installation: &dyn Installation) -> Vec<Behind<'_>> {
    let window = installation.configuration().retention.audit.as_deref();
    let mut behind: Vec<Behind<'_>> = window
        .map(|window| Behind::setting("retention.audit", window))
        .into_iter()
        .collect();
    behind.extend(audit_storage(installation));
    behind
}

/// Whether the audit is kept `at_least` as long as a regulation asks — any
/// period set in advance, where it asks no length — in a sentence: `Ok`
/// where it is, `Err` what is missing. One action closes what is missing.
///
/// # Errors
/// No window is said, or a shorter one.
pub fn audit_kept_for(
    installation: &dyn Installation,
    at_least: Option<Duration>,
) -> Result<String, String> {
    let days = |window: Duration| window.as_secs() / 86_400;
    if installation.at_rest("audit") == AtRest::StorageNodes {
        return Err(
            "The Storage nodes this node lists keep its audit, and how long is said in \
                    their own [retention]."
                .to_owned(),
        );
    }
    match (audit_window(installation), at_least) {
        (None, _) => Err(NO_WINDOW_SAID.to_owned()),
        (Some(window), Some(asked)) if window < asked => Err(format!(
            "[retention] audit keeps the audit at least {} days, and {} are asked.",
            days(window),
            days(asked)
        )),
        (Some(window), _) => Ok(format!(
            "[retention] audit keeps each record at least {} days in the audit database, then \
             hands it to the archive, whose owner keeps it on (ADR-0040).",
            days(window)
        )),
    }
}

/// Why a node says nothing of how long it keeps its audit.
pub const NO_WINDOW_SAID: &str = "[retention] says no window for the audit, so the node's \
                                  configuration sets no period in advance: all of it is kept.";

/// What closes it.
#[must_use]
pub fn set_window(at_least: Option<Duration>) -> Action<'static> {
    let says = at_least.map_or_else(
        || {
            "how long the organization keeps its logs, on each node with the storage role"
                .to_owned()
        },
        |asked| {
            let days = asked.as_secs() / 86_400;
            format!("\"{days}d\" or longer, on each node with the storage role")
        },
    );
    Action::configure("retention.audit", says)
}

/// What closes a requirement on how long Xmip keeps what is not its audit:
/// the retention schedule and the archive are their owners' (ADR-0040).
pub const RETENTION_OUTSIDE: &str = "Record in the retention schedule how long each flow's data \
                                     may be kept, and have the archive's owner archive and \
                                     remove what a node's Storage keeps beyond it, as Xmip \
                                     leaves what becomes of archived data to that owner \
                                     (ADR-0040).";

/// Why a node's configuration does not limit how long Xmip keeps Messages.
pub const MESSAGES_KEPT: &str = "A node's [retention] limits how long its audit database keeps \
                                 the audit, and nothing limits how long its runtime database \
                                 keeps the Messages and Journeys it carried.";

/// Where each of a node's data domains is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept<'a> {
    /// The domains sealed on this node's embedded Storage node.
    pub sealed: Vec<&'static str>,
    /// Each domain on a database server someone else runs, as its
    /// `<domain>.storage` setting.
    pub servers: Vec<Behind<'a>>,
    /// The domains the Storage nodes this node lists keep.
    pub listed: Vec<&'static str>,
    /// The Storage nodes the node lists, as the `storage.nodes` setting.
    pub nodes: Behind<'a>,
}

impl<'a> Kept<'a> {
    /// Where `installation` keeps each of its data domains.
    #[must_use]
    pub fn of(installation: &'a dyn Installation) -> Self {
        let configuration = installation.configuration();
        let nodes: Vec<&str> = configuration
            .storage
            .nodes
            .iter()
            .map(StorageAddress::as_str)
            .collect();
        let mut kept = Self {
            sealed: Vec::new(),
            servers: Vec::new(),
            listed: Vec::new(),
            nodes: Behind::setting("storage.nodes", nodes.join(", ")),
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
pub fn audit_storage(installation: &dyn Installation) -> Vec<Behind<'_>> {
    installation
        .configuration()
        .audit
        .iter()
        .map(|audit| Behind::setting("audit.storage", audit.storage.as_str()))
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
