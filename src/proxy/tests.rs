use serde_json::json;
use xproxy::Certificate;

use super::*;
use crate::answer::{opened, probe_of};
use crate::catalog::Reports;
use crate::fixture::Composed;

/// The nodes this file's cluster is written with, each found in the test
/// cluster by what it declares (`configure::fixture`): one that receives
/// alone and one that sends.
struct Names {
    cluster: String,
    receiving: String,
    sending: String,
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
    Names {
        cluster: cluster.name.clone(),
        receiving,
        sending: cluster.with_role("sending").name.clone(),
    }
}

/// The receiving node's own `[proxy]`: it trusts the reverse proxy in
/// front of it, and one nothing stands in front of it as.
const TRUSTING: &str = r#"
[[nodes.RECEIVING.proxy.trusted]]
name = "front door"
addresses = ["RPX1"]
tells = "proxy-protocol"
tls = "xmip"

[[nodes.RECEIVING.proxy.trusted]]
name = "old balancer"
addresses = ["192.0.2.9"]
tells = "forwarded"
tls = "xmip"
"#;

/// A receiving node with a Receive Location behind its opening, trusting
/// as [`TRUSTING`] says where `trusting`; a sending node with a Send Port
/// out to two far ends.
fn cluster(names: &Names, trusting: bool) -> String {
    let Names {
        cluster,
        receiving,
        sending,
    } = names;
    let trusted = if trusting {
        TRUSTING.replace("RECEIVING", receiving)
    } else {
        String::new()
    };
    format!(
        r#"
[service]
name = "xmip"
cluster_name = "{cluster}"

[nodes.{receiving}]
roles = "receiving"
capabilities = ["firewall-party-a"]
{trusted}
[nodes.{sending}]
roles = "sending"
capabilities = ["firewall-party-x"]

[[xmip_applications]]
name = "Trade"

[[xmip_applications.receive_ports]]
name = "Orders"

[[xmip_applications.receive_locations]]
name = "Orders from Party-A"
receive_port = "Orders"
depth = "light"
requires = ["firewall-party-a"]

[[xmip_applications.send_ports]]
name = "Invoices to Party-X"
requires = ["firewall-party-x"]
"#
    )
}

/// Party-A's sender let into the receiving node, the sending node let out
/// to two far ends.
fn firewall(names: &Names) -> String {
    let Names {
        receiving, sending, ..
    } = names;
    format!(
        r#"
[[openings]]
capability = "firewall-party-a"
direction = "inbound"
from = "EXTTX1"
to = "{receiving}"
protocol = "https"
path = "orders-from-party-a"

[[openings]]
capability = "firewall-party-x"
direction = "outbound"
from = "{sending}"
to = "EXTRX1"
protocol = "https"
path = "invoices-to-party-x"

[[openings]]
capability = "firewall-party-x"
direction = "outbound"
from = "{sending}"
to = "EXTRX2"
protocol = "https"
path = "invoices-to-party-x"
"#
    )
}

/// The infrastructure's settings: the sending node through PRX1, which
/// bars EXTRX2; RPX1 in front of the receiving node.
fn settings(names: &Names) -> String {
    let Names {
        receiving, sending, ..
    } = names;
    format!(
        r#"
[nodes.{sending}]
https_proxy = "http://PRX1:3128"

[[forward]]
name = "PRX1"
refuses = ["EXTRX2"]

[[reverse]]
name = "RPX1"
address = "RPX1"
in_front_of = ["{receiving}"]
tells = "proxy-protocol"
"#
    )
}

/// The rows of `found`, each as its node, direction, other side, proxy,
/// verdict and probe.
fn said(found: &Value) -> Vec<[String; 6]> {
    let keys = ["node", "direction", "peer", "proxy", "verdict", "probed"];
    found["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| keys.map(|key| row[key].as_str().unwrap_or_default().to_string()))
        .collect()
}

#[test]
fn every_crossing_is_reached_or_accepted_within_the_settings_and_probed_through_its_proxy() {
    let names = names();
    let Names {
        receiving, sending, ..
    } = &names;
    let inspected = Probed::Opened(Certificate::Another("an inspecting proxy's".to_string()));
    let installation = Composed::sliced(&cluster(&names, true), sending, Some(&firewall(&names)))
        .proxies(&settings(&names))
        .met(inspected);
    let found = ProxyReport.open(&installation, None, None).expect("opened");
    let row = |node: &str, (direction, peer, proxy), verdict, probed| {
        [node, direction, peer, proxy, verdict, probed].map(str::to_string)
    };
    let another = "tunnel opened, certificate another's";
    let unused = ("inbound", "old balancer", "old balancer");
    assert_eq!(
        said(&found),
        [
            row(sending, ("outbound", "EXTRX2", "PRX1"), "blocked", another),
            row(receiving, unused, "trusted, unused", "not probed"),
            row(
                sending,
                ("outbound", "EXTRX1", "PRX1"),
                "reached through",
                another
            ),
            row(
                receiving,
                ("inbound", "EXTTX1", "RPX1"),
                "accepted through",
                "not probed"
            ),
        ]
    );
    let blocked = &found["rows"][0];
    assert_eq!(blocked["said_by"], "the infrastructure's settings");
    assert!(
        blocked["says"]
            .as_str()
            .is_some_and(|says| says.contains("PRX1, which bars it")),
        "{blocked}"
    );
    let tally = found["tally"].as_array().expect("a tally");
    assert_eq!(tally.len(), Verdict::WORDS.len() + Probed::WORDS.len());
    assert_eq!(tally[0], json!({ "state": "blocked", "count": 1 }));
    assert_eq!(
        tally[Verdict::WORDS.len()],
        json!({ "state": another, "count": 2 })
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
            "proxy",
            "said_by",
            "verdict",
            "probed"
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
fn without_settings_nothing_is_judged_and_the_title_says_so() {
    let names = names();
    let installation = Composed::sliced(
        &cluster(&names, false),
        &names.sending,
        Some(&firewall(&names)),
    );
    let found = ProxyReport.open(&installation, None, None).expect("opened");
    let verdicts: Vec<String> = said(&found).into_iter().map(|row| row[4].clone()).collect();
    assert_eq!(verdicts, ["not declared"; 3]);
    let title = found["title"].as_str().expect("a title");
    assert!(title.ends_with(UNDECLARED), "{title}");
}

#[test]
fn it_is_opened_through_the_list_beside_the_firewall_with_no_parameter_and_no_row() {
    let names = names();
    let reports = Reports::standard();
    let listed: Vec<&str> = reports.iter().map(|held| held.name()).collect();
    let firewall_at = listed.iter().position(|name| *name == "Firewall");
    assert_eq!(
        listed.iter().position(|name| *name == NAME),
        firewall_at.map(|at| at + 1)
    );
    let probe = probe_of(&reports, NAME, None).expect("available");
    assert!(probe.parameter().is_none());
    let installation =
        Composed::sliced(&cluster(&names, true), &names.receiving, None).proxies(&settings(&names));
    let (answer, _) = opened(&reports, NAME, None, None, &installation).expect("opened");
    let answer: Value = serde_json::from_str(&answer).expect("JSON");
    assert_eq!(
        (&answer["report"], &answer["node"], &answer["row"]),
        (&json!(NAME), &json!(names.receiving), &json!("crossing"))
    );
    let refused = opened(&reports, NAME, None, Some("any"), &installation).expect_err("no row");
    assert!(refused.starts_with("REFUSED:"), "{refused}");
}
