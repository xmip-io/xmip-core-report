use serde_json::json;

use crate::finding::{Finding, State};
use crate::fixture::{Composed, LOCATIONS};
use crate::quest::{AtRest, Installation, Quest};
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
    let regulations = Regulations::standard()
        .with(Box::new(Added))
        .expect("added");
    assert_eq!(
        regulations.names().collect::<Vec<_>>(),
        [
            "GDPR",
            "PDL",
            "CLOUD Act",
            "e-Evidence",
            "Data Act",
            "AI Act",
            "Added"
        ]
    );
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
    let regulations = Regulations::standard()
        .with(Box::new(Added))
        .expect("added");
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
fn nothing_any_standard_regulation_says_judges_it() {
    let regulations = Regulations::standard();
    let installations = [
        Composed::of(LOCATIONS),
        Composed::of("").kept("runtime", AtRest::Server("postgresql")),
        Composed::of("[audit]\nstorage = \"sqlite\"\nconnection = \"a.sqlite\"\n")
            .kept("runtime", AtRest::StorageNodes),
    ];
    for name in regulations.names() {
        let regulation = regulations.named(name).expect("held");
        let mut words = vec![regulation.title().to_string()];
        for installation in &installations {
            let probed = installation.probed_by(name);
            for found in probed.rows().filter_map(|row| probed.requirement(row.name)) {
                words.push(found.name.to_owned());
                words.push(found.finding.says().to_string());
                words.extend(
                    found
                        .finding
                        .actions()
                        .iter()
                        .map(|action| format!("{action:?}")),
                );
            }
        }
        // Compliant, conformant and certified, in each of their forms; an
        // operator certificate is a secret, not a verdict. And what is
        // presented says what Xmip does, never what it will (the owner,
        // 2026-12-09): no "not yet", no "cannot yet".
        for said in words {
            let lower = said.to_lowercase();
            for verdict in ["complian", "conform", "certifie", "certification"] {
                assert!(!lower.contains(verdict), "{name}: '{said}' judges");
            }
            for promise in ["not yet", "cannot yet", "yet available"] {
                assert!(!lower.contains(promise), "{name}: '{said}' promises");
            }
        }
    }
}

#[test]
fn every_standard_regulation_names_each_requirement_once_and_cites_it() {
    let regulations = Regulations::standard();
    let composed = Composed::of(LOCATIONS);
    for name in regulations.names() {
        let probed = composed.probed_by(name);
        let rows: Vec<_> = probed.rows().collect();
        assert!(!rows.is_empty(), "{name}");
        assert!(rows.iter().all(|row| !row.citation.is_empty()), "{name}");
        let mut named: Vec<&str> = rows.iter().map(|row| row.name).collect();
        named.sort_unstable();
        named.dedup();
        assert_eq!(named.len(), rows.len(), "{name}: a name is unique");
    }
}

#[test]
fn an_unknown_regulation_is_refused_naming_those_there_are() {
    let regulations = Regulations::standard();
    let refused = RegulationQuest::of(&regulations, "NIS2").expect_err("refused");
    assert!(
        refused.contains("'NIS2'") && refused.contains("GDPR"),
        "{refused}"
    );
}
