#![forbid(unsafe_code)]
//! What a Report presents, and the Quests that probe for it (ADR-0072).
//!
//! A [`ReportRecord`] is a typed record a [`ReportDataSink`] receives. A
//! [`quest::Quest`] probes an [`quest::Installation`] for data a Report
//! presents; the first is the Regulation Quest ([`regulation`]), its
//! regulation a parameter. Each regulation is a module of its own,
//! xmip-core-report-gdpr and its siblings, and this crate names none of
//! them: whoever composes hands each in (ADR-0072, amendment 2026-12-09).
//! What every regulation module reads is here: the wire
//! ([`encryption_in_transit`]), what is kept where ([`kept`]), who holds a
//! role ([`granted`]) and a requirement a node's configuration says nothing
//! of ([`outside`]). The second is the Firewall & Proxy Quest
//! ([`firewall`]; amendments 2026-12-08 and 2026-12-10): every crossing the
//! cluster's nodes make or accept, open or blocked, by the firewall, the
//! proxy or both, and why, beside what Xmip attempted across each, the
//! crossing opened in full probed through its proxy (ADR-0079). Every
//! Report is in one list, [`catalog::Reports`], composed by whatever lists
//! them, each saying whether it presents data that already exists or what a
//! Quest probes first, and [`answer`] answers the list and one Report
//! opened as `xmip_operate.h` section 25 says (ADR-0072, amendment
//! 2026-11-10), every opened Report's levels in one shape, [`sheet`]
//! (amendment 2026-12-09). Each Report of data that already exists which
//! section 25 reads itself is a module of its own beneath this one —
//! `xmip-core-report-parties`, `-expiring`, `-throughput` and `-capacity`
//! (amendment 2026-12-09) — those of what the running node publishes read
//! through [`published`], and every test, each regulation module's among
//! them, composes its installation with [`fixture`] and holds a
//! regulation's words to the rule there. So are the Security, Resilience
//! and Dependency Reports, a Quest each — `xmip-core-report-security`,
//! `-resilience` and `-application-dependency` — each reading a cluster's
//! file whole through [`whole::Whole`].

pub mod answer;
pub mod catalog;
pub mod encryption_in_transit;
pub mod finding;
pub mod firewall;
pub mod fixture;
pub mod granted;
pub mod kept;
pub mod outside;
pub mod published;
pub mod quest;
pub mod regulation;
pub mod sentence;
pub mod sheet;
pub mod whole;

pub use catalog::{Data, Kind, LastProbes, Listed, Probe, Report, Reports};
pub use finding::{Action, Behind, Finding, State};
pub use firewall::{FirewallQuest, FirewallReport};
pub use quest::{AtRest, HeldCertificate, Installation, Quest, ReadCertificate, Wire};
pub use regulation::{
    Found, Probed, Regulation, RegulationQuest, RegulationReport, Regulations, Requirement, Row,
    Tally,
};
pub use sheet::{Line, Sheet};

use std::collections::BTreeMap;
use xcore::{JourneyId, MessageId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportRecord {
    pub record_type: String,
    pub journey_id: JourneyId,
    pub message_id: Option<MessageId>,
    pub timestamp_unix_nanos: i128,
    pub fields: BTreeMap<String, String>,
}

pub trait ReportDataSink: Send + Sync {
    fn write(&self, record: ReportRecord);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Kept(Mutex<Vec<ReportRecord>>);

    impl ReportDataSink for Kept {
        fn write(&self, record: ReportRecord) {
            if let Ok(mut kept) = self.0.lock() {
                kept.push(record);
            }
        }
    }

    #[test]
    fn a_record_reaches_the_sink_with_its_fields() {
        let kept = Kept(Mutex::new(Vec::new()));
        let record = ReportRecord {
            record_type: "delivery".to_string(),
            journey_id: JourneyId::new(1),
            message_id: Some(MessageId::new(2)),
            timestamp_unix_nanos: 3,
            fields: [("bytes".to_string(), "512".to_string())]
                .into_iter()
                .collect(),
        };
        kept.write(record.clone());
        assert_eq!(kept.0.lock().expect("kept").as_slice(), &[record]);
    }
}
