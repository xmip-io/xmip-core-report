#![forbid(unsafe_code)]
//! What a Report presents, and the Quests that probe for it (ADR-0072).
//!
//! A [`ReportRecord`] is a typed record a [`ReportDataSink`] receives. A
//! [`quest::Quest`] probes an [`quest::Installation`] for data a Report
//! presents; the first is the Regulation Quest ([`regulation`]), its
//! regulation a parameter: GDPR ([`gdpr`]), PDL ([`pdl`]), the CLOUD Act
//! ([`cloud_act`]), e-Evidence ([`e_evidence`]), the Data Act
//! ([`data_act`]) and the AI Act ([`ai_act`]). Requirements more than one
//! regulation asks are probed once: [`exposure`], [`encryption_in_transit`]
//! and [`outside`], reading what is kept where from [`kept`]. Every Report
//! is in one list, [`catalog::Reports`], each saying whether it presents
//! data that already exists or what a Quest probes first, and [`answer`]
//! answers the list and one Report opened as `xmip_operate.h` section 25
//! says (ADR-0072, amendment 2026-11-10), every opened Report's levels in
//! one shape, [`sheet`] (amendment 2026-12-09). A Report reading a
//! cluster's file whole is a [`whole::Whole`]; the Security, Resilience and
//! Dependency Reports are each a module of its own,
//! `xmip-core-report-<leaf>`, which the runtime lists among Xmip's own.

pub mod ai_act;
pub mod answer;
pub mod catalog;
pub mod cloud_act;
pub mod data_act;
pub mod e_evidence;
pub mod encryption_in_transit;
pub mod exposure;
pub mod finding;
// An installation as a test composes it: this crate's tests and, under
// `test-support`, a Report module's.
#[cfg(any(test, feature = "test-support"))]
pub mod fixture;
pub mod gdpr;
pub mod kept;
pub mod outside;
pub mod pdl;
pub mod quest;
pub mod regulation;
pub mod sentence;
pub mod sheet;
pub mod whole;

pub use catalog::{Data, Kind, LastProbes, Probe, Report, Reports};
pub use finding::{Action, Behind, Finding, State};
pub use quest::{AtRest, Installation, Quest, Wire};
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
