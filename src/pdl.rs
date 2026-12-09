//! PDL, Patientdatalagen (SFS 2008:355), Sweden's Patient Data Act, as in
//! force through SFS 2024:241, with the rules of Socialstyrelsen's HSLF-FS
//! 2016:40, through HSLF-FS 2025:57, where PDL points to them (ADR-0072,
//! amendment 2026-12-08).
//!
//! The care provider, vårdgivaren, carries every duty; Xmip carries the
//! patient data its flows move and keeps, and the Quest probes what an
//! installation shows of it. Each requirement is named in English and
//! cited in the Swedish form. Coherent record keeping across care
//! providers, PDL's former 6 kap., is lagen (2022:913) om sammanhållen
//! vård- och omsorgsdokumentation since lag (2022:915), and not PDL's.

use crate::encryption_in_transit::EncryptionInTransit;
use crate::finding::{Action, Behind, Finding};
use crate::kept::{NO_RETENTION_SAID, RETENTION_OUTSIDE, audit_storage};
use crate::outside::ClosedOutside;
use crate::quest::Installation;
use crate::regulation::{Regulation, Requirement};

/// PDL.
#[derive(Clone, Copy, Debug)]
pub struct Pdl;

/// What closes, today, every requirement that needs the patient a Message
/// concerns: the care provider's systems of record name the patient, and
/// Xmip's audit names the Messages.
const PATIENT_OUTSIDE: &str = "Log, in the care provider's systems of record, which name the \
                               patient, each reading of patient data, and match Xmip's audit to \
                               it by the Messages and Streams each record names.";

const REQUIREMENTS: &[&dyn Requirement] = &[
    &AccessByNeed,
    &AccessLogged,
    &AccessChecked,
    &ClosedOutside {
        name: "A patient told who accessed their data",
        citation: "8 kap. 5 § PDL; 4 kap. 10 § HSLF-FS 2016:40",
        says: "Xmip's audit names each Message and Stream read and who read it (ADR-0062, \
               ADR-0070), and keeps no index by patient: which field of a Stream names the \
               patient is not said in a node's configuration.",
        action: "Tell a patient who accessed their data from the care provider's access logs, \
                 which name the patient, with Xmip's audit matched to them by the Messages each \
                 names.",
    },
    &EncryptionInTransit {
        citation: "3 kap. 15 § 1 HSLF-FS 2016:40",
    },
    &ClosedOutside {
        name: "Multifactor authentication",
        citation: "3 kap. 15 § 2 HSLF-FS 2016:40",
        says: "An operator reaches what a node keeps, Messages carrying patient data among \
               them, by an operator certificate or the account its process runs as (ADR-0009); \
               Xmip asks no second factor of its own.",
        action: "Require the second factor where the operator's identity is held: the operator \
                 certificate's key in a smart card or the TPM, unlocked by a PIN (ADR-0034), or \
                 a sign-in with a second factor to the account the process runs as.",
    },
];

impl Regulation for Pdl {
    fn name(&self) -> &'static str {
        "PDL"
    }

    fn title(&self) -> &'static str {
        "Patientdatalagen (SFS 2008:355), Sweden's Patient Data Act, with Socialstyrelsen's \
         HSLF-FS 2016:40"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

/// Access granted by need: Xmip grants a role for a node as a whole.
struct AccessByNeed;

impl Requirement for AccessByNeed {
    fn name(&self) -> &'static str {
        "Access granted by need"
    }

    fn citation(&self) -> &'static str {
        "4 kap. 2 § PDL"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let behind = installation
            .configuration()
            .operate
            .iter()
            .flat_map(|operate| {
                [
                    ("operate.observers", &operate.observers),
                    ("operate.operators", &operate.operators),
                    ("operate.developers", &operate.developers),
                ]
            })
            .filter(|(_, named)| !named.is_empty())
            .map(|(key, named)| Behind::setting(key, named.join(", ")))
            .collect();
        Finding::gap(
            "Each caller holding a role on this node is named in [operate], and a role is \
             granted for the node as a whole, never by Stream or by patient.",
            behind,
            vec![
                Action::outside(
                    "Name in [operate] only the people and programs whose work needs a role, \
                     under the care provider's conditions for granting access.",
                ),
                Action::outside(
                    "Place the flows carrying patient data on nodes of their own, whose \
                     [operate] names only those whose work needs those flows.",
                ),
            ],
        )
    }
}

/// Access logged: the audit records it, and names no patient.
struct AccessLogged;

impl Requirement for AccessLogged {
    fn name(&self) -> &'static str {
        "Access logged"
    }

    fn citation(&self) -> &'static str {
        "4 kap. 3 § PDL; 4 kap. 9 och 9 a §§ HSLF-FS 2016:40"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            "Every Xmip program audits what it does, a command with the user who gave it, each \
             record chained to the one before it (ADR-0062, ADR-0070), so a reading through \
             Xmip is logged. No record names the patient whose data was read, as 4 kap. 9 a § \
             HSLF-FS 2016:40 asks: which Streams carry patient data is not said in a node's \
             configuration.",
            audit_storage(installation),
            vec![Action::outside(PATIENT_OUTSIDE)],
        )
    }
}

/// Access checked: the care provider's checks, over an audit a node keeps
/// and reads no retention window for.
struct AccessChecked;

impl Requirement for AccessChecked {
    fn name(&self) -> &'static str {
        "Access checked systematically and repeatedly"
    }

    fn citation(&self) -> &'static str {
        "4 kap. 3 § PDL; 4 kap. 9 b § HSLF-FS 2016:40"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            format!(
                "Every surface reads the audit and verifies its chain (ADR-0070), as the checks \
                 need. Making the checks, by samples and wherever access no one was granted is \
                 suspected, and documenting them, is the care provider's, outside Xmip, and \
                 4 kap. 9 b § asks the logs kept at least five years. {NO_RETENTION_SAID}"
            ),
            audit_storage(installation),
            vec![
                Action::outside(
                    "Check the audit systematically and repeatedly, by samples and wherever \
                     access no one was granted is suspected, and document each check.",
                ),
                Action::outside(RETENTION_OUTSIDE),
            ],
        )
    }
}

#[cfg(test)]
mod tests;
