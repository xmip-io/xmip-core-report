//! The Security Report (ADR-0022, amendments 2026-11-10, 2026-11-12 and
//! 2026-12-09; ADR-0072): every identity context, its class and where it
//! runs, and every isolation rule evaluated on it with its result. A row
//! per node of a cluster's file, since a node's Xmip Service runs its one
//! Host Service in process: the contexts its work runs under, each with its
//! class and its work, clause 3 evaluated on them — different contexts in
//! one Host Service are a gap — and clause 4, which asks a node of its own
//! for a `highAssurance` context only under the `regulated` profile, a
//! profile the file selects nowhere. Work whose context the file does not
//! say is a gap too: clause 5 decides co-residency before anything starts.
//!
//! It presents what `configure::residence` reads, the one reading of the
//! contexts a cluster's work runs under, evaluated by `xcore::Residency`,
//! the one evaluation of clauses 3 and 4; the mechanisms are the ones the
//! program composing the installation links ([`crate::Installation`]).

use configure::residence::{self, Residence, Unread, Why};
use xcore::Mechanisms;

use crate::finding::{Action, Behind, Finding};
use crate::sentence::opening;
use crate::sheet::Line;
use crate::whole::Whole;

/// The Security Report, as it is listed and opened: a row per node, its
/// detail the classes of the identity contexts its work runs under.
pub const REPORT: Whole = Whole {
    name: "Security",
    covers: "Every identity context, its class and where it runs, and every isolation rule \
             evaluated on it with its result.",
    row: "node",
    detail: "identity classes",
    levels: &[
        "the cluster, with a tally of its nodes by state",
        "a row per node: the classes of the identity contexts its work runs under",
        "one node: each identity context with its class and its work, clauses 3 and 4 \
         evaluated on them, and the work whose context its file does not say",
    ],
    titled: |cluster| format!("The identity contexts each node of cluster {cluster} runs"),
    lines: |cluster, installation| rows(cluster, installation.mechanisms()),
};

/// The record whose clauses it evaluates.
const RECORD: &str = "ADR-0022";

/// A row per node of the cluster's file `cluster`, a mechanism named by
/// its word among `mechanisms`.
///
/// # Errors
/// Where the file does not read as a cluster's.
pub fn rows(cluster: &str, mechanisms: &dyn Mechanisms) -> Result<Vec<Line>, String> {
    Ok(residence::of(cluster, mechanisms)?
        .iter()
        .map(row)
        .collect())
}

/// One node's row.
fn row(residence: &Residence) -> Line {
    let contexts = residence.residency.contexts();
    let mut says = Vec::new();
    let mut actions = Vec::new();
    if !contexts.is_empty() {
        let each: Vec<String> = contexts
            .iter()
            .map(|(context, work)| format!("{context} for {}", work.join(" and ")))
            .collect();
        let counted = match contexts.len() {
            1 => "one identity context".to_string(),
            count => format!("{count} identity contexts"),
        };
        says.push(format!(
            "Its one Host Service runs {counted}: {}.",
            each.join("; ")
        ));
    }
    match residence.residency.sharing().len() {
        0 if contexts.len() == 1 => {
            says.push("It runs alone in the Host Service, as clause 3 asks.".to_string());
        }
        0 => {}
        pairs => {
            says.push(format!(
                "Clause 3 runs different identity contexts in different Host Services, so \
                 these share one where they may not ({pairs} pairs)."
            ));
            actions.push(Action::Configure {
                setting: "applications.<list>.node".to_string(),
                says: "bind the work of every identity context but one to another node".to_string(),
            });
        }
    }
    let alone = residence.residency.high_assurance_beside_others();
    if !alone.is_empty() {
        let named: Vec<String> = alone.iter().map(ToString::to_string).collect();
        says.push(format!(
            "Clause 4 gives {} a node of its own under the regulated profile, which the \
             cluster's file does not select, so it asks nothing here.",
            named.join(" and ")
        ));
    }
    unread(&residence.unread, &mut says, &mut actions);
    let behind = vec![Behind::Record(RECORD.to_string())];
    let finding = if !actions.is_empty() {
        Finding::gap(says.join(" "), behind, actions)
    } else if says.is_empty() {
        Finding::not_applicable(
            "It runs no work that accepts or presents an identity.",
            behind,
        )
    } else {
        Finding::evidence(says.join(" "), behind)
    };
    let mut classes: Vec<String> = Vec::new();
    for (context, _) in contexts {
        let class = context.class().to_string();
        if !classes.contains(&class) {
            classes.push(class);
        }
    }
    let detail = if classes.is_empty() {
        "none read".to_string()
    } else {
        classes.join(", ")
    };
    Line::found(&residence.node, detail, &finding)
}

/// The work whose context the file does not say, a sentence for each
/// reason, with the action that closes it.
fn unread(unread: &[Unread], says: &mut Vec<String>, actions: &mut Vec<Action>) {
    let mut reasons: Vec<&Why> = Vec::new();
    for one in unread {
        if !reasons.contains(&&one.why) {
            reasons.push(&one.why);
        }
    }
    for why in reasons {
        let works: Vec<&str> = unread
            .iter()
            .filter(|one| one.why == *why)
            .map(|one| one.work.as_str())
            .collect();
        let sentence = match works.as_slice() {
            [one] => format!("{one} {}.", why.said()),
            _ => format!("{}: each {}.", works.join(", "), why.said()),
        };
        says.push(opening(&sentence));
        if let Some(action) = closing(why) {
            actions.push(action);
        }
    }
}

/// What closes `why`.
fn closing(why: &Why) -> Option<Action> {
    let configure = |setting: &str, says: String| Action::Configure {
        setting: setting.to_string(),
        says,
    };
    Some(match why {
        Why::Placed => configure(
            "applications",
            "bind the work in the cluster's file, each with the secret it holds and what it \
             accepts, so the contexts a node runs are decided before anything starts (clause 5)"
                .to_string(),
        ),
        Why::Accepting => configure(
            "accept.mechanism",
            "name each mechanism the Receive Location accepts under".to_string(),
        ),
        Why::Unlinked(word) => Action::outside(format!(
            "Link the module declaring '{word}' into the program that reads the cluster's file."
        )),
        Why::Own(_) => configure(
            "party",
            "name the Party whose send identity it presents in place of its own secret, so its \
             mechanism is read from the file"
                .to_string(),
        ),
        Why::Party { party, .. } => configure(
            "parties",
            format!("declare '{party}' with an identity for send"),
        ),
        Why::Holder(_) => configure("party", "name the Party on the Send Location".to_string()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
