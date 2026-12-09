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
//! probing nothing (amendment 2026-12-09). Xmip's own are
//! [`Reports::standard`], and a module adds a Report or a Quest with
//! [`Reports::with`]. A Report not built is listed and says so.

use abi::operate::{audit, dead_message, report};
use serde_json::Value;

use crate::expiring::{self, ExpiringReport};
use crate::parties::{self, PartiesReport};
use crate::quest::Installation;
use crate::regulation::RegulationReport;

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

/// One of Xmip's own Reports, other than the Regulation Report.
#[derive(Clone, Copy)]
struct Own {
    name: &'static str,
    covers: &'static str,
    data: Data<'static>,
}

impl Report for Own {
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

/// Xmip's own Reports of data that already exists, in the order the list
/// shows them (ADR-0072, amendment 2026-11-12: what an operator or an
/// auditor asks, never a second copy of a view).
const QUICK: [Own; 6] = [
    Own {
        name: "Audit",
        covers: "What every Xmip program recorded, with each record's severity (information, \
                 warning or error), action and phase, over a time range.",
        data: Data::Existing(Some(audit::AUDIT_READ_ENTRYPOINT)),
    },
    // The abbreviation the bar shows beside the whole name, so a novice reads
    // that they are the same (ADR-0072, amendment 2026-12-08).
    Own {
        name: "Dead Message Queue (DMQ)",
        covers: "The Messages no Subscription matched, kept in each node's Dead Message Queue.",
        data: Data::Existing(Some(dead_message::DEAD_MESSAGES_ENTRYPOINT)),
    },
    Own {
        name: "Throughput and latency",
        covers: "Each integration's deliveries and the time from a document's drop to its \
                 arrival, and each send's steps, as the nodes measured them.",
        data: Data::Existing(None),
    },
    Own {
        name: "Capacity",
        covers: "Each Storage node's size, each queue's depth, and how fast each grows.",
        data: Data::Existing(None),
    },
    // Read by section 25 itself: no view presents them (amendment
    // 2026-12-09).
    Own {
        name: expiring::NAME,
        covers: expiring::COVERS,
        data: Data::Read(&ExpiringReport),
    },
    Own {
        name: parties::NAME,
        covers: parties::COVERS,
        data: Data::Read(&PartiesReport),
    },
];

/// Xmip's own Reports a Quest probes for after the Regulation Report, in
/// the order the list shows them: none built yet. Security takes in each
/// identity context and the isolation rules evaluated on it (ADR-0022
/// clause 5); Resilience what Redundancy and Fail Over were named for; the
/// Dependency Quest every gap per integration (ADR-0072, amendment
/// 2026-11-11), what Sanity was named for.
const QUESTS: [Own; 4] = [
    Own {
        name: "Firewall",
        covers: "Every TCP and UDP port, every path a file-based Location touches and every \
                 protocol a node opens or reaches, inbound and outbound.",
        data: Data::Quest(None),
    },
    Own {
        name: "Security",
        covers: "Every identity context, its class and where it runs, and every isolation \
                 rule evaluated on it with its result.",
        data: Data::Quest(None),
    },
    Own {
        name: "Resilience",
        covers: "Every single point of failure, each standby's lag behind its primary, and \
                 what a failover would lose.",
        data: Data::Quest(None),
    },
    Own {
        name: "Dependency",
        covers: "How each integration is connected within Xmip, and every gap in it with the \
                 action that closes it.",
        data: Data::Quest(None),
    },
];

/// Every Report: Xmip's own and every one a module adds.
#[derive(Default)]
pub struct Reports {
    held: Vec<Box<dyn Report>>,
}

impl Reports {
    /// Xmip's own: the quick ones, then the Regulation Report, then the
    /// other Quests.
    #[must_use]
    pub fn standard() -> Self {
        let own = |own: &Own| Box::new(*own) as Box<dyn Report>;
        let mut held: Vec<Box<dyn Report>> = QUICK.iter().map(own).collect();
        held.push(Box::new(RegulationReport::default()));
        held.extend(QUESTS.iter().map(own));
        Self { held }
    }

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
            return Err(format!(
                "a Report named '{}' is already held",
                report.name()
            ));
        }
        self.held.push(report);
        Ok(())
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
