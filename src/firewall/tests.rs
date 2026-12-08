use serde_json::json;

use super::*;
use crate::answer::{opened, probe_of};
use crate::catalog::Reports;
use crate::fixture::Composed;

/// A receiving node behind one opening, an operator and a Storage node.
const CLUSTER: &str = r#"
[service]
name = "xmip"

[operate]
listen = "0.0.0.0:7401"
certificate = "tls/node.pem"
key = "tls/node.key"
anchors = "tls/anchors.pem"

[storage]
nodes = ["DS1:7443"]
listen = "0.0.0.0:7443"
certificate = "tls/node.pem"
key = "tls/node.key"
anchors = "tls/anchors.pem"

[nodes.RX1]
roles = "receiving"
capabilities = ["firewall-party-a"]

[nodes.OP1]
roles = "operational"

[nodes.DS1]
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
"#;

/// Party-A's sender let into RX1; a second sender named by an opening of
/// its own elsewhere, so it is tried at RX1 and refused.
const FIREWALL: &str = r#"
[[openings]]
capability = "firewall-party-a"
direction = "inbound"
from = "EXT1"
to = "RX1"
protocol = "file"
path = "orders-from-party-a"

[[openings]]
capability = "firewall-party-b"
direction = "inbound"
from = "EXT2"
to = "RX2"
protocol = "file"
path = "orders-from-party-b"
"#;

#[test]
fn every_crossing_of_the_node_is_a_row_tried_and_tallied() {
    let installation = Composed::sliced(CLUSTER, "RX1", Some(FIREWALL));
    let found = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let rows = found["rows"].as_array().expect("rows");
    let said: Vec<(&str, &str, &str, &str)> = rows
        .iter()
        .map(|row| {
            let word = |key: &str| row[key].as_str().unwrap_or_default();
            (
                word("direction"),
                word("place"),
                word("peer"),
                word("state"),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            ("inbound", "7401", "OP1", "open"),
            ("inbound", "orders-from-party-a", "EXT1", "open"),
            ("inbound", "orders-from-party-a", "EXT2", "refused"),
            ("outbound", "7443", "DS1", "reachable"),
        ]
    );
    assert!(
        rows[2]["says"]
            .as_str()
            .is_some_and(|says| says.starts_with("REFUSED by the firewall")),
        "{}",
        rows[2]
    );
    assert_eq!(
        found["tally"],
        json!([
            { "state": "open", "count": 2 }, { "state": "reachable", "count": 1 },
            { "state": "refused", "count": 1 }, { "state": "not tried", "count": 0 },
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
        ["node", "direction", "protocol", "place", "peer", "state"]
    );
    assert!(
        rows.iter()
            .all(|row| keys.iter().all(|key| row.get(*key).is_some()))
    );
}

#[test]
fn without_a_firewall_nothing_is_tried_and_the_title_says_so() {
    let installation = Composed::sliced(CLUSTER, "RX1", None);
    let found = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let rows = found["rows"].as_array().expect("rows");
    assert!(rows.iter().all(|row| row["state"] == "not tried"));
    assert!(
        found["title"]
            .as_str()
            .is_some_and(|title| title.ends_with(UNDECLARED))
    );
}

#[test]
fn it_is_opened_through_the_list_with_no_parameter_and_no_row() {
    let reports = Reports::standard();
    let probe = probe_of(&reports, NAME, None).expect("available");
    assert!(probe.parameter().is_none());
    let Err(refused) = probe_of(&reports, NAME, Some("inbound")) else {
        panic!("the {NAME} Report takes no parameter, 'inbound' included");
    };
    assert!(refused.contains("takes no parameter"), "{refused}");
    let installation = Composed::sliced(CLUSTER, "DS1", Some(FIREWALL));
    let (answer, _) = opened(&reports, NAME, None, None, &installation).expect("opened");
    let answer: Value = serde_json::from_str(&answer).expect("JSON");
    assert_eq!(
        (&answer["report"], &answer["node"]),
        (&json!(NAME), &json!("DS1"))
    );
    assert_eq!(answer["row"], "crossing");
    let refused = opened(&reports, NAME, None, Some("any"), &installation).expect_err("no row");
    assert!(refused.starts_with("REFUSED:"), "{refused}");
}
