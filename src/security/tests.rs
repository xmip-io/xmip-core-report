use configure::fixture::test_cluster;
use configure::placed::Placed;
use configure::placed::running::runs;
use xcore::Mechanism;
use xcore::mechanism::stand_in;

use super::*;
use crate::catalog::Probe;
use crate::finding::State;
use crate::fixture::Composed;

fn linked() -> Vec<Mechanism> {
    vec![stand_in::mutual_tls(), stand_in::api_key()]
}

/// The Reference Environment binds none of its work by hand: a node
/// running a Receive Location or a Send Port is a gap closed by binding
/// it, and one running none of them runs nothing that holds a context.
#[test]
fn work_placed_is_a_gap_its_binding_closes() {
    let cluster = test_cluster();
    let rows = rows(&cluster.text, &linked()).expect("reads");
    let runs = runs(&cluster.text).expect("reads");
    assert_eq!(rows.len(), cluster.nodes.len());
    for found in &rows {
        let node = &found.name;
        let located = runs
            .on(node)
            .any(|one| one.placement.placed != Placed::Process);
        if located {
            assert_eq!(found.state, State::Gap.words(), "{node}: {}", found.says);
            assert!(found.says.contains("is placed"), "{}", found.says);
            assert!(matches!(
                found.actions.as_slice(),
                [Action::Configure { setting, .. }] if setting == "applications"
            ));
        } else {
            assert_eq!(found.state, State::NotApplicable.words(), "{node}");
        }
        assert_eq!(found.detail, "none read");
    }
}

/// Bound work: two contexts in one node's Host Service, a gap under
/// clause 3, and clause 4 said of the `highAssurance` one; one context
/// alone on the next node, evidence.
#[test]
fn contexts_sharing_a_host_service_are_a_gap_and_one_alone_is_evidence() {
    let cluster = test_cluster();
    let [one, two] = [0, 1].map(|place| cluster.node(place).name.clone());
    let receive = |name: &str, node: &str, mechanism: &str| {
        format!(
            "[[applications.receive_locations]]\nname = \"{name}\"\nnode = \"{node}\"\n\
             address = \"/in/{name}\"\naccept = {{ mechanism = [\"{mechanism}\"] }}\n"
        )
    };
    let text = format!(
        "[nodes.{one}]\nroles = \"receiving\"\n[nodes.{two}]\nroles = \"receiving\"\n\
         [[applications]]\nname = \"Orders\"\n{}{}{}",
        receive("From A", &one, "mutual-tls"),
        receive("From B", &one, "api-key"),
        receive("From C", &two, "mutual-tls"),
    );
    let rows = rows(&text, &linked()).expect("reads");
    let found = &rows[0];
    assert_eq!(found.name, one);
    assert_eq!(found.detail, "highAssurance, sharedSecret");
    assert_eq!(found.state, State::Gap.words());
    assert!(found.says.contains("Clause 3"), "{}", found.says);
    assert!(found.says.contains("Clause 4"), "{}", found.says);
    let alone = &rows[1];
    assert_eq!(alone.state, State::Evidence.words(), "{}", alone.says);
    assert!(alone.says.contains("'From C'"), "{}", alone.says);
}

/// Opened, it answers as every opened Report does, a row per node of the
/// cluster's file, with the mechanisms the installation's program links.
#[test]
fn opened_it_answers_a_row_per_node_of_the_cluster_s_file() {
    let cluster = test_cluster();
    let whole = Composed::cluster(&cluster.text);
    let answer = REPORT.open(&whole, None, None).expect("opens");
    assert_eq!(answer["detail"], "identity classes");
    let rows = answer["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), cluster.nodes.len());
    let first = cluster.node(0).name.clone();
    let full = REPORT
        .open(&whole, None, Some(&first))
        .expect("opens a node");
    assert_eq!(full["full"]["name"], first.as_str());
    assert_eq!(full["full"]["behind"][0]["record"], "ADR-0022");
}
