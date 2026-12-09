//! The CLOUD Act, the Clarifying Lawful Overseas Use of Data Act: Division
//! V of Public Law 115-141, 2018 (ADR-0072, amendment 2026-12-08).
//!
//! It has a provider of electronic communication service or remote
//! computing service disclose what is in its possession, custody, or
//! control, whether it is located within or outside of the United States
//! (18 U.S.C. § 2713). Its duties fall on providers, never on the
//! installation; what the Quest probes is the installation's exposure to
//! it, through the four requirements of [`crate::exposure`], each cited
//! here.

use crate::exposure::{Exposure, Reach};
use crate::regulation::{Regulation, Requirement};

/// The CLOUD Act.
#[derive(Clone, Copy, Debug)]
pub struct CloudAct;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "18 U.S.C. § 2713 and § 2711(2)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "18 U.S.C. § 2713",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "18 U.S.C. § 2713 and § 2510(15)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "18 U.S.C. § 2713",
    },
];

impl Regulation for CloudAct {
    fn name(&self) -> &'static str {
        "CLOUD Act"
    }

    fn title(&self) -> &'static str {
        "The Clarifying Lawful Overseas Use of Data Act, Division V of Public Law 115-141 \
         (2018), 18 U.S.C. § 2713"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}
