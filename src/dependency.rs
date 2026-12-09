//! The Dependency Report (ADR-0072, amendments 2026-11-11 and 2026-12-09),
//! which takes in what *Sanity* was named for: how each integration is
//! connected within Xmip, and every gap in it with the action that closes
//! it. A row per Xmip Application of a cluster's file, the integrations it
//! groups, until the integration is the file's own unit (open problem 64):
//! what it connects, each connection, and each gap — a design its node
//! refuses, work no node takes, a step no Subscription routes to, a module
//! a Work Process's node is not given, a Party that presents nothing. A
//! gap is a gap, reported every time (the owner, 2026-11-11).
//!
//! It presents what `configure::dependency` reads, the one walk of an
//! Application's connections. A Subscription's filter is not judged from
//! the file: a Work Process sets properties no Receive Port promotes.

use configure::dependency::{self, Connected, Gap, Thing};
use xcore::settings::Applies;

use crate::finding::{Action, Behind, Finding};
use crate::sentence::opening;
use crate::sheet::Line;
use crate::whole::Whole;

/// The Dependency Report, as it is listed and opened: a row per Xmip
/// Application, its detail what it connects.
pub const REPORT: Whole = Whole {
    name: "Dependency",
    covers: "How each integration is connected within Xmip, and every gap in it with the \
             action that closes it.",
    row: "Application",
    detail: "connects",
    levels: &[
        "the cluster, with a tally of its Applications by state",
        "a row per Xmip Application, the integrations it groups, with what it connects",
        "one Application: each connection, and every gap with the action that closes it",
    ],
    titled: |cluster| format!("How each Application of cluster {cluster} is connected"),
    lines: |cluster, _| rows(cluster),
};

/// A row per Xmip Application of the cluster's file `cluster`, in the
/// file's order.
///
/// # Errors
/// Where the file does not read as a cluster's.
pub fn rows(cluster: &str) -> Result<Vec<Line>, String> {
    Ok(dependency::of(cluster)?.iter().map(row).collect())
}

/// One Application's row.
fn row(connected: &Connected) -> Line {
    let mut says = Vec::new();
    let mut actions = Vec::new();
    for gap in &connected.gaps {
        if let Some((said, action)) = worded(gap) {
            says.push(said);
            actions.push(action);
        }
    }
    let links: Vec<String> = connected
        .links
        .iter()
        .map(|(from, to)| format!("{} to {}", from.said(), to.said()))
        .collect();
    if !links.is_empty() {
        says.push(format!("It connects {}.", links.join("; ")));
    }
    let behind = connected
        .things
        .iter()
        .filter_map(|thing| match thing {
            Thing::ReceiveLocation(name) => Some(Behind::location(Applies::Receive, name.clone())),
            Thing::SendLocation(name) => Some(Behind::location(Applies::Send, name.clone())),
            _ => None,
        })
        .collect();
    let finding = if actions.is_empty() {
        Finding::evidence(says.join(" "), behind)
    } else {
        Finding::gap(says.join(" "), behind, actions)
    };
    Line::found(&connected.application, counted(&connected.things), &finding)
}

/// A gap in a sentence, with the action that closes it.
fn worded(gap: &Gap) -> Option<(String, Action)> {
    let configure = |setting: &str, says: String| Action::Configure {
        setting: setting.to_string(),
        says,
    };
    Some(match gap {
        Gap::Unsound(said) => (
            format!("Its design is refused as its node starts: {said}."),
            configure(
                "xmip_applications",
                "change the design as the refusal says".to_string(),
            ),
        ),
        Gap::Untaken { thing, refused } => (
            format!("{} runs on no node: {refused}", opening(&thing.said())),
            configure(
                "nodes.<node>.capabilities",
                "declare what it requires on a node serving its stage".to_string(),
            ),
        ),
        Gap::Unfed(thing) => (
            format!(
                "No Subscription routes to {}, so no Message reaches it.",
                thing.said()
            ),
            configure(
                "xmip_applications.subscriptions",
                format!("route a Subscription to {}", thing.said()),
            ),
        ),
        Gap::NoModule {
            work_process,
            module,
            unit,
            node,
        } => (
            match unit {
                Some(unit) => format!(
                    "The Work Process '{work_process}' runs on {node}, where the module \
                     '{module}' declares no unit '{unit}'."
                ),
                None => format!(
                    "The Work Process '{work_process}' runs on {node}, which is given no module \
                     '{module}'."
                ),
            },
            configure("modules", format!("give {node} the module '{module}'")),
        ),
        Gap::NoParty { thing, party, why } => (
            format!(
                "{} names the Party '{party}', {why}.",
                opening(&thing.said())
            ),
            configure(
                "parties",
                format!("declare '{party}' with an identity for send"),
            ),
        ),
        _ => return None,
    })
}

/// How many of each kind `things` holds, in the order first met:
/// `2 Receive Locations, 1 Work Process`.
fn counted(things: &[Thing]) -> String {
    let mut kinds: Vec<(&str, usize)> = Vec::new();
    for thing in things {
        match kinds.iter_mut().find(|(kind, _)| *kind == thing.kind()) {
            Some((_, count)) => *count += 1,
            None => kinds.push((thing.kind(), 1)),
        }
    }
    let said: Vec<String> = kinds
        .iter()
        .map(|(kind, count)| match count {
            1 => format!("1 {kind}"),
            _ if kind.ends_with("ss") => format!("{count} {kind}es"),
            _ => format!("{count} {kind}s"),
        })
        .collect();
    said.join(", ")
}

#[cfg(test)]
mod tests;
