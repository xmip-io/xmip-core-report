//! The e-Evidence Regulation, Regulation (EU) 2023/1543, with Directive
//! (EU) 2023/1544, in application since 2026-08-18 in every member state
//! but Denmark (ADR-0072, amendment 2026-12-08).
//!
//! A judicial authority of a member state orders a service provider
//! offering services in the Union to produce (a European Production Order)
//! or preserve (a European Preservation Order) electronic evidence,
//! regardless of the location of the data (Article 1(1)). Its duties fall
//! on service providers, never on the installation; what the Quest probes
//! is the installation's exposure to it, through the four requirements of
//! [`crate::exposure`], each cited here.

use crate::exposure::{Exposure, Reach};
use crate::regulation::{Regulation, Requirement};

/// The e-Evidence Regulation.
#[derive(Clone, Copy, Debug)]
pub struct EEvidence;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "Article 1(1) and Article 3, points (3) and (8)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Article 1(1); recital 20",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "Article 1(1) and Article 3, point (3)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Article 1(1)",
    },
];

impl Regulation for EEvidence {
    fn name(&self) -> &'static str {
        "e-Evidence"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) 2023/1543 on European Production Orders and European Preservation \
         Orders for electronic evidence, with Directive (EU) 2023/1544"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}
