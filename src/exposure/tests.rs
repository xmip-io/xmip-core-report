use std::assert_matches;

use xcore::settings::Applies;

use crate::finding::{Action, Behind, Finding, State};
use crate::fixture::{Composed, LOCATIONS};
use crate::quest::AtRest;

/// The regulations that ask the four, each with the words its title holds.
const EXPOSED: [(&str, &str); 3] = [
    ("CLOUD Act", "2713"),
    ("e-Evidence", "2023/1543"),
    ("Data Act", "2023/2854"),
];

const KEPT: &str = "Where what Xmip keeps is kept";
const KEYS: &str = "Who holds the keys";
const SENT: &str = "Where Messages are sent";
const UNASKED: &str = "Nothing sent unasked";

/// What each of the three finds of `composed` for the requirement `name`:
/// the same, since the probe is one.
fn found<'c>(composed: &'c Composed, name: &str) -> Finding<'c> {
    let mut each = EXPOSED.iter().map(|(regulation, _)| {
        composed
            .probed_by(regulation)
            .into_requirement(name)
            .expect("an exposure requirement")
            .finding
    });
    let first = each.next().expect("three");
    assert!(each.all(|other| other == first), "{name}: one probe");
    first
}

#[test]
fn the_three_ask_the_same_four_each_citing_its_own() {
    let mut cited = Vec::new();
    for (regulation, titled) in EXPOSED {
        let composed = Composed::of(LOCATIONS);
        let probed = composed.probed_by(regulation);
        assert_eq!(probed.regulation(), regulation);
        assert!(probed.title().contains(titled), "{}", probed.title());
        let rows: Vec<_> = probed.rows().collect();
        assert_eq!(
            rows.iter().map(|row| row.name).collect::<Vec<_>>(),
            [KEPT, KEYS, SENT, UNASKED]
        );
        cited.push(
            rows.iter()
                .map(|row| row.citation.to_string())
                .collect::<Vec<_>>(),
        );
    }
    assert!(cited[0][0].starts_with("18 U.S.C."), "{:?}", cited[0]);
    assert!(
        cited[1]
            .iter()
            .all(|citation| citation.starts_with("Article 1(1)"))
    );
    assert!(
        cited[2]
            .iter()
            .all(|citation| citation.starts_with("Article 32"))
    );
}

#[test]
fn what_the_node_keeps_itself_is_evidence_of_where_and_whose_keys() {
    let composed = Composed::of("[store]\nkey_store = \"xmip-core-secret-file\"\n");
    let kept = found(&composed, KEPT);
    assert_eq!(kept.state(), State::Evidence);
    assert!(
        kept.says().contains("runtime, administration, audit"),
        "{}",
        kept.says()
    );
    assert_eq!(kept.behind(), []);
    assert_eq!(kept.actions(), []);
    let keys = found(&composed, KEYS);
    assert_eq!(keys.state(), State::Evidence);
    assert_eq!(
        keys.behind(),
        [Behind::setting("store.key_store", "xmip-core-secret-file")]
    );
    assert_eq!(keys.actions(), []);
}

#[test]
fn what_the_listed_storage_nodes_keep_is_evidence_naming_them_and_no_keys_here() {
    let composed = Composed::of("[storage]\nnodes = [\"storage-1.example:7443\"]\n")
        .kept("runtime", AtRest::StorageNodes)
        .kept("administration", AtRest::StorageNodes)
        .kept("audit", AtRest::StorageNodes);
    let nodes = Behind::setting("storage.nodes", "storage-1.example:7443");
    let kept = found(&composed, KEPT);
    assert_eq!(kept.state(), State::Evidence);
    assert_eq!(kept.behind(), std::slice::from_ref(&nodes));
    let keys = found(&composed, KEYS);
    assert_eq!(keys.state(), State::NotApplicable);
    assert_eq!(keys.behind(), [nodes]);
}

#[test]
fn a_database_server_is_a_gap_closed_outside_xmip_for_where_and_for_keys() {
    let composed = Composed::of(
        "[runtime]\nstorage = \"postgresql\"\nconnection = \"host=db-1 dbname=xmip_runtime\"\n",
    )
    .kept("runtime", AtRest::Server("postgresql"));
    for name in [KEPT, KEYS] {
        let finding = found(&composed, name);
        assert_eq!(finding.state(), State::Gap, "{name}");
        assert_eq!(
            finding.behind(),
            [Behind::setting("runtime.storage", "postgresql")],
            "{name}"
        );
        assert_matches!(finding.actions(), [Action::Outside { .. }], "{name}");
    }
}

#[test]
fn each_send_location_is_a_gap_its_partys_agreement_closes() {
    let composed = Composed::of(LOCATIONS);
    let sent = found(&composed, SENT);
    assert_eq!(sent.state(), State::Gap);
    assert_eq!(sent.behind(), [Behind::location(Applies::Send, "out")]);
    let [Action::Outside { says }] = sent.actions() else {
        panic!("one action, outside Xmip");
    };
    assert!(says.contains("jurisdiction"), "{says}");
}

#[test]
fn a_node_sending_nothing_has_no_destination_to_probe() {
    let receiving = "[[receive_locations]]\nname = \"in\"\naddress = \"https://h/in\"\n";
    let composed = Composed::of(receiving);
    let sent = found(&composed, SENT);
    assert_eq!(sent.state(), State::NotApplicable);
    assert_eq!(sent.behind(), []);
}

#[test]
fn nothing_sent_unasked_is_evidence_resting_on_the_offline_record() {
    for composed in [Composed::of(""), Composed::of(LOCATIONS)] {
        let unasked = found(&composed, UNASKED);
        assert_eq!(unasked.state(), State::Evidence);
        assert_eq!(unasked.behind(), [Behind::Record("ADR-0045")]);
        assert_eq!(unasked.actions(), []);
    }
}
