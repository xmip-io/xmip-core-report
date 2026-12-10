//! The proxy settings' part of each row: each crossing reached or accepted
//! within them, blocked by the proxy, the firewall, or both, and the
//! crossing opened in full probed through its proxy (ADR-0079; ADR-0072,
//! amendment 2026-12-10).

use serde_json::json;
use xproxy::{Certificate, Probed};

use super::super::*;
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
/// as [`TRUSTING`] says; a sending node with a Send Port out to two far
/// ends.
fn cluster(names: &Names) -> String {
    let Names {
        cluster,
        receiving,
        sending,
    } = names;
    let trusted = TRUSTING.replace("RECEIVING", receiving);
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

/// Party-A's sender let into the receiving node; the sending node let out
/// to EXTRX1, and to EXTRX2 where `open`, else the receiving node alone.
fn firewall(names: &Names, open: bool) -> String {
    let Names {
        receiving, sending, ..
    } = names;
    let second = if open { sending } else { receiving };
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
from = "{second}"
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

/// The rows `found`, each as its node, direction, other side, cause and
/// state.
fn said(found: &[Found]) -> Vec<[String; 5]> {
    found
        .iter()
        .map(|one| {
            let crossing = one.crossing();
            [
                crossing.node.clone(),
                crossing.direction.word().to_string(),
                crossing.peer.clone(),
                one.cause(),
                one.state.words().to_string(),
            ]
        })
        .collect()
}

#[test]
fn every_crossing_is_reached_or_accepted_within_the_settings_beside_the_firewall() {
    let names = names();
    let Names {
        receiving, sending, ..
    } = &names;
    let installation = Composed::sliced(&cluster(&names), sending, Some(&firewall(&names, true)))
        .proxies(&settings(&names));
    let row = |node: &str, (direction, peer): (&str, &str), cause, state| {
        [node, direction, peer, cause, state].map(str::to_string)
    };
    assert_eq!(
        said(&FirewallQuest.probe(&installation)),
        [
            row(
                sending,
                ("outbound", "EXTRX2"),
                "firewall open, proxy blocked",
                "blocked by proxy"
            ),
            row(
                receiving,
                ("inbound", "EXTTX1"),
                "firewall open, proxy accepted through",
                "open"
            ),
            row(
                sending,
                ("outbound", "EXTRX1"),
                "firewall open, proxy reached through",
                "open"
            ),
            row(
                receiving,
                ("inbound", "old balancer"),
                "proxy trusted, unused",
                "open"
            ),
        ]
    );

    let closed = Composed::sliced(&cluster(&names), sending, Some(&firewall(&names, false)))
        .proxies(&settings(&names));
    let found = FirewallQuest.probe(&closed);
    assert_eq!(
        said(&found)[0],
        row(
            sending,
            ("outbound", "EXTRX2"),
            "firewall closed, proxy blocked",
            "blocked by firewall and proxy"
        )
    );
    let answer = FirewallReport.open(&closed, None, None).expect("opened");
    assert_eq!(
        answer["tally"][0],
        json!({ "state": "blocked by firewall and proxy", "count": 1 })
    );
}

#[test]
fn only_the_crossing_opened_in_full_is_probed_through_its_proxy() {
    let names = names();
    let inspected = Probed::Opened(Certificate::Another("an inspecting proxy's".to_string()));
    let installation = Composed::sliced(
        &cluster(&names),
        &names.sending,
        Some(&firewall(&names, true)),
    )
    .proxies(&settings(&names))
    .met(inspected);
    let answer = FirewallReport
        .open(&installation, None, None)
        .expect("opened");
    let full = |row: &str| {
        FirewallReport
            .open(&installation, None, Some(row))
            .expect("in full")["full"]
            .clone()
    };
    let (receiving, sending) = (&names.receiving, &names.sending);

    let barred = crossing(
        sending,
        "outbound",
        "https",
        "invoices-to-party-x",
        "EXTRX2",
    );
    let blocked = full(&barred);
    let says = blocked["says"].as_str().unwrap_or_default();
    assert!(
        says.contains("PRX1, which bars it")
            && says.contains("its proxy PRX1")
            && says.contains("said by the infrastructure's settings")
            && says.ends_with(
                "probed through its proxy, tunnel opened, certificate another's: an \
                 inspecting proxy's"
            ),
        "{blocked}"
    );
    assert_eq!(blocked["detail"], answer["rows"][0]["detail"]);
    let accepted = full(&crossing(
        receiving,
        "inbound",
        "https",
        "orders-from-party-a",
        "EXTTX1",
    ));
    let says = accepted["says"].as_str().unwrap_or_default();
    assert!(
        says.contains("RPX1 stands in front of") && !says.contains("probed"),
        "a crossing through no forward proxy is not probed: {accepted}"
    );
}
