use configure::fixture::test_cluster;

use super::*;
use crate::finding::State;

/// The Reference Environment: every Application connected, evidence, with
/// what it connects counted and each connection said.
#[test]
fn every_application_of_the_reference_environment_is_connected() {
    let cluster = test_cluster();
    let rows = rows(&cluster.text).expect("reads");
    let designed = configure::section::applications(&cluster.text).expect("reads");
    assert_eq!(rows.len(), designed.len());
    for ((name, detail, found), application) in rows.iter().zip(&designed) {
        assert_eq!(name, &application.name);
        assert_eq!(found.state(), State::Evidence, "{name}: {}", found.says());
        assert!(detail.contains("Receive Location"), "{detail}");
        let first = &application.receive_locations[0].name;
        assert!(
            found
                .says()
                .contains(&format!("the Receive Location '{first}' to"))
        );
    }
}

/// Every gap the file can say, each with the action that closes it.
#[test]
fn every_gap_is_said_with_the_action_closing_it() {
    let cluster = test_cluster();
    let [one, two] = [0, 1].map(|place| cluster.node(place).name.clone());
    let text = format!(
        "[service]\nshort_name = \"{}\"\n\
         [nodes.{one}]\nroles = \"receiving, sending\"\n\
         [nodes.{two}]\nroles = \"work-processing\"\n\
         [[parties]]\nname = \"Party-Q\"\nidentities = []\n\
         [[xmip_applications]]\nname = \"Orders\"\n\
         [[xmip_applications.receive_ports]]\nname = \"In\"\n\
         [[xmip_applications.receive_locations]]\nname = \"From A\"\nreceive_port = \"In\"\n\
         depth = \"light\"\nrequires = [\"firewall-party-z\"]\n\
         [[xmip_applications.work_processes]]\nname = \"Confirm\"\nmodule = \"confirming\"\n\
         [[xmip_applications.send_ports]]\nname = \"To B\"\nparty = \"Party-Q\"\n\
         [[xmip_applications.subscriptions]]\nid = \"b\"\n\
         destination = {{ send-port = \"To B\" }}\nfilter = \"MessageType = 'B'\"\n",
        cluster.name
    );
    let rows = rows(&text).expect("reads");
    let (_, _, found) = &rows[0];
    assert_eq!(found.state(), State::Gap);
    let says = found.says();
    assert!(
        says.contains("The Receive Location 'From A' runs on no node"),
        "{says}"
    );
    assert!(
        says.contains("No Subscription routes to the Work Process 'Confirm'"),
        "{says}"
    );
    assert!(
        says.contains(&format!("runs on {two}, which is given no module")),
        "{says}"
    );
    assert!(
        says.contains("names the Party 'Party-Q', which holds no identity"),
        "{says}"
    );
    let settings: Vec<&str> = found
        .actions()
        .iter()
        .filter_map(|action| match action {
            Action::Configure { setting, .. } => Some(setting.as_str()),
            _ => None,
        })
        .collect();
    for setting in [
        "nodes.<node>.capabilities",
        "xmip_applications.subscriptions",
        "modules",
        "parties",
    ] {
        assert!(settings.contains(&setting), "{settings:?}");
    }
}
