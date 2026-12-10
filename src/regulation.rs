//! The Regulation Quest (ADR-0072): one Quest, the regulation its
//! parameter.
//!
//! A regulation is a [`Regulation`], its requirements each a
//! [`Requirement`] that cites its article and probes the installation. The
//! set is open and this crate names none of it: each regulation is a module
//! of its own, which whoever composes hands to [`Regulations::with`], or,
//! to the list of every Report, to [`crate::Reports::regulate`] (ADR-0072,
//! amendment 2026-12-09). What the Quest finds
//! reads at three levels (the owner, 2026-11-08): the regulation with its
//! [`Tally`], its requirements one [`Row`] each, and one requirement,
//! [`Found`], with what is behind it and the actions that close it. The list
//! of every Report holds it as the Regulation Report, [`RegulationReport`]
//! (ADR-0072, amendment 2026-11-10), which presents what the Quest finds as
//! every opened Report answers, a [`Sheet`] (amendment 2026-12-09): its
//! rows the requirements, their detail the citation.

use std::fmt::{self, Debug, Formatter};

use serde_json::Value;

use crate::catalog::{Data, Probe, Report};
use crate::finding::{Finding, State};
use crate::quest::{Installation, Quest};
use crate::refusal::Refusal;
use crate::sheet::{Line, Sheet};

/// The Regulation Quest's name, and the Regulation Report's.
pub const NAME: &str = "Regulation";

/// The Regulation Report's levels (the owner, 2026-11-08).
const LEVELS: &[&str] = &[
    "the regulation, with its tally",
    "a row per requirement",
    "one requirement in full",
];

/// A regulation: its name, the parameter an operator gives the Quest, and
/// its requirements.
pub trait Regulation: Send + Sync {
    /// The name an operator chooses it by: `GDPR`.
    fn name(&self) -> &str;

    /// Its full title, as the law names itself.
    fn title(&self) -> &str;

    /// Its requirements, in the order the Quest shows them.
    fn requirements(&self) -> &[&dyn Requirement];
}

/// One of a regulation's requirements.
pub trait Requirement: Send + Sync {
    /// What it asks, in a few words: unique within its regulation.
    fn name(&self) -> &str;

    /// Where the regulation says it: `Article 32(1)(a)`.
    fn citation(&self) -> &str;

    /// Probe `installation` for it: what it finds borrows what it rests on
    /// from `installation`, and its words from the requirement.
    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a>;
}

/// The regulations a Quest may be given: each one a module adds, in the
/// order whoever composes them hands them in.
#[derive(Default)]
pub struct Regulations {
    held: Vec<Box<dyn Regulation>>,
}

impl Debug for Regulations {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.names()).finish()
    }
}

impl Regulations {
    /// The same set with `regulation` added.
    ///
    /// # Errors
    ///
    /// Where a regulation of its name is already held, saying so.
    pub fn with(mut self, regulation: Box<dyn Regulation>) -> Result<Self, String> {
        self.hold(regulation)?;
        Ok(self)
    }

    /// Add `regulation` after every one held.
    ///
    /// # Errors
    ///
    /// Where a regulation of its name is already held, saying so; nothing
    /// is added.
    pub fn hold(&mut self, regulation: Box<dyn Regulation>) -> Result<(), String> {
        if self.named(regulation.name()).is_some() {
            return Err(Refusal::AlreadyHeld {
                what: "regulation",
                name: regulation.name(),
            }
            .to_string());
        }
        self.held.push(regulation);
        Ok(())
    }

    /// The regulation named `name`, where one is held.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&dyn Regulation> {
        self.held
            .iter()
            .find(|held| held.name() == name)
            .map(AsRef::as_ref)
    }

    /// Every regulation's name, in the order they were added.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.held.iter().map(|held| held.name())
    }
}

/// The Regulation Quest, given its regulation.
#[derive(Clone, Copy)]
pub struct RegulationQuest<'r> {
    regulation: &'r dyn Regulation,
}

impl Debug for RegulationQuest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegulationQuest")
            .field("regulation", &self.regulation.name())
            .finish()
    }
}

impl<'r> RegulationQuest<'r> {
    /// The Quest for the regulation named `name` among `regulations`.
    ///
    /// # Errors
    ///
    /// Where none is named so, naming those there are.
    pub fn of(regulations: &'r Regulations, name: &str) -> Result<Self, String> {
        regulations
            .named(name)
            .map(|regulation| Self { regulation })
            .ok_or_else(|| {
                Refusal::NoneNamed {
                    what: "regulation",
                    name,
                    names: regulations.names().collect(),
                }
                .to_string()
            })
    }

    /// The Quest for `regulation`, given alone: how a regulation module's
    /// own tests probe it.
    #[must_use]
    pub const fn alone(regulation: &'r dyn Regulation) -> Self {
        Self { regulation }
    }
}

impl<'r> Quest for RegulationQuest<'r> {
    type Found<'a>
        = Probed<'a>
    where
        Self: 'a;

    fn name(&self) -> &'static str {
        NAME
    }

    fn probe<'a>(&self, installation: &'a dyn Installation) -> Probed<'a>
    where
        Self: 'a,
    {
        let regulation: &'r dyn Regulation = self.regulation;
        Probed {
            regulation: regulation.name(),
            title: regulation.title(),
            found: regulation
                .requirements()
                .iter()
                .map(|requirement| Found {
                    name: requirement.name(),
                    citation: requirement.citation(),
                    finding: requirement.probe(installation),
                })
                .collect(),
        }
    }
}

/// What the Regulation Quest found: the first level, a regulation with its
/// tally, and the way to the other two. It borrows the regulation's words
/// and what each finding rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probed<'a> {
    regulation: &'a str,
    title: &'a str,
    found: Vec<Found<'a>>,
}

/// How many of a regulation's requirements are in each state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub evidence: usize,
    pub gap: usize,
    pub not_applicable: usize,
}

/// The second level: one requirement and its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row<'p> {
    pub name: &'p str,
    pub citation: &'p str,
    pub state: State,
}

/// The third level: one requirement, what was found, what is behind it and
/// the actions that close it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found<'a> {
    pub name: &'a str,
    pub citation: &'a str,
    pub finding: Finding<'a>,
}

impl<'a> Probed<'a> {
    /// The regulation's name.
    #[must_use]
    pub const fn regulation(&self) -> &'a str {
        self.regulation
    }

    /// Its full title.
    #[must_use]
    pub const fn title(&self) -> &'a str {
        self.title
    }

    /// The first level's tally of evidence, gaps and not applicable.
    #[must_use]
    pub fn tally(&self) -> Tally {
        self.found
            .iter()
            .fold(Tally::default(), |mut tally, found| {
                match found.finding.state() {
                    State::Evidence => tally.evidence += 1,
                    State::Gap => tally.gap += 1,
                    State::NotApplicable => tally.not_applicable += 1,
                }
                tally
            })
    }

    /// The second level: a row per requirement, in the regulation's order.
    pub fn rows(&self) -> impl Iterator<Item = Row<'a>> {
        self.found.iter().map(|found| Row {
            name: found.name,
            citation: found.citation,
            state: found.finding.state(),
        })
    }

    /// The third level: the requirement named `name`, where there is one.
    #[must_use]
    pub fn requirement(&self, name: &str) -> Option<&Found<'a>> {
        self.found.iter().find(|found| found.name == name)
    }

    /// The third level, taken whole: the requirement named `name`, where
    /// there is one, copying nothing.
    #[must_use]
    pub fn into_requirement(self, name: &str) -> Option<Found<'a>> {
        self.found.into_iter().find(|found| found.name == name)
    }
}

/// The Regulation Report: what the Regulation Quest probes, its parameter
/// the regulation and a row of its second level a requirement.
#[derive(Debug)]
pub struct RegulationReport {
    regulations: Regulations,
}

impl RegulationReport {
    /// The Report over `regulations`.
    #[must_use]
    pub const fn new(regulations: Regulations) -> Self {
        Self { regulations }
    }

    /// Add `regulation` to the choices its parameter takes, after every one
    /// held.
    ///
    /// # Errors
    ///
    /// Where a regulation of its name is already held, saying so; nothing
    /// is added.
    pub fn hold(&mut self, regulation: Box<dyn Regulation>) -> Result<(), String> {
        self.regulations.hold(regulation)
    }
}

impl Default for RegulationReport {
    /// Over no regulation yet: each is handed in by whoever composes.
    fn default() -> Self {
        Self::new(Regulations::default())
    }
}

impl Report for RegulationReport {
    fn name(&self) -> &'static str {
        NAME
    }

    fn covers(&self) -> &'static str {
        "For each requirement of a regulation, the evidence or the gap a node's configuration \
         shows, and the actions that close a gap."
    }

    fn data(&self) -> Data<'_> {
        Data::Quest(Some(self))
    }

    fn regulated(&mut self) -> Option<&mut RegulationReport> {
        Some(self)
    }
}

impl Probe for RegulationReport {
    fn parameter(&self) -> Option<(&str, Vec<&str>)> {
        Some(("regulation", self.regulations.names().collect()))
    }

    fn row(&self) -> &'static str {
        ROW
    }

    fn levels(&self) -> &[&str] {
        LEVELS
    }

    fn open(
        &self,
        installation: &dyn Installation,
        parameter: Option<&str>,
        row: Option<&str>,
    ) -> Result<Value, String> {
        let quest = RegulationQuest::of(&self.regulations, parameter.unwrap_or_default())?;
        answered(quest.probe(installation), row)
    }
}

/// What the Regulation Quest found, as every opened Report answers
/// ([`Sheet`]): the regulation with its tally of each state, a row per
/// requirement, its detail the citation, and the requirement named `row` in
/// full where one is. Each row takes its finding whole, copying nothing.
///
/// # Errors
/// Where no requirement is named `row`, naming those there are: the
/// public [`Sheet::answered`]'s refusal, forwarded.
fn answered(probed: Probed<'_>, row: Option<&str>) -> Result<Value, String> {
    Sheet {
        title: probed.title.into(),
        row: ROW,
        detail: "citation",
        states: &State::WORDS,
        lines: probed
            .found
            .into_iter()
            .map(|found| Line::found(found.name, found.citation, found.finding))
            .collect(),
    }
    .answered(row)
}

/// What a row of the Regulation Report is.
const ROW: &str = "requirement";

#[cfg(test)]
mod tests;
