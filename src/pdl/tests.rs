use std::assert_matches;

use crate::finding::{Action, Behind, Finding, State};
use crate::fixture::{Composed, LOCATIONS};
use crate::kept::NO_RETENTION_WINDOW;
use crate::quest::Wire;
use crate::regulation::Tally;

const AUDITED: &str = "[audit]\nstorage = \"sqlite\"\nconnection = \"a.sqlite\"\n";

fn found(composed: &Composed, name: &str) -> Finding {
    composed
        .probed_by("PDL")
        .requirement(name)
        .expect("a PDL requirement")
        .finding
        .clone()
}

fn not_yet(action: &Action) -> &str {
    let Action::NotYetAvailable { says } = action else {
        panic!("not yet available: {action:?}");
    };
    says
}

#[test]
fn every_requirement_is_named_in_english_and_cited_in_the_swedish_form() {
    let probed = Composed::of(LOCATIONS)
        .wire("in", Wire::Encrypted)
        .wire("out", Wire::Encrypted)
        .probed_by("PDL");
    assert_eq!(probed.regulation(), "PDL");
    assert!(probed.title().contains("SFS 2008:355"));
    let rows: Vec<_> = probed.rows().collect();
    assert_eq!(rows.len(), 6);
    assert!(
        rows.iter()
            .all(|row| row.citation.contains("kap.") && row.citation.contains('§'))
    );
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 1,
            gap: 5,
            not_applicable: 0,
        }
    );
}

#[test]
fn access_by_need_names_each_role_granted_for_the_node_as_a_whole() {
    let operate = "[operate]\nobservers = [\"care-desk\"]\noperators = [\"ops-1\", \"ops-2\"]\n";
    let need = found(&Composed::of(operate), "Access granted by need");
    assert_eq!(need.state(), State::Gap);
    assert_eq!(
        need.behind(),
        [
            Behind::setting("operate.observers", "care-desk"),
            Behind::setting("operate.operators", "ops-1, ops-2"),
        ]
    );
    let [Action::Outside { .. }, limited] = need.actions() else {
        panic!("outside Xmip, then not yet available");
    };
    assert!(not_yet(limited).ends_with("not yet available in Xmip."));
    assert_eq!(
        found(&Composed::of(""), "Access granted by need").behind(),
        []
    );
}

#[test]
fn access_is_logged_by_the_audit_which_cannot_name_the_patient_yet() {
    let logged = found(&Composed::of(AUDITED), "Access logged");
    assert_eq!(logged.state(), State::Gap);
    assert_eq!(
        logged.behind(),
        [Behind::setting("audit.storage", "sqlite")]
    );
    let [one] = logged.actions() else {
        panic!("one action");
    };
    assert!(not_yet(one).contains("patient"), "{one:?}");
}

#[test]
fn the_checks_are_the_care_providers_and_the_five_years_not_yet_said() {
    let checked = found(
        &Composed::of(AUDITED),
        "Access checked systematically and repeatedly",
    );
    assert_eq!(checked.state(), State::Gap);
    assert!(checked.says().contains("five years"), "{}", checked.says());
    assert_eq!(
        checked.behind(),
        [Behind::setting("audit.storage", "sqlite")]
    );
    let [Action::Outside { .. }, window] = checked.actions() else {
        panic!("outside Xmip, then not yet available");
    };
    assert_eq!(not_yet(window), NO_RETENTION_WINDOW);
}

#[test]
fn what_xmip_cannot_support_yet_is_a_gap_that_says_so() {
    let composed = Composed::of(LOCATIONS);
    for name in [
        "A patient told who accessed their data",
        "Multifactor authentication",
    ] {
        let finding = found(&composed, name);
        assert_eq!(finding.state(), State::Gap, "{name}");
        let [one] = finding.actions() else {
            panic!("{name}: one action");
        };
        assert!(
            not_yet(one).ends_with("not yet available in Xmip."),
            "{name}"
        );
    }
}

#[test]
fn encryption_in_transit_is_the_one_probe_cited_from_the_regulations() {
    let probed = Composed::of(LOCATIONS)
        .wire("in", Wire::Encrypted)
        .wire("out", Wire::Encrypted)
        .probed_by("PDL");
    let transit = probed.requirement("Encryption in transit").expect("held");
    assert_eq!(transit.citation, "3 kap. 15 § 1 HSLF-FS 2016:40");
    assert_eq!(transit.finding.state(), State::Evidence);
    let plain = found(
        &Composed::of(LOCATIONS).wire("in", Wire::Plain),
        "Encryption in transit",
    );
    assert_eq!(plain.state(), State::Gap);
    assert_matches!(
        plain.actions(),
        [Action::Configure { .. }, Action::NotYetAvailable { .. }]
    );
    let none = found(&Composed::of(""), "Encryption in transit");
    assert_eq!(none.state(), State::NotApplicable);
}
