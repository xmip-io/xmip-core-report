//! The Data Act, Regulation (EU) 2023/2854, its Chapter VII: unlawful
//! international governmental access and transfer of non-personal data, in
//! application since 2025-09-12 (ADR-0072, amendment 2026-12-08).
//!
//! A provider of data processing services takes every adequate measure to
//! prevent a third country's governmental access to non-personal data held
//! in the Union where it would conflict with Union or national law, and a
//! third country's order is recognized only under an international
//! agreement (Article 32(1) and (2)). Its duties fall on providers, never
//! on the installation; what the Quest probes is where a provider stands
//! between the installation and such an order, through the four
//! requirements of [`crate::exposure`], each cited here. Personal data is
//! GDPR's Article 48.

use crate::exposure::{Exposure, Reach};
use crate::regulation::{Regulation, Requirement};

/// The Data Act's Chapter VII.
#[derive(Clone, Copy, Debug)]
pub struct DataAct;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "Article 32(1) and Article 2, point (8)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Article 32(1); recital 102",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "Article 32(1) and (2)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Article 32(1)",
    },
];

impl Regulation for DataAct {
    fn name(&self) -> &'static str {
        "Data Act"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) 2023/2854, the Data Act, Chapter VII: unlawful international \
         governmental access and transfer of non-personal data"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}
