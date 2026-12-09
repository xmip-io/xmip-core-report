//! GDPR, Regulation (EU) 2016/679, Xmip's first regulation (ADR-0072).
//!
//! Each requirement cites its article. Three are probed in what a node's
//! configuration says — encryption at rest, encryption on each Location's
//! wire and the audit — and six ask what a configuration says nothing of,
//! how long data is kept among them: each is a gap saying what Xmip does,
//! its action what closes it today, outside Xmip (amendment 2026-12-09). A
//! finding presents evidence and gaps, never a verdict on the regulation:
//! that is the customer's legal judgment.

use crate::encryption_in_transit::EncryptionInTransit;
use crate::finding::{Action, Behind, Finding};
use crate::kept::{Kept, NO_RETENTION_SAID, RETENTION_OUTSIDE, audit_storage};
use crate::outside::ClosedOutside;
use crate::quest::Installation;
use crate::regulation::{Regulation, Requirement};

/// GDPR.
#[derive(Clone, Copy, Debug)]
pub struct Gdpr;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &ClosedOutside {
        name: "Data minimization in logs and traces",
        citation: "Article 5(1)(c) and Article 25(1)",
        says: "An audit record spells out the Message it audits in full, and its Stream's bytes \
               with their digest (ADR-0070), so the personal data a Stream carries is in the \
               audit as it is in the Stream. Xmip masks none of it.",
        action: "Minimize personal data where each Stream is produced, so a flow carries, and \
                 Xmip audits, only what its integration needs; and name in [operate] only those \
                 whose work needs to read what Xmip keeps.",
    },
    &StorageLimitation,
    &Accountability,
    &ClosedOutside {
        name: "Right of access",
        citation: "Article 15",
        says: "Xmip keeps the Messages and Streams its flows carry, and the audit spells them \
               out (ADR-0070); it keeps no index by data subject.",
        action: "Answer an access request from the systems of record the flows connect, which \
                 index the data subject: what Xmip carried for them is that data, moved between \
                 those systems.",
    },
    &ClosedOutside {
        name: "Right to erasure",
        citation: "Article 17",
        says: "Xmip retains what it keeps and archives it, and never deletes (ADR-0040): what it \
               keeps of one data subject stays until it is archived, and the archive is its \
               owner's.",
        action: "Erase the data subject in the systems of record the flows connect, and in what \
                 Xmip archived through the archive's owner, who decides what becomes of it \
                 (ADR-0040).",
    },
    &ClosedOutside {
        name: "Records of processing activities",
        citation: "Article 30",
        says: "The cluster's cluster.xmip names every Receive and Send Location, Subscription \
               and Send Port, so every flow is in one file, and the Topology draws each; which \
               flows carry personal data is not said in it.",
        action: "Keep the record of processing activities with the controller, naming each flow \
                 that carries personal data by the Locations cluster.xmip gives it.",
    },
    &EncryptionAtRest,
    &EncryptionInTransit {
        citation: "Article 32(1)(a)",
    },
    &ClosedOutside {
        name: "Transfers outside the European Union",
        citation: "Chapter V, Articles 44 and 48",
        says: "A node sends only to the far ends its Send Locations are configured with \
               (ADR-0045); where each far end is run, and under which jurisdiction, is not said \
               in a node's configuration.",
        action: "Record, for each Send Location carrying personal data, where its far end is \
                 run and under which jurisdiction, and, for one outside the European Union, the \
                 transfer tool Chapter V asks for.",
    },
];

impl Regulation for Gdpr {
    fn name(&self) -> &'static str {
        "GDPR"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) 2016/679, the General Data Protection Regulation"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

/// How long data is kept: a node reads no retention window, and the
/// retention schedule and the archive close it.
struct StorageLimitation;

impl Requirement for StorageLimitation {
    fn name(&self) -> &'static str {
        "Storage limitation"
    }

    fn citation(&self) -> &'static str {
        "Article 5(1)(e)"
    }

    fn probe<'a>(&'a self, _: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            NO_RETENTION_SAID,
            Vec::new(),
            vec![Action::outside(RETENTION_OUTSIDE)],
        )
    }
}

/// The audit every Xmip program keeps.
struct Accountability;

impl Requirement for Accountability {
    fn name(&self) -> &'static str {
        "Accountability: the audit"
    }

    fn citation(&self) -> &'static str {
        "Article 5(2)"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        Finding::evidence(
            "Every Xmip program records what it does and every failure through xmip-core-audit, \
             each record carrying the digest of the one before it in its writer's chain, so a \
             record deleted, changed or reordered is found (ADR-0062, ADR-0070).",
            audit_storage(installation),
        )
    }
}

/// Encryption of the records Xmip keeps.
struct EncryptionAtRest;

impl Requirement for EncryptionAtRest {
    fn name(&self) -> &'static str {
        "Encryption at rest"
    }

    fn citation(&self) -> &'static str {
        "Article 32(1)(a)"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let kept = Kept::of(installation);
        if !kept.servers.is_empty() {
            return Finding::gap(
                "A database is kept on a database server IT runs: its encryption at rest is \
                 IT's (ADR-0063), and Xmip holds no evidence of it.",
                kept.servers,
                vec![Action::outside(
                    "IT encrypts the database server's data at rest, by the server's own \
                     encryption or encrypted disks, and keeps the evidence.",
                )],
            );
        }
        if kept.sealed.is_empty() {
            return Finding::not_applicable(
                "This node keeps no records: the Storage nodes it lists keep them, each probed \
                 on its own.",
                vec![kept.nodes],
            );
        }
        Finding::evidence(
            format!(
                "The {} databases are kept on this node's embedded Storage node, and every record \
                 is sealed with authenticated encryption before its engine sees it, under a \
                 data key the key store wraps (ADR-0063).",
                kept.sealed.join(", ")
            ),
            vec![Behind::setting(
                "store.key_store",
                installation.configuration().store.key_store(),
            )],
        )
    }
}

#[cfg(test)]
mod tests;
