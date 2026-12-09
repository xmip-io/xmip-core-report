//! The AI Act, Regulation (EU) 2024/1689, as amended by the Digital
//! Omnibus on AI, Regulation (EU) 2026/1744 (ADR-0072, amendment
//! 2026-12-08).
//!
//! Xmip is not an AI system (Article 3, point (1)); an installation is a
//! deployer where it uses one under its authority, and its flows may carry
//! data to and from one. Which Locations reach an AI system, and which carry
//! its output, a node's configuration does not say, so those are gaps the
//! deployer closes outside Xmip today (amendment 2026-12-09), never
//! guessed. What a deployer does outside Xmip — AI literacy, oversight,
//! monitoring — is a gap closed outside Xmip too. Article 26 applies
//! from 2027-12-02 to a high-risk AI system of Annex III and from 2028-08-02
//! to one of Annex I (Article 113, as amended); Article 4 since 2025-02-02;
//! Article 50 since 2026-08-02.

use crate::finding::{Action, Behind, Finding};
use crate::kept::{NO_RETENTION_SAID, RETENTION_OUTSIDE, audit_storage};
use crate::quest::{Installation, locations, sends};
use crate::regulation::{Regulation, Requirement};

/// The AI Act.
#[derive(Clone, Copy, Debug)]
pub struct AiAct;

/// When Article 26 applies, as each of its requirements says.
const ARTICLE_26: &str = "Article 26 applies from 2027-12-02 to a high-risk AI system of \
                          Annex III and from 2028-08-02 to one of Annex I (Article 113, as \
                          amended by Regulation (EU) 2026/1744).";

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Reached,
    &Literacy,
    &Oversight,
    &Monitoring,
    &Logs,
    &Disclosure,
];

impl Regulation for AiAct {
    fn name(&self) -> &'static str {
        "AI Act"
    }

    fn title(&self) -> &'static str {
        "Regulation (EU) 2024/1689, the Artificial Intelligence Act, as amended by Regulation \
         (EU) 2026/1744, the Digital Omnibus on AI"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

/// Which Locations reach an AI system: the deployer's inventory says.
struct Reached;

impl Requirement for Reached {
    fn name(&self) -> &'static str {
        "AI systems the flows reach"
    }

    fn citation(&self) -> &'static str {
        "Article 3, points (1) and (4)"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let behind = Behind::located(locations(installation.configuration()));
        if behind.is_empty() {
            return Finding::not_applicable(
                "The node has no Receive or Send Location: no flow of it reaches an AI system.",
                behind,
            );
        }
        Finding::gap(
            "Whether a Location's far end is an AI system a node's configuration does not say, \
             and Xmip never reads it from an address or a name. Where the organization uses one \
             through a flow, under its own authority, it is that system's deployer.",
            behind,
            vec![Action::outside(
                "List, in the deployer's inventory of AI systems, each Location whose far end is \
                 one, by the name cluster.xmip gives it.",
            )],
        )
    }
}

/// The AI literacy of the people who deal with AI systems: outside Xmip.
struct Literacy;

impl Requirement for Literacy {
    fn name(&self) -> &'static str {
        "AI literacy"
    }

    fn citation(&self) -> &'static str {
        "Article 4, as replaced by Regulation (EU) 2026/1744"
    }

    fn probe<'a>(&'a self, _: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            "Article 4 asks a provider or deployer of an AI system to take measures for the AI \
             literacy of the people who operate and use it on its behalf. Xmip holds no \
             evidence of those measures: they are taken outside Xmip.",
            Vec::new(),
            vec![Action::outside(
                "Where the organization uses an AI system, one its flows reach or an AI agent it \
                 lets read Xmip through xmip mcp, take measures for the AI literacy of the \
                 people dealing with it.",
            )],
        )
    }
}

/// Human oversight: assigned outside Xmip, and a paused Subscription
/// holding a flow's Messages for a person to review.
struct Oversight;

impl Requirement for Oversight {
    fn name(&self) -> &'static str {
        "Human oversight"
    }

    fn citation(&self) -> &'static str {
        "Article 26(2)"
    }

    fn probe<'a>(&'a self, _: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            format!(
                "Article 26(2) asks the deployer of a high-risk AI system to assign its \
                 oversight to people with the competence, training and authority it needs, and \
                 their support, which is done outside Xmip. A paused Subscription holds the \
                 Messages it matches until an Operator resumes it, so a person may review a \
                 flow's Messages before it sends them on. {ARTICLE_26}"
            ),
            Vec::new(),
            vec![
                Action::outside(
                    "Assign oversight of each high-risk AI system the flows reach to people with \
                     the competence, training, authority and support it needs.",
                ),
                Action::outside(
                    "Where a person reviews a flow's Messages before they reach or leave such a \
                     system, have an Operator pause its Subscription, and resume it once they \
                     are reviewed.",
                ),
            ],
        )
    }
}

/// Monitoring the AI system's own operation: the deployer's.
struct Monitoring;

impl Requirement for Monitoring {
    fn name(&self) -> &'static str {
        "Monitoring the AI system"
    }

    fn citation(&self) -> &'static str {
        "Article 26(5)"
    }

    fn probe<'a>(&'a self, _: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            format!(
                "Xmip publishes each Location's health and audits every failure (ADR-0062), so \
                 a flow to or from an AI system that fails is seen. Monitoring the AI system's \
                 own operation by its instructions for use, and informing its provider, is the \
                 deployer's, outside Xmip. {ARTICLE_26}"
            ),
            Vec::new(),
            vec![Action::outside(
                "Monitor each high-risk AI system by its instructions for use, and inform its \
                 provider, its distributor and the market surveillance authority as Article \
                 26(5) says.",
            )],
        )
    }
}

/// The logs a high-risk AI system generates, kept at least six months.
struct Logs;

impl Requirement for Logs {
    fn name(&self) -> &'static str {
        "Logs kept at least six months"
    }

    fn citation(&self) -> &'static str {
        "Article 26(6)"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        Finding::gap(
            format!(
                "Article 26(6) asks the deployer to keep the logs a high-risk AI system \
                 generates, where they are under its control, at least six months. Xmip's audit \
                 records what each flow does, each record chained to the one before it \
                 (ADR-0062, ADR-0070), and a flow may carry the system's logs. \
                 {NO_RETENTION_SAID} {ARTICLE_26}"
            ),
            audit_storage(installation),
            vec![
                Action::outside(RETENTION_OUTSIDE),
                Action::outside(
                    "Keep the logs each high-risk AI system generates, where they are under the \
                     organization's control, at least six months, unless Union or national law \
                     says otherwise.",
                ),
            ],
        )
    }
}

/// Disclosing what an AI system generated, where a flow carries it out.
struct Disclosure;

impl Requirement for Disclosure {
    fn name(&self) -> &'static str {
        "Disclosing generated content"
    }

    fn citation(&self) -> &'static str {
        "Article 50(4)"
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        let behind = Behind::located(sends(installation.configuration()));
        if behind.is_empty() {
            return Finding::not_applicable(
                "The node has no Send Location: no AI system's output leaves it.",
                behind,
            );
        }
        Finding::gap(
            "Where a flow carries content an AI system generated or manipulated, a deep fake or \
             text published to inform the public, Article 50(4) asks its deployer to disclose \
             that it is, since 2026-08-02. Which Send Locations carry such content a node's \
             configuration does not say, and Xmip never guesses it.",
            behind,
            vec![
                Action::outside(
                    "Mark an AI system's output as generated where the system produces it, so \
                     the flows that carry it carry the mark.",
                ),
                Action::outside(
                    "Disclose to the people concerned, at the latest when they first meet it, \
                     that the content is artificially generated or manipulated, as Article 50(4) \
                     and (5) say.",
                ),
            ],
        )
    }
}

#[cfg(test)]
mod tests;
