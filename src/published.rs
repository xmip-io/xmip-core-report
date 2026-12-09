//! What a running node publishes of itself, as a Report of it reads it
//! (ADR-0072, amendment 2026-12-09): the Throughput and latency Report and
//! the Capacity Report, each a module of its own beneath this one, read the
//! publication the node answers with now
//! ([`crate::quest::Installation::publication`]) and nothing else, so what
//! they say is what every other surface of the node says. Read here once,
//! for both:
//! each scope the node counted figures at, named beneath the scope that
//! published, its figures, and the mood the node says of it.

use std::collections::BTreeMap;

use node::Stage;
use observe::{Counted, Health, Publication};

use crate::finding::Behind;

/// Every mood a node says of a scope, what needs doing first first: the
/// states of a Report read from what a node published, its tally in that
/// order.
pub const MOODS: [&str; 7] = [
    Health::Done.word(),
    Health::Exhausted.word(),
    Health::Stressed.word(),
    Health::Holding.word(),
    Health::Working.word(),
    Health::Paused.word(),
    Health::Fine.word(),
];

/// One scope a node counted figures at.
#[derive(Clone, Debug)]
pub struct Scope<'p> {
    /// The scope, whole: `xmip:///<cluster>/node/<name>/send/orders`.
    pub whole: &'p str,
    /// Beneath the scope that published: `send/orders`.
    pub beneath: &'p str,
    /// Each figure counted at it, read above the scopes beneath as its
    /// kind reads (`observe::Rollup`).
    pub figures: BTreeMap<Counted, u64>,
    /// The mood the node says of it and its evidence, where it says one.
    pub said: Option<(Health, &'p str)>,
}

impl<'p> Scope<'p> {
    /// The figure of what `counted` counts, where one was published.
    #[must_use]
    pub fn of(&self, counted: Counted) -> Option<u64> {
        self.figures.get(&counted).copied()
    }

    /// The stage it sits beneath and its own name there — `(Send,
    /// "orders")` for `send/orders` — where it is one stage's Location,
    /// Subscription or Send Port, beneath the stage itself.
    #[must_use]
    pub fn staged(&self) -> Option<(Stage, &'p str)> {
        let segments: Vec<&str> = self.beneath.split('/').collect();
        let at = segments
            .iter()
            .rposition(|segment| Stage::ALL.iter().any(|stage| stage.name() == *segment))?;
        let stage = Stage::ALL
            .into_iter()
            .find(|stage| stage.name() == segments[at])?;
        let name = self.beneath.splitn(at + 2, '/').last()?;
        (at + 1 < segments.len()).then_some((stage, name))
    }

    /// Its state: the mood the node says of it, [`Health::Fine`] where it
    /// says none.
    #[must_use]
    pub fn state(&self) -> &'static str {
        self.said.map_or(Health::Fine, |(health, _)| health).word()
    }

    /// What was found of it, `says`, followed by what the node says of it
    /// beside its mood where it says something, written onto `says`:
    /// written once, for every Report that reads a publication.
    #[must_use]
    pub fn told(&self, mut says: String) -> String {
        if let Some(evidence) = self
            .said
            .map(|(_, evidence)| evidence)
            .filter(|evidence| !evidence.trim().is_empty())
        {
            says.push_str(" The node says of it: ");
            says.push_str(evidence);
            says.push('.');
        }
        says
    }

    /// Each of its figures, as what a row rests on, borrowing its scope.
    #[must_use]
    pub fn behind(&self) -> Vec<Behind<'p>> {
        self.figures
            .iter()
            .map(|(counted, value)| Behind::figure(self.whole, counted.word(), *value))
            .collect()
    }
}

/// Each scope of `publication` it counted figures at, in scope order.
#[must_use]
pub fn scopes(publication: &Publication) -> Vec<Scope<'_>> {
    let mut by: BTreeMap<&str, Scope<'_>> = BTreeMap::new();
    for count in &publication.counts {
        let scope = by
            .entry(count.scope.as_str())
            .or_insert_with(|| at(publication, &count.scope));
        scope
            .figures
            .entry(count.counted)
            .and_modify(|value| *value = count.counted.rollup().with(*value, count.value))
            .or_insert(count.value);
    }
    by.into_values().collect()
}

/// The scope `scope` of `publication`, no figure read yet.
#[must_use]
pub fn at<'p>(publication: &'p Publication, scope: &'p str) -> Scope<'p> {
    let beneath = scope
        .strip_prefix(publication.node.as_str())
        .map_or(scope, |beneath| beneath.trim_start_matches('/'));
    let said = publication
        .records
        .iter()
        .find(|record| record.scope == scope)
        .map(|record| (record.health, record.evidence.as_str()));
    Scope {
        whole: scope,
        beneath: if beneath.is_empty() { scope } else { beneath },
        figures: BTreeMap::new(),
        said,
    }
}
