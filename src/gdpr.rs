//! GDPR, Regulation (EU) 2016/679, Xmip's first regulation (ADR-0072).
//!
//! Each requirement cites its article. Three are probed in what a node's
//! configuration can say today — encryption at rest, encryption on each
//! Location's wire and the audit — and six Xmip cannot support yet, how long
//! data is kept among them: each is a gap whose action says it is not yet
//! available in Xmip. A finding presents evidence and gaps, never a verdict on the
//! regulation: that is the customer's legal judgment.

use crate::encryption_in_transit::EncryptionInTransit;
use crate::finding::{Action, Behind, Finding};
use crate::kept::{Kept, NO_RETENTION_SAID, NO_RETENTION_WINDOW, audit_storage};
use crate::quest::Installation;
use crate::regulation::{Regulation, Requirement};
use crate::unavailable::Unavailable;

/// GDPR.
pub struct Gdpr;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Unavailable {
        name: "Data minimization in logs and traces",
        citation: "Article 5(1)(c) and Article 25(1)",
        says: "Xmip cannot yet mask personal data in what it logs and traces.",
        action: "Masking personal data in logs and traces is not yet available in Xmip.",
    },
    &StorageLimitation,
    &Accountability,
    &Unavailable {
        name: "Right of access",
        citation: "Article 15",
        says: "Xmip cannot yet find one data subject's personal data in what it keeps.",
        action: "Finding one data subject's personal data is not yet available in Xmip.",
    },
    &Unavailable {
        name: "Right to erasure",
        citation: "Article 17",
        says: "Xmip cannot yet erase one data subject's personal data from what it keeps.",
        action: "Erasure per data subject is not yet available in Xmip.",
    },
    &Unavailable {
        name: "Records of processing activities",
        citation: "Article 30",
        says: "Xmip cannot yet declare which flows carry personal data.",
        action: "Declaring the flows that carry personal data is not yet available in Xmip.",
    },
    &EncryptionAtRest,
    &EncryptionInTransit {
        citation: "Article 32(1)(a)",
    },
    &Unavailable {
        name: "Transfers outside the European Union",
        citation: "Chapter V, Articles 44 and 48",
        says: "Xmip cannot yet say where personal data is sent outside the European Union.",
        action: "Probing transfers of personal data outside the European Union is not yet \
                 available in Xmip.",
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

/// How long data is kept: a node reads no retention window yet.
struct StorageLimitation;

impl Requirement for StorageLimitation {
    fn name(&self) -> &'static str {
        "Storage limitation"
    }

    fn citation(&self) -> &'static str {
        "Article 5(1)(e)"
    }

    fn probe(&self, _: &dyn Installation) -> Finding {
        Finding::gap(
            NO_RETENTION_SAID,
            Vec::new(),
            vec![Action::not_yet(NO_RETENTION_WINDOW)],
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

    fn probe(&self, installation: &dyn Installation) -> Finding {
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

    fn probe(&self, installation: &dyn Installation) -> Finding {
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
