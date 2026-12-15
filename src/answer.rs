//! The list of every Report, and one opened, as `xmip_operate.h` section 25
//! answers them (ADR-0072, amendment 2026-11-10): JSON in memory only
//! (ADR-0031 clause 2), shaped here once for every surface, as the audit's
//! page is shaped in the audit capability. A surface shows the words it is
//! given — a kind's name and meaning, what to expect of an entry, a state,
//! what a row and its detail are called, what opening it did — and keeps no
//! list of its own. What a Report found it shapes as a `sheet::Sheet`, the
//! Regulation Report's in `regulation.rs`; this adds what every opened
//! Report says.

use std::borrow::Cow;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::catalog::{Data, Kind, LastProbes, Probe, Report, Reports};
use crate::quest::Installation;
use crate::refusal::{self, Refusal};

/// What an entry not yet available says it is.
pub const NOT_YET: &str = "not yet available";

/// What a Quest's entry never probed says.
pub const NOT_PROBED: &str = "not probed yet";

/// What a Quest's entry says where its last probe could not be read.
pub const UNREAD: &str = "last probe could not be read";

/// Every Report in `reports`, alphabetically by name, each with its kind and each Quest's last
/// probe as `last` says it; or, where `report` names one, that one alone.
/// Where `last` could not be read, every Report is listed all the same and
/// the answer says why, as `unread`.
///
/// # Errors
/// One sentence opening REFUSED where no Report is named `report`, naming
/// those there are.
pub fn listed(
    reports: &Reports,
    last: &dyn LastProbes,
    report: Option<&str>,
) -> Result<String, String> {
    let kinds: Vec<Value> = Kind::ALL
        .iter()
        .map(|kind| {
            json!({
                "kind": kind.number(), "word": kind.word(), "name": kind.name(),
                "meaning": kind.meaning(),
            })
        })
        .collect();
    let entries: Vec<Value> = if let Some(report) = report {
        let held = held(reports, report).map_err(|refused| refused.to_string())?;
        vec![entry(held, last)]
    } else {
        let mut ordered: Vec<&dyn Report> = reports.iter().collect();
        ordered.sort_by(|left, right| left.name().cmp(right.name()));
        ordered.into_iter().map(|held| entry(held, last)).collect()
    };
    let mut answer = Value::Object(Map::with_capacity(3));
    answer["kinds"] = Value::Array(kinds);
    answer["reports"] = Value::Array(entries);
    if let Some(unread) = last.unread() {
        answer["unread"] = json!(unread);
    }
    Ok(answer.to_string())
}

/// The Report named `report`: the one refusal of a name, which listing one
/// and opening one both give.
fn held<'r: 'n, 'n>(reports: &'r Reports, report: &'n str) -> Result<&'r dyn Report, Refused<'n>> {
    reports.named(report).ok_or_else(|| {
        Refused::Unnamed(Refusal::NoneNamed {
            what: "Report",
            name: report,
            names: reports.iter().map(Report::name).collect(),
        })
    })
}

/// Why section 25 refuses to list or open a Report: one sentence opening
/// REFUSED, as a surface shows it, its words written here once.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Refused<'r> {
    /// No Report is named so, naming those there are.
    Unnamed(Refusal<'r>),
    /// Another reader presents it, and it is opened there.
    ReadElsewhere { report: &'r str, reader: &'r str },
    /// It is not yet available.
    NotYet { report: &'r str },
    /// Its parameter is missing, or none of its choices.
    Choice {
        report: &'r str,
        name: &'r str,
        given: Option<&'r str>,
        choices: Vec<&'r str>,
    },
    /// It takes no parameter, and was given one.
    NoParameter { report: &'r str, given: &'r str },
    /// Opening it refused, in its own words.
    Open(String),
}

impl Display for Refused<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("REFUSED: ")?;
        match self {
            Self::Unnamed(refusal) => write!(f, "{refusal}")?,
            Self::ReadElsewhere { report, reader } => write!(
                f,
                "the {report} Report presents data that already exists, which {reader} reads; \
                 it is opened there"
            )?,
            Self::NotYet { report } => write!(f, "the {report} Report is {NOT_YET}")?,
            Self::Choice {
                report,
                name,
                given,
                choices,
            } => {
                if let Some(given) = given {
                    write!(f, "'{given}' is no {name}; ")?;
                }
                write!(f, "the {report} Report takes its {name}, one of: ")?;
                refusal::listed(f, choices)?;
            }
            Self::NoParameter { report, given } => write!(
                f,
                "the {report} Report takes no parameter, and was given '{given}'"
            )?,
            Self::Open(said) => f.write_str(said)?,
        }
        f.write_str(".")
    }
}

impl Error for Refused<'_> {}

/// One entry of the list.
fn entry(report: &dyn Report, last: &dyn LastProbes) -> Value {
    let data = report.data();
    let mut said = json!({
        "name": report.name(), "covers": report.covers(), "kind": data.kind().number(),
        "available": data.available(),
    });
    if let Some(probe) = data.opened() {
        if let Some((name, choices)) = probe.parameter() {
            said["parameter"] = json!({ "name": name, "choices": choices });
        }
        said["row"] = json!(probe.row());
        said["levels"] = json!(probe.levels());
    }
    match data {
        Data::Existing(Some(reader)) => said["read_by"] = json!(reader),
        Data::Existing(None) | Data::Quest(None) => said["expect"] = json!(NOT_YET),
        // Quick, so nothing to expect: it is read in what reading takes.
        Data::Read(_) => {}
        Data::Quest(Some(_)) => {
            said["expect"] = json!(if last.unread().is_some() {
                UNREAD
            } else {
                NOT_PROBED
            });
            if let Some((took, at)) = last.last(report.name()) {
                said["took_ms"] = json!(took);
                said["probed_at"] = json!(at);
                said["expect"] = json!(expected(took));
            }
        }
    }
    said
}

/// What to expect of a Quest whose last probe took `took` milliseconds.
fn expected(took: u64) -> Cow<'static, str> {
    if took == 0 {
        Cow::Borrowed("last probe took under 1 ms")
    } else {
        Cow::Owned(format!("last probe took {took} ms"))
    }
}

/// What opens the Report named `report`, given `parameter` — a Report it
/// reads, or its Quest — with its kind: everything opening it asks that
/// needs no installation, so a caller asks it before it reads one.
///
/// # Errors
/// One sentence opening REFUSED: no Report is named so, naming those there
/// are; it is not yet available; another reader presents it, naming that
/// reader; `parameter` is missing, or none of its choices, or given to a
/// Report that takes none.
pub fn probe_of<'r>(
    reports: &'r Reports,
    report: &str,
    parameter: Option<&str>,
) -> Result<(Kind, &'r dyn Probe), String> {
    opening(reports, report, parameter).map_err(|refused| refused.to_string())
}

/// What opens the Report named `report` ([`probe_of`]), its refusal a
/// value.
fn opening<'r: 'n, 'n>(
    reports: &'r Reports,
    report: &'n str,
    parameter: Option<&'n str>,
) -> Result<(Kind, &'r dyn Probe), Refused<'n>> {
    let data = held(reports, report)?.data();
    let probe = match data {
        Data::Read(probe) | Data::Quest(Some(probe)) => probe,
        Data::Existing(Some(reader)) => return Err(Refused::ReadElsewhere { report, reader }),
        Data::Existing(None) | Data::Quest(None) => return Err(Refused::NotYet { report }),
    };
    match (probe.parameter(), parameter) {
        (Some((name, choices)), given) if !given.is_some_and(|given| choices.contains(&given)) => {
            Err(Refused::Choice {
                report,
                name,
                given,
                choices,
            })
        }
        (None, Some(given)) => Err(Refused::NoParameter { report, given }),
        _ => Ok((data.kind(), probe)),
    }
}

/// The Report named `report` opened: what opens it ([`probe_of`]) reads or
/// probes `installation` for the choice `parameter`, and answers its first
/// two levels and, for the row named `row`, its third; with what a row is
/// called, what was done — `read` or `probed`, its kind's word — and how
/// long it took.
///
/// # Errors
/// As [`probe_of`] refuses; and where `row` is none of its rows, in one
/// sentence opening REFUSED.
pub fn opened(
    reports: &Reports,
    report: &str,
    parameter: Option<&str>,
    row: Option<&str>,
    installation: &dyn Installation,
) -> Result<(String, Duration), String> {
    let (kind, probe) = probe_of(reports, report, parameter)?;
    let started = Instant::now();
    let found = probe
        .open(installation, parameter, row)
        .map_err(|said| Refused::Open(said).to_string())?;
    let took = started.elapsed();
    let mut answer = json!({
        "report": report,
        "node": installation.configuration().service.node_name,
        "row": probe.row(),
        "done": kind.done(),
        "took_ms": milliseconds(took),
    });
    if let Some(parameter) = parameter {
        answer["parameter"] = json!(parameter);
    }
    if let (Value::Object(answer), Value::Object(found)) = (&mut answer, found) {
        answer.extend(found);
    }
    Ok((answer.to_string(), took))
}

/// `took` in whole milliseconds, as the answer and the audit say it.
#[must_use]
pub fn milliseconds(took: Duration) -> u64 {
    u64::try_from(took.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;
