use configure::fixture::test_cluster;

use super::*;
use crate::catalog::Probe;
use crate::finding::State;
use crate::fixture::Composed;

/// The Reference Environment: every Application connected, evidence, with
/// what it connects counted and each connection said.
#[test]
fn every_application_of_the_reference_environment_is_connected() {
    let cluster = test_cluster();
    let rows = rows(&cluster.text).expect("reads");
    let designed = configure::section::applications(&cluster.text).expect("reads");
    assert_eq!(rows.len(), designed.len());
    for (found, application) in rows.iter().zip(&designed) {
        let name = &found.name;
        assert_eq!(name, &application.name);
        assert_eq!(
            found.state,
            State::Evidence.words(),
            "{name}: {}",
            found.says
        );
        assert!(
            found.detail.contains("Receive Location"),
            "{}",
            found.detail
        );
        let first = &application.receive_locations[0].name;
        assert!(
            found
                .says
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
    let found = &rows[0];
    assert_eq!(found.state, State::Gap.words());
    let says = &found.says;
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
        .actions
        .iter()
        .filter_map(|action| match action {
            Action::Configure { setting, .. } => Some(setting.as_str()),
            Action::Outside { .. } => None,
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

/// Opened, it answers as every opened Report does, a row per Xmip
/// Application, each counting what it connects.
#[test]
fn opened_it_answers_a_row_per_application() {
    let cluster = test_cluster();
    let whole = Composed::cluster(&cluster.text);
    let answer = REPORT.open(&whole, None, None).expect("opens");
    assert_eq!(answer["detail"], "connects");
    let designed = configure::section::applications(&cluster.text).expect("reads");
    let rows = answer["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), designed.len());
    let first = &designed[0].name;
    let full = REPORT
        .open(&whole, None, Some(first))
        .expect("opens an Application");
    assert_eq!(full["full"]["state"], State::Evidence.words());
}
