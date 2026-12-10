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

use serde_json::{Value, json};

use crate::finding::{Action, Behind, Finding};

/// One row: what it is, in a few words, its detail, its state, and in full
/// what was found, what is behind it and the actions that close it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Its name: unique among the rows of one answer.
    pub name: String,
    /// Its detail, in a few words: a requirement's citation, when a
    /// certificate ends.
    pub detail: String,
    /// Its state, one of the Report's own.
    pub state: &'static str,
    /// What was found, in a sentence or two.
    pub says: String,
    /// What it rests on.
    pub behind: Vec<Behind>,
    /// What closes it, where it is a gap.
    pub actions: Vec<Action>,
}

impl Line {
    /// The row `name`, its detail `detail`, saying what `finding` found.
    #[must_use]
    pub fn found(name: impl Into<String>, detail: impl Into<String>, finding: &Finding) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            state: finding.state().words(),
            says: finding.says().to_string(),
            behind: finding.behind().to_vec(),
            actions: finding.actions().to_vec(),
        }
    }
}

/// What a Report opened answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// What was opened, said.
    pub title: String,
    /// What a row is called: `requirement`, `Party`.
    pub row: &'static str,
    /// What a row's detail is called: `citation`, `ends`.
    pub detail: &'static str,
    /// Every state a row may be in, in the order the tally counts them.
    pub states: &'static [&'static str],
    /// A row per thing it presents, in the Report's order.
    pub lines: Vec<Line>,
}

impl Sheet {
    /// The first two levels as section 25's JSON — the title, the word a
    /// row's detail is called, the tally of every state in the Report's
    /// order and the rows — and, where `row` names one, that row in full as
    /// `full`. What a row is called the open answers from the Report's
    /// entry ([`crate::catalog::Probe::row`]).
    ///
    /// # Errors
    /// Where no row is named `row`, naming those there are.
    pub fn answered(&self, row: Option<&str>) -> Result<Value, String> {
        let tally: Vec<Value> = self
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
        let rows: Vec<Value> = self
            .lines
            .iter()
            .map(|line| json!({ "name": line.name, "detail": line.detail, "state": line.state }))
            .collect();
        let mut answer = json!({
            "title": self.title, "detail": self.detail, "tally": tally, "rows": rows,
        });
        if let Some(name) = row {
            let line = self
                .lines
                .iter()
                .find(|line| line.name == name)
                .ok_or_else(|| {
                    let names: Vec<&str> =
                        self.lines.iter().map(|line| line.name.as_str()).collect();
                    format!(
                        "no {} is named '{name}'; there are: {}",
                        self.row,
                        names.join(", ")
                    )
                })?;
            answer["full"] = full(line);
        }
        Ok(answer)
    }
}

/// One row in full.
fn full(line: &Line) -> Value {
    json!({
        "name": line.name, "detail": line.detail, "state": line.state, "says": line.says,
        "behind": line.behind.iter().map(behind).collect::<Vec<_>>(),
        "actions": line.actions.iter().map(action).collect::<Vec<_>>(),
    })
}

fn behind(behind: &Behind) -> Value {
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

fn action(action: &Action) -> Value {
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
