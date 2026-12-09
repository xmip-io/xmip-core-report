use std::assert_matches;

use xcore::settings::Applies;

use crate::finding::{Action, Behind, Finding, State};
use crate::fixture::{Composed, LOCATIONS};
use crate::kept::RETENTION_OUTSIDE;
use crate::regulation::Tally;

fn found<'c>(composed: &'c Composed, name: &str) -> Finding<'c> {
    composed
        .probed_by("AI Act")
        .into_requirement(name)
        .expect("an AI Act requirement")
        .finding
}

#[test]
fn every_requirement_cites_its_article_and_reads_at_three_levels() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_by("AI Act");
    assert_eq!(probed.regulation(), "AI Act");
    assert!(probed.title().contains("2024/1689") && probed.title().contains("2026/1744"));
    let rows: Vec<_> = probed.rows().collect();
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| row.citation.starts_with("Article")));
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 0,
            gap: 6,
            not_applicable: 0,
        }
    );
    assert_eq!(
        Composed::of("").probed_by("AI Act").tally(),
        Tally {
            evidence: 0,
            gap: 4,
            not_applicable: 2,
        }
    );
}

#[test]
fn which_locations_reach_an_ai_system_is_a_gap_the_deployers_inventory_closes() {
    let composed = Composed::of(LOCATIONS);
    let reached = found(&composed, "AI systems the flows reach");
    assert_eq!(reached.state(), State::Gap);
    assert_eq!(
        reached.behind(),
        [
            Behind::location(Applies::Receive, "in"),
            Behind::location(Applies::Send, "out"),
        ]
    );
    let [Action::Outside { says }] = reached.actions() else {
        panic!("one action, outside Xmip");
    };
    assert!(says.contains("inventory"), "{says}");
}

#[test]
fn a_node_without_locations_reaches_no_ai_system_and_sends_no_output() {
    let composed = Composed::of("");
    for name in ["AI systems the flows reach", "Disclosing generated content"] {
        let finding = found(&composed, name);
        assert_eq!(finding.state(), State::NotApplicable, "{name}");
        assert_eq!(finding.behind(), [], "{name}");
        assert_eq!(finding.actions(), [], "{name}");
    }
}

#[test]
fn what_the_deployer_does_is_a_gap_closed_outside_xmip() {
    let composed = Composed::of("");
    let literacy = found(&composed, "AI literacy");
    assert_eq!(literacy.state(), State::Gap);
    let [Action::Outside { says }] = literacy.actions() else {
        panic!("one action, outside Xmip");
    };
    assert!(says.contains("xmip mcp"), "{says}");
    let monitoring = found(&composed, "Monitoring the AI system");
    assert_eq!(monitoring.state(), State::Gap);
    assert!(
        monitoring.says().contains("2027-12-02"),
        "{}",
        monitoring.says()
    );
    assert_matches!(monitoring.actions(), [Action::Outside { .. }]);
}

#[test]
fn oversight_is_outside_and_a_paused_subscription_holds_messages_for_review() {
    let composed = Composed::of(LOCATIONS);
    let oversight = found(&composed, "Human oversight");
    assert_eq!(oversight.state(), State::Gap);
    assert!(
        oversight.says().contains("2028-08-02"),
        "{}",
        oversight.says()
    );
    let [Action::Outside { .. }, Action::Outside { says }] = oversight.actions() else {
        panic!("two actions, each outside Xmip");
    };
    assert!(says.contains("pause its Subscription"), "{says}");
}

#[test]
fn the_logs_rest_on_the_audit_and_their_window_is_the_retention_schedules() {
    let audited = Composed::of("[audit]\nstorage = \"sqlite\"\nconnection = \"a.sqlite\"\n");
    let logs = found(&audited, "Logs kept at least six months");
    assert_eq!(logs.state(), State::Gap);
    assert_eq!(logs.behind(), [Behind::setting("audit.storage", "sqlite")]);
    let [Action::Outside { says }, Action::Outside { .. }] = logs.actions() else {
        panic!("two actions, each outside Xmip");
    };
    assert_eq!(says, RETENTION_OUTSIDE);
    assert_eq!(
        found(&Composed::of(""), "Logs kept at least six months").behind(),
        []
    );
}

#[test]
fn what_a_send_location_carries_out_is_a_gap_naming_each() {
    let composed = Composed::of(LOCATIONS);
    let disclosure = found(&composed, "Disclosing generated content");
    assert_eq!(disclosure.state(), State::Gap);
    assert_eq!(
        disclosure.behind(),
        [Behind::location(Applies::Send, "out")]
    );
    assert_matches!(
        disclosure.actions(),
        [Action::Outside { .. }, Action::Outside { .. }]
    );
}
