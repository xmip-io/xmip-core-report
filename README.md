# xmip-core-report

Reporting: what happened over a period, and what an installation shows when
a Quest probes it. A Report presents existing data; a Quest probes for data
to present in a Report. Which Reports and Quests exist, and how each is
derived, is [doc/reports.md](doc/reports.md); `doc/architecture/observability-model.md`
section 8 governs it.

Reporting is the historical counterpart of observation, not a second audit:
observation answers what is happening, audit is the durable record, and a
report is what a security review board or an auditor reads over a period.
A `ReportRecord` is a typed record tied to a Journey and a Message with its
fields, and a `ReportDataSink` receives them; the reports themselves are
derived from configuration and records, never authored by hand.

## The Quest seam and the Regulation Quest

The Quest seam is here (ADR-0072): a `Quest` probes an `Installation`
handed to it — a node's configuration as `xmip-core-configure` reads it,
and what a Location's technology declares of its wire and how each data
domain is kept at rest — and changes nothing. The first Quest is the
Regulation Quest, `RegulationQuest`
([built, not in the assembled service](../../../../doc/architecture/estate-map.md#regulation-quest)):
one Quest, the regulation a parameter from an open set, `Regulations`, to
which a module adds its own `Regulation`. Each requirement cites its
article and is found as evidence, a gap or not applicable, with the
Locations, Streams, settings and records behind it and the actions that
close a gap, which the operator applies. It never judges whether an
installation meets a regulation. Xmip's own are GDPR (the General Data
Protection Regulation), `gdpr.rs`, the first; PDL, `pdl.rs`; the CLOUD
Act, `cloud_act.rs`; e-Evidence, `e_evidence.rs`; the Data Act's Chapter
VII, `data_act.rs`; and the AI Act, `ai_act.rs` (ADR-0072, amendment
2026-12-08). What more than one asks is probed once: the four exposure
requirements the CLOUD Act, e-Evidence and the Data Act cite
(`exposure.rs`), encryption in transit (`encryption_in_transit.rs`), where
each data domain is kept (`kept.rs`), and a requirement Xmip does not close
itself, whose action says what closes it outside Xmip today (`outside.rs`;
ADR-0072, amendment 2026-12-09).

```rust
let regulations = Regulations::standard();
let probed = RegulationQuest::of(&regulations, "GDPR")?.probe(&installation);
let tally = probed.tally();                      // the regulation
for row in probed.rows() { /* name, citation, state */ }  // its requirements
let one = probed.requirement("Encryption at rest");       // one requirement
```

## Every Report in one list

`Reports` (`catalog.rs`) is the list (ADR-0072, amendment 2026-11-10),
Xmip's own in `Reports::standard()` and a module's added with
`Reports::with`; a `Report` has a name, what it covers, and its `Data`. Its
kind follows from that data and nothing else:

- `Data::Existing` presents data that already exists — `Kind::ExistingData`,
  shown *Report* — named by the `xmip_operate.h` entrypoint of the reader
  that presents it.
- `Data::Read` presents data that already exists and no view presents —
  `Kind::ExistingData` too — through a `Probe` that reads it, which section
  25 opens itself (ADR-0072, amendment 2026-12-09).
- `Data::Quest` presents what a Quest probes first — `Kind::Quest`, shown
  *Probing report* — through a `Probe`, a Quest as a list holds it: its
  parameter and choices, what a row of its second level is called, its
  levels, and `open`.

`Data::Existing` and `Data::Quest` hold `None` where it is not built yet,
and the entry is listed and says *not yet available*. Every opened Report
answers in one shape, a `Sheet` (`sheet.rs`): its title, the word its
detail column is called, its tally — each of its states in order, one with
none in it included — a `Line` per row, its name, detail and state, and one
row in full with what is behind it and the actions that close it, each a
setting to configure or what closes the gap outside Xmip. The Regulation
Quest is listed as the Regulation Report, `RegulationReport`, its
parameter the regulation, its row a requirement and its detail the
citation, the example a module's Report follows.

A Report reading a cluster's `cluster.xmip` whole is a `Whole`
(`whole.rs`), taking no parameter, its rows findings in `State::WORDS`,
refusing a node's own configuration (ADR-0072, amendment 2026-12-09). Three
are Xmip's own, each a module of its own nested here, which
xmip-core-operate, the library every surface loads, carries into the
runtime's list after `Reports::standard()`, since a platform service
depends on no technology: **Security**
(`xmip-core-report-security`, `security/`), a row per node with its
identity contexts and ADR-0022's clauses 3 and 4 evaluated on them;
**Resilience** (`xmip-core-report-resilience`, `resilience/`), a row per
part — each role, Xmip Storage, its standbys' lag and each piece of work —
a gap where one node stands; and **Dependency**
(`xmip-core-report-application-dependency`, `application-dependency/`), a
row per Xmip Application with what it connects and every gap in it, its
module named for its rows since the manifest's `dependency` is a module's
own key. Each presents only: what it presents is read where its concern
lives — `configure::residence` and `xcore::Residency`,
`configure::redundancy`, `configure::dependency` — and the mechanisms a
context is read by are the ones the program composing the installation
links (`Installation::mechanisms`). Under `test-support`, `fixture` is the
installation a test composes, for a Report module's tests.

`answer.rs` answers the list, or one entry of it by name, and one Report
opened as JSON, as `xmip_operate.h` section 25 says: each kind's words, and
for each entry what to expect — a Quest's last probe, as `LastProbes` says
it, handed in by whoever keeps the record, or that it could not be read,
every Report listed all the same; an opened Report says what a row is
called and whether it was read or probed (`Kind::done`).
`answer::probe_of` is every refusal of an open that needs no installation —
a name that is none, in the one sentence the list refuses it in too, a
Report not yet available or presented by another reader, a parameter it
does not take — so a caller refuses before it reads anything.

## On the surfaces

The runtime's library (`xmip-core-runtime`, `src/report.rs`) serves the
list through `xmip_report_v1`, composing what a Report reads or a Quest
probes from a node's configuration file and recording each opening in the
audit — `report.read` or `quest.probe` — whose last probe of each Quest is
the time to expect. The command line, which is Rust, reads it
from the runtime itself as `xmip report`; every .NET surface reads it
through `ReportCatalog` in `Xmip.Surface` (`xmip-core-operate`): PowerShell
as `Get-XmipReport`, and the GUI, the web's and the desktop's alike, as the
Reports view (`/reports`), each kind shown by a plain icon beside its name.
Nothing composes an installation from a running node yet.
