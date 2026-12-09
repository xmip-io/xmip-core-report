use serde_json::json;

use super::*;
use crate::answer::{opened, probe_of};
use crate::catalog::Reports;
use crate::fixture::Composed;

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

/// The rows of `found`, each as its node, direction, place, other side,
/// what the firewall declares and its state.
fn said(found: &Value) -> Vec<[String; 6]> {
    let keys = ["node", "direction", "place", "peer", "firewall", "state"];
    found["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| keys.map(|key| row[key].as_str().unwrap_or_default().to_string()))
        .collect()
}

#[test]
fn every_crossing_of_the_cluster_is_declared_counted_and_set_out_by_its_state() {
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
    let found = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let row = |node: &str, (direction, place, peer): (&str, &str, &str), firewall, state| {
        [node, direction, place, peer, firewall, state].map(str::to_string)
    };
    let rows = said(&found);
    let party_a = ("inbound", "orders-from-party-a", "EXT1");
    let party_b = ("inbound", "orders-from-party-a", "EXT2");
    let stray = ("outbound", "stray", "");
    let unnamed = ("outbound", "invoices-to-party-x", "");
    assert_eq!(
        rows[..4],
        [
            row(receiving, unnamed, "not declared", "refused"),
            row(storage, stray, "not declared", "undeclared"),
            row(receiving, party_a, "open", "used"),
            row(receiving, party_b, "closed", "closed"),
        ]
    );
    assert!(
        rows[4..].iter().all(|row| row[5] == "not counted"),
        "{rows:?}"
    );
    let used = &found["rows"][2];
    assert_eq!(
        (&used["attempts"], &used["refused"], &used["last"]),
        (&json!(3), &json!(0), &json!("1970-01-02T00:00:00Z"))
    );
    assert!(
        found["rows"][3]["says"]
            .as_str()
            .is_some_and(|says| says.starts_with("REFUSED by the firewall")),
        "{}",
        found["rows"][3]
    );
    let inside = &found["rows"][4];
    assert_eq!(
        (&inside["attempts"], &inside["last"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(
        found["tally"],
        json!([
            { "state": "refused", "count": 1 }, { "state": "undeclared", "count": 1 },
            { "state": "unused", "count": 0 }, { "state": "used", "count": 1 },
            { "state": "closed", "count": 1 }, { "state": "not declared", "count": 0 },
            { "state": "not counted", "count": rows.len() - 4 },
        ])
    );
    let keys: Vec<&str> = found["columns"]
        .as_array()
        .expect("columns")
        .iter()
        .filter_map(|column| column["key"].as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "node",
            "direction",
            "protocol",
            "place",
            "peer",
            "firewall",
            "attempts",
            "refused",
            "last",
            "state"
        ]
    );
    let every = found["rows"].as_array().expect("rows");
    assert!(
        every
            .iter()
            .all(|row| keys.iter().all(|key| row.get(*key).is_some()))
    );
}

#[test]
fn an_open_crossing_never_attempted_is_unused() {
    let names = names();
    let installation =
        Composed::sliced(&cluster(&names), &names.receiving, Some(&firewall(&names)))
            .attempted(Vec::new());
    let found = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let states: Vec<String> = said(&found).into_iter().map(|row| row[5].clone()).collect();
    assert_eq!(states[..2], ["unused", "closed"]);
}

#[test]
fn without_a_publication_nothing_is_counted_and_without_a_firewall_nothing_declared() {
    let names = names();
    let installation = Composed::sliced(&cluster(&names), &names.receiving, None);
    let found = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let rows = said(&found);
    assert!(
        rows.iter()
            .all(|row| row[4] == "not declared" && row[5] == "not counted")
    );
    let title = found["title"].as_str().expect("a title");
    assert!(
        title.contains(UNDECLARED) && title.ends_with(UNCOUNTED),
        "{title}"
    );
}

#[test]
fn it_is_opened_through_the_list_with_no_parameter_and_no_row() {
    let names = names();
    let reports = Reports::standard();
    let probe = probe_of(&reports, NAME, None).expect("available");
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
    assert!(refused.starts_with("REFUSED:"), "{refused}");
}
