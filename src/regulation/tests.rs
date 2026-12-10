use serde_json::json;

use crate::finding::{Finding, State};
use crate::fixture::{Composed, Sample, held_to_its_words};
use crate::quest::{Installation, Quest};
use crate::regulation::{Regulation, RegulationQuest, Regulations, Requirement, answered};

/// A regulation a module adds: one requirement, not applicable anywhere.
struct Added;

struct Nowhere;

impl Requirement for Nowhere {
    fn name(&self) -> &'static str {
        "Nowhere"
    }

    fn citation(&self) -> &'static str {
        "Article 1"
    }

    fn probe<'a>(&'a self, _: &'a dyn Installation) -> Finding<'a> {
        Finding::not_applicable("asks nothing of a node", Vec::new())
    }
}

impl Regulation for Added {
    fn name(&self) -> &'static str {
        "Added"
    }

    fn title(&self) -> &'static str {
        "A regulation a module adds"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        &[&Nowhere]
    }
}

#[test]
fn a_module_adds_a_regulation_and_the_quest_takes_it_by_name() {
    let regulations = Regulations::default()
        .with(Box::new(Sample))
        .and_then(|held| held.with(Box::new(Added)))
        .expect("added");
    assert_eq!(regulations.names().collect::<Vec<_>>(), ["Sample", "Added"]);
    let quest = RegulationQuest::of(&regulations, "Added").expect("held");
    assert_eq!(quest.name(), "Regulation");
    let composed = Composed::of("");
    let probed = quest.probe(&composed);
    assert_eq!(probed.tally().not_applicable, 1);
    let rows: Vec<_> = probed.rows().collect();
    assert_eq!(rows[0].state, State::NotApplicable);
    assert_eq!(
        probed.requirement("Nowhere").expect("found").finding.says(),
        "asks nothing of a node"
    );
    assert!(probed.requirement("Elsewhere").is_none());
}

#[test]
fn a_second_regulation_of_one_name_is_refused() {
    let refused = Regulations::default()
        .with(Box::new(Added))
        .and_then(|held| held.with(Box::new(Added)))
        .expect_err("refused");
    assert!(refused.contains("'Added'"), "{refused}");
}

#[test]
fn the_report_answers_its_tally_in_the_states_words_and_the_citation_as_detail() {
    let regulations = Regulations::default().with(Box::new(Added)).expect("added");
    let composed = Composed::of("");
    let probed = RegulationQuest::of(&regulations, "Added")
        .expect("held")
        .probe(&composed);
    let found = answered(probed.clone(), Some("Nowhere")).expect("answered");
    assert_eq!(
        found["tally"],
        json!([
            { "state": "evidence", "count": 0 },
            { "state": "gap", "count": 0 },
            { "state": "not applicable", "count": 1 },
        ])
    );
    assert_eq!(found["detail"], "citation");
    assert_eq!(found["full"]["state"], "not applicable");
    assert_eq!(found["rows"][0]["detail"], found["full"]["detail"]);
    let refused = answered(probed, Some("Elsewhere")).expect_err("no such row");
    assert!(
        refused.starts_with("no requirement is named 'Elsewhere'; there are: Nowhere"),
        "{refused}"
    );
}

#[test]
fn a_regulation_a_module_adds_is_held_to_its_words() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(Sample))
            .and_then(|held| held.with(Box::new(Added)))
            .expect("held"),
    );
}

#[test]
fn a_regulation_held_after_another_is_refused_by_a_name_taken() {
    let mut regulations = Regulations::default();
    regulations.hold(Box::new(Added)).expect("held");
    let refused = regulations.hold(Box::new(Added)).expect_err("refused");
    assert!(refused.contains("'Added'"), "{refused}");
    assert_eq!(regulations.names().collect::<Vec<_>>(), ["Added"]);
}

#[test]
fn an_unknown_regulation_is_refused_naming_those_there_are() {
    let regulations = Regulations::default().with(Box::new(Sample)).expect("held");
    let refused = RegulationQuest::of(&regulations, "HIPAA").expect_err("refused");
    assert!(
        refused.contains("'HIPAA'") && refused.contains("Sample"),
        "{refused}"
    );
}
