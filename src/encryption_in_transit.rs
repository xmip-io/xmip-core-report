//! Encryption on each Location's wire, probed once for every regulation
//! that asks it: GDPR's Article 32(1)(a), and HSLF-FS 2016:40's 3 kap.
//! 15 § 1, which PDL points to (ADR-0072, amendment 2026-12-08). Each
//! regulation gives it its own citation; the probe is this one.

use crate::finding::{Action, Behind, Finding};
use crate::quest::{Installation, Wire, locations};
use crate::regulation::Requirement;

/// Encryption on each Location's wire, citing `citation`.
#[derive(Clone, Copy, Debug)]
pub struct EncryptionInTransit {
    /// Where the regulation asks it.
    pub citation: &'static str,
}

impl Requirement for EncryptionInTransit {
    fn name(&self) -> &'static str {
        "Encryption in transit"
    }

    fn citation(&self) -> &'static str {
        self.citation
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let bound = match crate::quest::bound(installation.configuration()) {
            Ok(bound) => bound,
            Err(reason) => return Finding::unbound(reason),
        };
        let located = locations(installation.configuration(), &bound);
        if located.is_empty() {
            return Finding::not_applicable(
                "The node has no Receive or Send Location.",
                Vec::new(),
            );
        }
        let mut encrypted = Vec::new();
        let mut open = Vec::new();
        let mut actions = Vec::new();
        let mut undeclared = Vec::new();
        for (side, location) in located {
            let behind = Behind::location(side, location.name.clone());
            match installation.wire(location, side) {
                Wire::Encrypted => encrypted.push(behind),
                Wire::Plain => {
                    actions.push(Action::configure(
                        format!("{}_locations.{}", side.word(), location.name),
                        format!(
                            "Enter '{}' with the address or setting its technology encrypts \
                             with.",
                            location.name
                        ),
                    ));
                    open.push(behind);
                }
                Wire::Undeclared => {
                    undeclared.push(location.name.as_str());
                    open.push(behind);
                }
            }
        }
        if open.is_empty() {
            return Finding::evidence(
                "Every Location's technology declares its wire encrypted.",
                encrypted,
            );
        }
        if !undeclared.is_empty() {
            actions.push(Action::outside(format!(
                "Check that {} reach their far ends encrypted, TLS on the address or a tunnel \
                 such as WireGuard between the machines, and keep the evidence: their \
                 technologies declare nothing of their wire.",
                undeclared.join(", ")
            )));
        }
        Finding::gap(
            "A Location's wire is not declared encrypted.",
            open,
            actions,
        )
    }
}
