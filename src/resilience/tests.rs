use configure::fixture::test_cluster;

use super::*;
use crate::finding::State;

fn row<'r>(rows: &'r [Row], name: &str) -> &'r Finding {
    &rows
        .iter()
        .find(|(held, _, _)| held == name)
        .unwrap_or_else(|| panic!("no row '{name}'"))
        .2
}

/// The Reference Environment: a row per role, Xmip Storage a gap while no
/// witness replaces a primary that vanishes, its standby's lag where it is
/// seen, work one node alone may take a gap, and a Send Port failing over
/// to a second Send Location losing nothing.
#[test]
fn the_reference_environment_shows_each_part_and_its_single_points() {
    let cluster = test_cluster();
    let rows = rows(&cluster.text).expect("reads");
    let given = redundancy::of(&cluster.text).expect("reads");
    assert_eq!(rows.len(), given.roles.len() + 2 + given.work.len());
    for (role, nodes) in &given.roles {
        let found = row(&rows, &format!("The {} role", role.name()));
        let state = if nodes.len() > 1 {
            State::Evidence
        } else {
            State::Gap
        };
        assert_eq!(found.state(), state, "{}", found.says());
    }
    let storage = row(&rows, "Xmip Storage");
    assert_eq!(storage.state(), State::Gap);
    assert!(matches!(storage.actions(), [Action::Outside { .. }]));
    let (primary, _) = given
        .storage
        .nodes
        .iter()
        .find(|(_, place)| *place == 0)
        .expect("the first listed is a node of the file");
    assert!(
        storage.says().starts_with(primary.as_str()),
        "{}",
        storage.says()
    );
    let lag = row(&rows, "Standby lag");
    assert_eq!(lag.state(), State::Evidence);
    assert!(
        lag.says().contains(&format!("{primary}/storage")),
        "{}",
        lag.says()
    );
    for work in &given.work {
        let name = format!(
            "{} '{}' of '{}'",
            work.placed.said(),
            work.name,
            work.application
        );
        let found = row(&rows, &name);
        if work.able.len() < 2 {
            assert_eq!(found.state(), State::Gap, "{name}: {}", found.says());
            assert!(
                found.says().contains("is able to take it"),
                "{}",
                found.says()
            );
        }
    }
    let failing_over = given
        .sends
        .iter()
        .find(|send| send.leaves_by.len() > 1 && send.failover == Some(Failover::Next))
        .expect("the Reference Environment fails one over");
    let found = row(
        &rows,
        &format!(
            "Send Port '{}' of '{}'",
            failing_over.name, failing_over.application
        ),
    );
    assert!(found.says().contains("losing nothing"), "{}", found.says());
    let one = given
        .sends
        .iter()
        .find(|send| send.leaves_by.len() == 1)
        .expect("one leaving by one");
    let found = row(
        &rows,
        &format!("Send Port '{}' of '{}'", one.name, one.application),
    );
    assert_eq!(found.state(), State::Gap);
    assert!(
        found.says().contains("the Message fails"),
        "{}",
        found.says()
    );
}

/// One node to each role and one Storage node: every role a gap, Xmip
/// Storage a gap closed by listing a second, and no standby to lag.
#[test]
fn a_part_only_one_of_which_stands_is_a_gap() {
    let cluster = test_cluster();
    let [one, two] = [0, 1].map(|place| cluster.node(place).name.clone());
    let text = format!(
        "[storage]\nnodes = [\"{two}:7443\"]\n\
         [nodes.{one}]\nroles = \"receiving\"\n[nodes.{two}]\nroles = \"storage\"\n"
    );
    let rows = rows(&text).expect("reads");
    let receiving = row(&rows, "The receiving role");
    assert_eq!(receiving.state(), State::Gap);
    assert!(receiving.says().starts_with(&format!("Only {one}")));
    let storage = row(&rows, "Xmip Storage");
    assert_eq!(storage.state(), State::Gap);
    assert!(
        storage.says().contains(&format!("one node, {two}")),
        "{}",
        storage.says()
    );
    assert!(matches!(
        storage.actions(),
        [Action::Configure { setting, .. }] if setting == "storage.nodes"
    ));
    assert_eq!(row(&rows, "Standby lag").state(), State::NotApplicable);
}
