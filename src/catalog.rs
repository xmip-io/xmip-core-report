//! Every Report in one list, each saying whether it is quick or takes
//! longer (ADR-0072, amendment 2026-11-10).
//!
//! A Report presents existing data; a Quest probes for data to present in
//! a Report (`doc/terminology.md`, *Report and Quest*). A Report of what
//! Xmip already keeps — the audit, the Dead Message Queue, what the nodes
//! measured — is quick; one of what a Quest probes first takes longer.
//! Which a Report is follows from what it holds, its [`Data`]: nothing
//! declares a kind of its own and nothing reads one from a name. A quick
//! Report is presented by a reader of its own, or read and answered by
//! section 25's open as a Quest's is, its [`Probe`] reading what exists and
//! probing nothing (amendment 2026-12-09). The list is composed above the
//! Reports, by whatever lists them — Xmip's own by the runtime — each
//! Report a module of its own beneath this one, held through the
//! [`Report`] seam, or an entry declared by its name alone, [`Listed`]
//! (amendment 2026-12-09); a module adds a Report or a Quest with
//! [`Reports::with`], and a regulation the Regulation Report takes with
//! [`Reports::regulate`]. A Report not built is listed and says so.

use std::fmt::{self, Debug, Formatter};

use abi::operate::report;
use serde_json::Value;

use crate::quest::Installation;
use crate::refusal::Refusal;
use crate::regulation::{Regulation, RegulationReport};

/// What a Report presents: Xmip's own fixed answer, so a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Data that already exists: quick.
    ExistingData,
    /// What a Quest probes first: it takes longer.
    Quest,
}

impl Kind {
    /// Both, in the order a list shows them.
    pub const ALL: [Self; 2] = [Self::ExistingData, Self::Quest];

    /// Its number, `XmipReportKind` in `xmip_operate.h` section 25.
    #[must_use]
    pub const fn number(self) -> i32 {
        match self {
            Self::ExistingData => report::kind::EXISTING_DATA,
            Self::Quest => report::kind::QUEST,
        }
    }

    /// Its word, as an answer names it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ExistingData => "existing-data",
            Self::Quest => "quest",
        }
    }

    /// Its name: what its icon is called, which a text surface shows in
    /// its place.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ExistingData => "Report",
            Self::Quest => "Probing report",
        }
    }

    /// What it means, as a surface's legend says it.
    #[must_use]
    pub const fn meaning(self) -> &'static str {
        match self {
            Self::ExistingData => "Presents data that already exists",
            Self::Quest => "Presents what a Quest probes first",
        }
    }

    /// What opening one does, as an opened Report says it was done:
    /// `read in 2 ms`, `probed in 4 ms`.
    #[must_use]
    pub const fn done(self) -> &'static str {
        match self {
            Self::ExistingData => "read",
            Self::Quest => "probed",
        }
    }
}

/// A Report: its name, what it covers, and what it holds.
pub trait Report: Send + Sync {
    /// The name an operator chooses it by: `Audit`, `Regulation`.
    fn name(&self) -> &str;

    /// What it covers, in a sentence.
    fn covers(&self) -> &str;

    /// What it holds, which its kind and whether it is available follow
    /// from.
    fn data(&self) -> Data<'_>;

    /// The Regulation Report, where this is it: how a regulation a module
    /// adds reaches its choices ([`Reports::regulate`]). None for every
    /// other Report.
    fn regulated(&mut self) -> Option<&mut RegulationReport> {
        None
    }
}

/// What a Report holds.
#[derive(Clone, Copy)]
pub enum Data<'r> {
    /// Data that already exists, presented by the reader whose
    /// `xmip_operate.h` entrypoint this names: `xmip_audit_read_v1`. `None`
    /// where no reader presents it.
    Existing(Option<&'r str>),
    /// Data that already exists, read and answered by section 25's open:
    /// what `Probe` reads it probes nothing, and a surface opens it as it
    /// opens a Quest's (ADR-0072, amendment 2026-12-09).
    Read(&'r dyn Probe),
    /// What a Quest probes. `None` where no Quest probes it.
    Quest(Option<&'r dyn Probe>),
}

impl Debug for Data<'_> {
    /// Each by what it holds; a probe by what its rows are called.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Existing(reader) => f.debug_tuple("Existing").field(reader).finish(),
            Self::Read(probe) => f.debug_tuple("Read").field(&probe.row()).finish(),
            Self::Quest(Some(probe)) => f.debug_tuple("Quest").field(&probe.row()).finish(),
            Self::Quest(None) => f.write_str("Quest(None)"),
        }
    }
}

impl<'r> Data<'r> {
    /// The kind it makes its Report.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        match self {
            Self::Existing(_) | Self::Read(_) => Kind::ExistingData,
            Self::Quest(_) => Kind::Quest,
        }
    }

    /// Whether its Report can be opened: a reader presents it, section 25
    /// reads it, or a Quest probes it.
    #[must_use]
    pub const fn available(&self) -> bool {
        matches!(
            self,
            Self::Existing(Some(_)) | Self::Read(_) | Self::Quest(Some(_))
        )
    }

    /// What section 25's open answers it with, where it opens it: a
    /// Report it reads, or a Quest's.
    #[must_use]
    pub const fn opened(&self) -> Option<&'r dyn Probe> {
        match self {
            Self::Read(probe) | Self::Quest(Some(probe)) => Some(*probe),
            Self::Existing(_) | Self::Quest(None) => None,
        }
    }
}

/// A Report section 25 opens, as the list holds it and a surface opens it:
/// a Quest probing, or a Report reading data that already exists; whatever
/// it finds, answered at the level a surface asks for, as a
/// [`crate::sheet::Sheet`] answers. A Quest's own `Found` differs from one
/// Quest to the next, so the list holds this in its place.
pub trait Probe: Send + Sync {
    /// What its parameter is called and the choices it takes —
    /// `("regulation", ["GDPR"])` — or none where it takes none.
    fn parameter(&self) -> Option<(&str, Vec<&str>)>;

    /// What one row of its second level is called: `requirement`.
    fn row(&self) -> &str;

    /// Its levels, the first first.
    fn levels(&self) -> &[&str];

    /// Open `installation` for the choice `parameter`, answering the first
    /// two levels, and the third for the row named `row` where one is: a
    /// JSON object, which a surface shows member by member where it holds
    /// the members `xmip_operate.h` section 25 names — a `title`, what a
    /// row's `detail` is called, a `tally` of `{"state","count"}`, `rows`
    /// and one row in `full` — and passes on whole; a
    /// [`crate::sheet::Sheet`] answers them all. [`crate::answer::probe_of`]
    /// has held `parameter` to its choices.
    ///
    /// # Errors
    /// A choice or a row that is none, in a sentence naming those there
    /// are.
    fn open(
        &self,
        installation: &dyn Installation,
        parameter: Option<&str>,
        row: Option<&str>,
    ) -> Result<Value, String>;
}

/// When each Report's Quest last probed, as whoever keeps that record says:
/// handed in (ADR-0068), so the list reads no store of its own.
pub trait LastProbes {
    /// The last probe of the Report named `report`: how long it took, in
    /// milliseconds, and when, in RFC 3339; none where it was never probed.
    fn last(&self, report: &str) -> Option<(u64, String)>;

    /// Why the last probes could not be read, in one sentence opening
    /// FAILED, where they could not; every Report is listed all the same.
    fn unread(&self) -> Option<&str> {
        None
    }
}

/// A Report a list declares by its name, what it covers and what it holds:
/// one a module of its own reads, by its [`Probe`]; one a reader of its
/// own presents, by its entrypoint; or one not built yet (ADR-0072,
/// amendment 2026-12-09).
#[derive(Clone, Copy, Debug)]
pub struct Listed {
    /// The name an operator chooses it by: `Audit`.
    pub name: &'static str,
    /// What it covers, in a sentence.
    pub covers: &'static str,
    /// What it holds.
    pub data: Data<'static>,
}

impl Report for Listed {
    fn name(&self) -> &'static str {
        self.name
    }

    fn covers(&self) -> &'static str {
        self.covers
    }

    fn data(&self) -> Data<'_> {
        self.data
    }
}

/// Every Report a list holds, in the order it holds them: none to begin
/// with ([`Reports::default`]), each added by whatever composes the list.
#[derive(Default)]
pub struct Reports {
    held: Vec<Box<dyn Report>>,
}

impl Debug for Reports {
    /// Every Report by its name, in the list's order.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.iter().map(Report::name))
            .finish()
    }
}

impl Reports {
    /// The same list with `report` added after every one held.
    ///
    /// # Errors
    /// Where a Report of its name is already held, saying so.
    pub fn with(mut self, report: Box<dyn Report>) -> Result<Self, String> {
        self.hold(report)?;
        Ok(self)
    }

    /// Add `report` after every one held.
    ///
    /// # Errors
    /// Where a Report of its name is already held, saying so; nothing is
    /// added.
    pub fn hold(&mut self, report: Box<dyn Report>) -> Result<(), String> {
        if self.named(report.name()).is_some() {
            return Err(Refusal::AlreadyHeld {
                what: "Report",
                name: report.name(),
            }
            .to_string());
        }
        self.held.push(report);
        Ok(())
    }

    /// Add `regulation` to the Regulation Report's choices, after every one
    /// it takes: how a regulation in a module of its own reaches every
    /// surface (ADR-0072, amendment 2026-12-09).
    ///
    /// # Errors
    /// Where the list holds no Regulation Report, or it takes a regulation
    /// of that name already, saying so; nothing is added.
    pub fn regulate(&mut self, regulation: Box<dyn Regulation>) -> Result<(), String> {
        match self.held.iter_mut().find_map(|held| held.regulated()) {
            Some(report) => report.hold(regulation),
            None => Err(format!(
                "no Regulation Report is listed to take '{}'",
                regulation.name()
            )),
        }
    }

    /// The Report named `name`, where one is held.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&dyn Report> {
        self.iter().find(|held| held.name() == name)
    }

    /// Every Report, in the order the list shows them.
    pub fn iter(&self) -> impl Iterator<Item = &dyn Report> {
        self.held.iter().map(AsRef::as_ref)
    }
}

#[cfg(test)]
mod tests;
