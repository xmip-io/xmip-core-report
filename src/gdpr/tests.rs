use std::assert_matches;

use xcore::settings::Applies;

use crate::finding::{Action, Behind, State};
use crate::fixture::{Composed, LOCATIONS};
use crate::quest::{AtRest, Wire};
use crate::regulation::{Found, Probed, Tally};

fn found<'p>(probed: &'p Probed<'_>, name: &str) -> &'p Found<'p> {
    probed.requirement(name).expect("a GDPR requirement")
}

#[test]
fn every_requirement_cites_its_article_and_reads_at_three_levels() {
    let composed = Composed::of(LOCATIONS)
        .wire("in", Wire::Encrypted)
        .wire("out", Wire::Encrypted);
    let probed = composed.probed();
    assert_eq!(probed.regulation(), "GDPR");
    assert!(probed.title().contains("2016/679"));
    let rows: Vec<_> = probed.rows().collect();
    assert_eq!(rows.len(), 9);
    assert!(rows.iter().all(|row| row.citation.contains("Article")));
    let tally = probed.tally();
    assert_eq!(
        tally,
        Tally {
            evidence: 3,
            gap: 6,
            not_applicable: 0,
        }
    );
    let named: Vec<&str> = rows.iter().map(|row| row.name).collect();
    let mut unique = named.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), named.len(), "a name is unique: {named:?}");
}

#[test]
fn what_a_configuration_says_nothing_of_is_a_gap_closed_outside_xmip_today() {
    let composed = Composed::of("");
    let probed = composed.probed();
    for name in [
        "Data minimization in logs and traces",
        "Storage limitation",
        "Right of access",
        "Right to erasure",
        "Records of processing activities",
        "Transfers outside the European Union",
    ] {
        let found = found(&probed, name);
        assert_eq!(found.finding.state(), State::Gap, "{name}");
        let [Action::Outside { says }] = found.finding.actions() else {
            panic!("{name}: one action, done outside Xmip");
        };
        assert!(says.ends_with('.'), "{says}");
    }
}

#[test]
fn records_sealed_on_the_node_are_evidence_naming_the_key_store() {
    let composed = Composed::of("[store]\nkey_store = \"xmip-core-secret-file\"\n");
    let probed = composed.probed();
    let found = found(&probed, "Encryption at rest");
    assert_eq!(found.finding.state(), State::Evidence);
    assert!(
        found
            .finding
            .says()
            .contains("runtime, administration, audit")
    );
    assert_eq!(
        found.finding.behind(),
        [Behind::setting("store.key_store", "xmip-core-secret-file")]
    );
    assert_eq!(found.finding.actions(), []);
}

#[test]
fn a_database_server_is_a_gap_closed_outside_xmip() {
    let composed = Composed::of(
        "[runtime]\nstorage = \"postgresql\"\nconnection = \"host=db-1 dbname=xmip_runtime\"\n",
    )
    .kept("runtime", AtRest::Server("postgresql"));
    let probed = composed.probed();
    let found = found(&probed, "Encryption at rest");
    assert_eq!(found.finding.state(), State::Gap);
    assert_eq!(
        found.finding.behind(),
        [Behind::setting("runtime.storage", "postgresql")]
    );
    assert_matches!(found.finding.actions(), [Action::Outside { .. }]);
}

#[test]
fn a_node_keeping_nothing_has_no_encryption_at_rest_of_its_own() {
    let composed = Composed::of("[storage]\nnodes = [\"storage-1.example:7443\"]\n")
        .kept("runtime", AtRest::StorageNodes)
        .kept("administration", AtRest::StorageNodes)
        .kept("audit", AtRest::StorageNodes);
    let probed = composed.probed();
    let found = found(&probed, "Encryption at rest");
    assert_eq!(found.finding.state(), State::NotApplicable);
    assert_eq!(
        found.finding.behind(),
        [Behind::setting("storage.nodes", "storage-1.example:7443")]
    );
}

#[test]
fn every_location_encrypted_is_evidence_naming_each() {
    let composed = Composed::of(LOCATIONS)
        .wire("in", Wire::Encrypted)
        .wire("out", Wire::Encrypted);
    let probed = composed.probed();
    let found = found(&probed, "Encryption in transit");
    assert_eq!(found.finding.state(), State::Evidence);
    assert_eq!(
        found.finding.behind(),
        [
            Behind::location(Applies::Receive, "in"),
            Behind::location(Applies::Send, "out"),
        ]
    );
}

#[test]
fn a_plain_or_undeclared_wire_is_a_gap_with_its_actions() {
    let composed = Composed::of(LOCATIONS).wire("in", Wire::Plain);
    let probed = composed.probed();
    let found = found(&probed, "Encryption in transit");
    assert_eq!(found.finding.state(), State::Gap);
    assert_eq!(found.finding.behind().len(), 2);
    let [Action::Configure { setting, .. }, Action::Outside { says }] = found.finding.actions()
    else {
        panic!("a change for the plain one, a check outside Xmip for the undeclared");
    };
    assert_eq!(setting, "receive_locations.in");
    assert!(says.contains("out"), "{says}");
}

#[test]
fn a_node_without_locations_has_no_wire_to_probe() {
    let composed = Composed::of("");
    let probed = composed.probed();
    let found = found(&probed, "Encryption in transit");
    assert_eq!(found.finding.state(), State::NotApplicable);
}

#[test]
fn the_audit_is_evidence_naming_where_it_is_kept() {
    let composed = Composed::of(
        "[audit]\nstorage = \"sqlite\"\nconnection = \"D:/Xmip/data/storage/audit.sqlite\"\n",
    );
    let probed = composed.probed();
    let found = found(&probed, "Accountability: the audit");
    assert_eq!(found.finding.state(), State::Evidence);
    assert_eq!(
        found.finding.behind(),
        [Behind::setting("audit.storage", "sqlite")]
    );
}
