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
and what a Location's technology declares of its wire, how each data
domain is kept at rest, and each crossing it makes behind the firewall its
cluster's file names — and changes nothing. The first Quest is the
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
each data domain is kept (`kept.rs`), and a requirement not yet available
(`unavailable.rs`).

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
- `Data::Quest` presents what a Quest probes first — `Kind::Quest`, shown
  *Probing report* — through a `Probe`, a Quest as a list holds it: its
  parameter and choices, what a row of its second level is called, its
  levels, and `open`.

Either holds `None` where it is not built yet, and the entry is listed and
says *not yet available*. The Regulation Quest is listed as the Regulation
Report, `RegulationReport`, its parameter the regulation and its row a
requirement; the JSON it answers, its tally each state's words and count,
is shaped in `regulation.rs` beside its Quest, the example a module's Quest
follows. The Firewall Quest, `FirewallQuest`, listed as the Firewall
Report, `FirewallReport` (`firewall.rs`; ADR-0072, amendment 2026-12-08),
takes no parameter: a row per crossing each node of the cluster makes,
open, closed or not declared as the firewall its cluster's file names
beside it says (`xmip-core-firewall`), with what the nodes attempted
across it as the publication handed in says (`observe::Crossing`) — how
many attempts, how many refused, the last — and each attempt no crossing
is at as a row of its own (`firewall/found.rs`). Each row comes to a state,
in the order the rows are set out and tallied: refused, undeclared, unused,
used, closed, not declared or not counted, at two levels. The Proxy Quest,
`ProxyQuest`, listed after it as the Proxy Report, `ProxyReport`
(`proxy.rs`; ADR-0078, ADR-0072 amendment 2026-12-09), takes no parameter
either and reads the same crossings, each judged within the proxy settings
— the infrastructure's, the stand-in its cluster's file names beside it,
and each node's own `[proxy]` (`xmip-core-proxy`) — reach or accept, and
each one through a proxy probed through it as the installation handed in
probes it (`Installation::probed_through`), the rows in the order of their
verdicts, blocked first, and an inspecting proxy flagged in its probe. Every
answer names its `columns` — a key, a heading and what it means — so a
surface draws the rows of any Quest without a list of its own
(`answer::columns`).

`answer.rs` answers the list, or one entry of it by name, and one Report
opened as JSON, as `xmip_operate.h` section 25 says: each kind's words, and
for each entry what to expect — a Quest's last probe, as `LastProbes` says
it, handed in by whoever keeps the record, or that it could not be read,
every Report listed all the same; an opened Report says what a row is
called. `answer::probe_of` is every refusal of an open that needs no
installation — a name that is none, in the one sentence the list refuses
it in too, a Report not yet available or quick, a parameter it does not
take — so a caller refuses before it reads anything.

## On the surfaces

The runtime's library (`xmip-core-runtime`, `src/report.rs`) serves the
list through `xmip_report_v1`, composing what a Quest probes from a node's
configuration file and recording each probe in the audit, whose last record
of each is the time to expect. The command line, which is Rust, reads it
from the runtime itself as `xmip report`; every .NET surface reads it
through `ReportCatalog` in `Xmip.Surface` (`xmip-core-operate`): PowerShell
as `Get-XmipReport`, and the GUI, the web's and the desktop's alike, as the
Reports view (`/reports`), each kind shown by a plain icon beside its name.
Nothing composes an installation from a running node yet.
