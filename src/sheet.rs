//! What every Report opened through `xmip_operate.h` section 25 answers, at
//! its levels (ADR-0072, amendments 2026-11-10 and 2026-12-09): a title, a
//! tally of each state, a row per thing it presents, each with its name,
//! its detail and its state, and one row in full — what was found, what is
//! behind it and the actions that close a gap. Shaped here once, so the
//! Regulation Report's requirements, the Parties, the certificates and
//! every Report a module adds answer alike, and a surface shows each with
//! no code of its own. Which states there are, what a row is called and
//! what its detail is called are each Report's own words, which the answer
//! carries.
//!
//! A row borrows what it reads from what was opened, and owns only the
//! words it composes.

use std::borrow::Cow;

use serde_json::{Map, Value, json};

use crate::finding::{Action, Behind, Finding};
use crate::refusal::Refusal;

/// One row: what it is, in a few words, its detail, its state, and in full
/// what was found, what is behind it and the actions that close it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// Its name: unique among the rows of one answer.
    pub name: Cow<'a, str>,
    /// Its detail, in a few words: a requirement's citation, when a
    /// certificate ends.
    pub detail: Cow<'a, str>,
    /// Its state, one of the Report's own.
    pub state: &'static str,
    /// What was found, in a sentence or two.
    pub says: Cow<'a, str>,
    /// What it rests on.
    pub behind: Vec<Behind<'a>>,
    /// What closes it, where it is a gap.
    pub actions: Vec<Action<'a>>,
}

impl<'a> Line<'a> {
    /// The row `name`, its detail `detail`, saying what `finding` found.
    #[must_use]
    pub fn found(
        name: impl Into<Cow<'a, str>>,
        detail: impl Into<Cow<'a, str>>,
        finding: Finding<'a>,
    ) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            state: finding.state.words(),
            says: finding.says,
            behind: finding.behind,
            actions: finding.actions,
        }
    }
}

/// What a Report opened answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet<'a> {
    /// What was opened, said.
    pub title: Cow<'a, str>,
    /// What a row is called: `requirement`, `Party`.
    pub row: &'static str,
    /// What a row's detail is called: `citation`, `ends`.
    pub detail: &'static str,
    /// Every state a row may be in, in the order the tally counts them.
    pub states: &'static [&'static str],
    /// A row per thing it presents, in the Report's order.
    pub lines: Vec<Line<'a>>,
}

impl Sheet<'_> {
    /// The first two levels as section 25's JSON — the title, the word a
    /// row's detail is called, the tally of every state in the Report's
    /// order and the rows — and, where `row` names one, that row in full as
    /// `full`. What a row is called the open answers from the Report's
    /// entry ([`crate::catalog::Probe::row`]).
    ///
    /// # Errors
    /// Where no row is named `row`, naming those there are.
    pub fn answered(&self, row: Option<&str>) -> Result<Value, String> {
        let full = row
            .map(|name| {
                self.lines
                    .iter()
                    .find(|line| line.name == name)
                    .map(full)
                    .ok_or_else(|| {
                        Refusal::NoneNamed {
                            what: self.row,
                            name,
                            names: self.lines.iter().map(|line| &*line.name).collect(),
                        }
                        .to_string()
                    })
            })
            .transpose()?;
        let tally = self
            .states
            .iter()
            .map(|state| {
                let count = self
                    .lines
                    .iter()
                    .filter(|line| line.state == *state)
                    .count();
                json!({ "state": state, "count": count })
            })
            .collect();
        let rows = self
            .lines
            .iter()
            .map(|line| json!({ "name": line.name, "detail": line.detail, "state": line.state }))
            .collect();
        let mut answer = Map::with_capacity(5);
        answer.insert("title".to_owned(), Value::from(&*self.title));
        answer.insert("detail".to_owned(), Value::from(self.detail));
        answer.insert("tally".to_owned(), Value::Array(tally));
        answer.insert("rows".to_owned(), Value::Array(rows));
        if let Some(full) = full {
            answer.insert("full".to_owned(), full);
        }
        Ok(Value::Object(answer))
    }
}

/// One row in full.
fn full(line: &Line<'_>) -> Value {
    let mut full = json!({
        "name": line.name, "detail": line.detail, "state": line.state, "says": line.says,
    });
    full["behind"] = line.behind.iter().map(behind).collect();
    full["actions"] = line.actions.iter().map(action).collect();
    full
}

fn behind(behind: &Behind<'_>) -> Value {
    match behind {
        Behind::Location { side, name } => {
            json!({ "kind": "location", "side": side.word(), "name": name })
        }
        Behind::Stream(stream) => json!({ "kind": "stream", "stream": stream.to_string() }),
        Behind::Setting { key, value } => json!({ "kind": "setting", "key": key, "value": value }),
        Behind::Record(record) => json!({ "kind": "record", "record": record }),
        Behind::Figure {
            scope,
            counted,
            value,
        } => json!({ "kind": "figure", "scope": scope, "counted": counted, "value": value }),
    }
}

fn action(action: &Action<'_>) -> Value {
    let kind = action.kind().word();
    match action {
        Action::Configure { setting, says } => {
            json!({ "kind": kind, "setting": setting, "says": says })
        }
        Action::Outside { says } => json!({ "kind": kind, "says": says }),
    }
}

#[cfg(test)]
mod tests;
