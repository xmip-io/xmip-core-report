use serde_json::json;

use super::*;
use crate::answer::{opened, probe_of};
use crate::catalog::Reports;
use crate::fixture::Composed;

mod proxied;

/// The nodes this file's cluster is written with, each found in the test
/// cluster by what it declares (`configure::fixture`): one that receives
/// alone, an operator and a Storage node, and a name the test cluster does
/// not hold.
struct Names {
    cluster: String,
    receiving: String,
    operator: String,
    storage: String,
    absent: String,
}

fn names() -> Names {
    let cluster = configure::fixture::test_cluster();
    let receiving = cluster
        .nodes
        .iter()
        .find(|node| node.roles == ["receiving"])
        .expect("a node that receives alone")
        .name
        .clone();
    let named = |role: &str| cluster.with_role(role).name.clone();
    Names {
        cluster: cluster.name.clone(),
        receiving,
        operator: named("operational"),
        storage: named("storage"),
        absent: cluster.absent(),
    }
}

/// A receiving node behind one opening, an operator and a Storage node.
fn cluster(names: &Names) -> String {
    let Names {
        cluster,
        receiving,
        operator,
        storage,
        ..
    } = names;
    format!(
        r#"
[service]
name = "xmip"
cluster_name = "{cluster}"

[operate]
listen = "0.0.0.0:7401"
certificate = "tls/node.pem"
key = "tls/node.key"
anchors = "tls/anchors.pem"

[storage]
nodes = ["{storage}:7443"]
listen = "0.0.0.0:7443"
certificate = "tls/node.pem"
key = "tls/node.key"
anchors = "tls/anchors.pem"

[nodes.{receiving}]
roles = "receiving"
capabilities = ["firewall-party-a"]

[nodes.{operator}]
roles = "operational"

[nodes.{storage}]
roles = "storage"

[[xmip_applications]]
name = "Trade"

[[xmip_applications.receive_ports]]
name = "Orders"

[[xmip_applications.receive_locations]]
name = "Orders from Party-A"
receive_port = "Orders"
depth = "light"
requires = ["firewall-party-a"]
"#
    )
}

/// Party-A's sender let into the receiving node; a second sender let into
/// a node elsewhere, so the receiving node's crossing from it is closed.
fn firewall(names: &Names) -> String {
    let Names {
        receiving, absent, ..
    } = names;
    format!(
        r#"
[[openings]]
capability = "firewall-party-a"
direction = "inbound"
from = "EXT1"
to = "{receiving}"
protocol = "file"
path = "orders-from-party-a"

[[openings]]
capability = "firewall-party-b"
direction = "inbound"
from = "EXT2"
to = "{absent}"
protocol = "file"
path = "orders-from-party-b"
"#
    )
}

/// What `node` published of one crossing over a path: `attempts`,
/// `refused` of them, the last a day after the epoch.
fn attempted(
    names: &Names,
    node: &str,
    (direction, place): (&str, &str),
    (attempts, refused): (u64, u64),
) -> observe::Crossing {
    observe::Crossing {
        node: format!("xmip:///{}/node/{node}", names.cluster),
        direction: direction.to_string(),
        protocol: "file".to_string(),
        place: place.to_string(),
        peer: String::new(),
        attempts,
        refused,
        first_unix_nanos: 1,
        last_unix_nanos: 86_400_000_000_000,
    }
}

/// The rows `found`, each as its node, direction, place, other side, cause
/// and state.
fn said(found: &[Found]) -> Vec<[String; 6]> {
    found
        .iter()
        .map(|one| {
            let crossing = one.crossing();
            [
                crossing.node.clone(),
                crossing.direction.word().to_string(),
                crossing.place.to_string(),
                crossing.peer.clone(),
                one.cause(),
                one.state.words().to_string(),
            ]
        })
        .collect()
}

#[test]
fn every_crossing_is_tried_counted_and_set_out_by_its_state_what_is_blocked_first() {
    let names = names();
    let Names {
        receiving, storage, ..
    } = &names;
    let published = vec![
        attempted(
            &names,
            receiving,
            ("inbound", "orders-from-party-a"),
            (3, 0),
        ),
        attempted(
            &names,
            receiving,
            ("outbound", "invoices-to-party-x"),
            (2, 1),
        ),
        attempted(&names, storage, ("outbound", "stray"), (1, 0)),
    ];
    let installation =
        Composed::sliced(&cluster(&names), receiving, Some(&firewall(&names))).attempted(published);
    let found = FirewallQuest.probe(&installation);
    let row = |node: &str, (direction, place, peer): (&str, &str, &str), cause, state| {
        [node, direction, place, peer, cause, state].map(str::to_string)
    };
    let rows = said(&found);
    let party_a = ("inbound", "orders-from-party-a", "EXT1");
    let party_b = ("inbound", "orders-from-party-a", "EXT2");
    let unnamed = ("outbound", "invoices-to-party-x", "");
    let undeclared = "firewall not declared, proxy not declared";
    assert_eq!(
        rows[..3],
        [
            row(
                receiving,
                party_b,
                "firewall closed, proxy not declared",
                "blocked by firewall"
            ),
            row(receiving, unnamed, undeclared, "refused"),
            row(
                receiving,
                party_a,
                "firewall open, proxy not declared",
                "open"
            ),
        ]
    );
    let stray = ("outbound", "stray", "");
    assert_eq!(
        rows.last(),
        Some(&row(storage, stray, undeclared, "not declared"))
    );
    let inside = &rows[3..rows.len() - 1];
    assert!(
        inside
            .iter()
            .all(|row| row[4] == "inside the cluster" && row[5] == "open"),
        "{rows:?}"
    );
    assert!(
        found[0]
            .tried
            .as_ref()
            .is_some_and(|tried| tried.says.starts_with("REFUSED by the firewall")),
        "{:?}",
        found[0]
    );
    assert!(
        found[3].counted().is_none(),
        "inside the cluster: not counted"
    );

    let answer = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    assert_eq!(answer["detail"], "cause");
    assert_eq!(
        answer["tally"],
        json!([
            { "state": "blocked by firewall and proxy", "count": 0 },
            { "state": "blocked by firewall", "count": 1 },
            { "state": "blocked by proxy", "count": 0 },
            { "state": "refused", "count": 1 },
            { "state": "open", "count": rows.len() - 3 },
            { "state": "not declared", "count": 1 },
        ])
    );
    let lines = answer["rows"].as_array().expect("rows");
    assert_eq!(lines.len(), found.len());
    for (line, one) in lines.iter().zip(&found) {
        assert_eq!(
            (&line["detail"], &line["state"]),
            (&json!(one.cause()), &json!(one.state.words()))
        );
    }
    let mut distinct: Vec<&str> = lines
        .iter()
        .filter_map(|line| line["name"].as_str())
        .collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), lines.len(), "a row's name is unique");

    let used = lines[2]["name"].as_str().expect("a name");
    assert_eq!(
        used,
        crossing(receiving, "inbound", "file", "orders-from-party-a", "EXT1")
    );
    let full = &FirewallReport
        .open(&installation, None, Some(used))
        .expect("in full")["full"];
    assert_eq!(
        full["behind"],
        json!([
            { "kind": "figure", "scope": receiving, "counted": "attempts", "value": 3 },
            { "kind": "figure", "scope": receiving, "counted": "refused", "value": 0 },
        ])
    );
    assert!(
        full["says"]
            .as_str()
            .is_some_and(|says| says.ends_with("last attempted 1970-01-02T00:00:00Z")),
        "{full}"
    );
    let inside = lines[3]["name"].as_str().expect("a name");
    let full = &FirewallReport
        .open(&installation, None, Some(inside))
        .expect("in full")["full"];
    assert_eq!(full["behind"], json!([]), "nothing counted inside");
}

#[test]
fn without_a_firewall_proxy_settings_or_a_publication_the_title_says_so() {
    let names = names();
    let installation = Composed::sliced(&cluster(&names), &names.receiving, None);
    let rows = said(&FirewallQuest.probe(&installation));
    assert!(
        rows.iter().all(|row| {
            (row[4] == "firewall not declared, proxy not declared" && row[5] == "not declared")
                || (row[4] == "inside the cluster" && row[5] == "open")
        }),
        "{rows:?}"
    );
    let found = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let title = found["title"].as_str().expect("a title");
    assert!(
        title.contains(NO_FIREWALL) && title.contains(NO_PROXY) && title.ends_with(UNCOUNTED),
        "{title}"
    );
}

#[test]
fn a_name_taken_twice_is_said_again_with_its_count() {
    let line = |name: &'static str| Line {
        name: name.into(),
        detail: "".into(),
        state: "open",
        says: "".into(),
        behind: Vec::new(),
        actions: Vec::new(),
    };
    let names: Vec<String> = unique(vec![line("a"), line("b"), line("a"), line("a")])
        .into_iter()
        .map(|one| one.name.into_owned())
        .collect();
    assert_eq!(names, ["a", "b", "a (2)", "a (3)"]);
}

#[test]
fn it_is_opened_through_the_list_with_no_parameter() {
    let names = names();
    let reports = Reports::default()
        .with(Box::new(FirewallReport))
        .expect("held");
    let (_, probe) = probe_of(&reports, NAME, None).expect("available");
    assert!(probe.parameter().is_none());
    let Err(refused) = probe_of(&reports, NAME, Some("inbound")) else {
        panic!("the {NAME} Report takes no parameter, 'inbound' included");
    };
    assert!(refused.contains("takes no parameter"), "{refused}");
    let installation = Composed::sliced(&cluster(&names), &names.storage, Some(&firewall(&names)));
    let (answer, _) = opened(&reports, NAME, None, None, &installation).expect("opened");
    let answer: Value = serde_json::from_str(&answer).expect("JSON");
    assert_eq!(
        (&answer["report"], &answer["node"]),
        (&json!(NAME), &json!(names.storage))
    );
    assert_eq!(answer["row"], "crossing");
    let refused = opened(&reports, NAME, None, Some("any"), &installation).expect_err("no row");
    assert!(
        refused.starts_with("REFUSED:") && refused.contains("no crossing is named 'any'"),
        "{refused}"
    );
}
