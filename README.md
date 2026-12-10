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
installation meets a regulation.

This crate names no regulation: each is a module of its own,
`xmip-core-report-gdpr` and its siblings under this folder, and
`xmip-core-operate` composes the twenty-three every surface offers
(ADR-0072, amendment 2026-12-09). What more than one regulation asks is
probed once here: encryption in transit (`encryption_in_transit.rs`),
where each data domain is kept (`kept.rs`), who holds a role
(`granted.rs`) and a requirement Xmip does not close itself, whose action
says what closes it outside Xmip today (`outside.rs`); the four exposure
requirements are `xmip-core-report-exposure`'s, and the safeguards several
ask alike `xmip-core-report-safeguard`'s. `fixture.rs` composes an
installation for any module's tests and holds every regulation to its
words.

```rust
let regulations = Regulations::default().with(Gdpr)?;
let probed = RegulationQuest::of(&regulations, "GDPR")?.probe(&installation);
let tally = probed.tally();                      // the regulation
for row in probed.rows() { /* name, citation, state */ }  // its requirements
let one = probed.requirement("Encryption at rest");       // one requirement
```

## Every Report in one list

`Reports` (`catalog.rs`) is the list (ADR-0072, amendment 2026-11-10),
composed above the Reports by whatever lists them — Xmip's own by
xmip-core-operate (`src/reports.rs`), which carries it into the runtime's
list — and a module's added with `Reports::with`; a `Report` has a name,
what it covers, and its `Data`, and `Listed` declares one by those three
alone. `Reports::default()` holds none. Each Report built is a module of
its own beneath this one (ADR-0072, amendment 2026-12-09), and this module
depends on none of them. Its kind follows from that data and nothing else:

- `Data::Existing` presents data that already exists — `Kind::ExistingData`,
  shown *Report* — named by the `xmip_operate.h` entrypoint of the reader
  that presents it.
- `Data::Read` presents data that already exists and no view presents —
  `Kind::ExistingData` too — through a `Probe` that reads it, which section
  25 opens itself (ADR-0072, amendment 2026-12-09): the Parties Report
  ([xmip-core-report-parties](parties/README.md)), each Party a node
  recognizes, how it reaches it and its identities; the Expiring
  certificates and secrets Report
  ([xmip-core-report-expiring](expiring/README.md)), each certificate the
  node presents with its standing, handed in through
  `Installation::certificates` as a `HeldCertificate`, and each secret it
  names; and, of what the running node publishes now
  (`Installation::publication`, read into rows once by `published.rs`),
  the Throughput and latency Report
  ([xmip-core-report-throughput](throughput/README.md)), what moved
  through each Receive Location, Subscription and Send Port and the median
  from a document's drop to its arrival, and the Capacity Report
  ([xmip-core-report-capacity](capacity/README.md)), what Xmip Storage
  keeps and how fast it grows, the room left and what waits in each
  queue. A figure a row rests on is a `Behind::Figure`.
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
citation, the example a module's Report follows. The Firewall & Proxy
Quest, `FirewallQuest`, is listed as the Firewall & Proxy Report,
`FirewallReport` (`firewall.rs`; ADR-0072, amendments 2026-12-08 and
2026-12-10), and takes no parameter: a row per crossing each node of the
cluster makes or accepts, open or blocked, and by what. Each crossing is
tried against the firewall its cluster's file names beside it
(`xmip-core-firewall`), open, closed or not declared, with what the nodes
attempted across it as the publication handed in says
(`observe::Crossing`) — how many attempts and how many refused, figures
behind the row in full, and the last — and each attempt no crossing is at
as a crossing of its own (`firewall/tried.rs`); and each is judged within
the proxy settings — the infrastructure's, the stand-in its cluster's file
names beside it, and each node's own `[proxy]` (`xmip-core-proxy`) — reach
or accept. The two judgments are composed in one place
(`firewall/found.rs`): each row comes to a state, in the order the rows are
set out and tallied — blocked by firewall and proxy, blocked by firewall,
blocked by proxy, refused, open or not declared — and its detail, its
cause, is what the firewall declares and what the proxy settings say. A
row is named by its crossing — the node, its direction, the protocol, the
port or path and the other side (`firewall::crossing`) — a name taken
twice said again with its count. The crossing opened in full, where it
goes through a proxy, is probed through it as the installation handed in
probes it (`Installation::probed_through`), the far end's certificate its
own or an inspecting proxy's; the list answers from what is declared and
counted, and probes nothing. It is composed into Xmip's own list by
xmip-core-operate.

A Quest reading a cluster's `cluster.xmip` whole opens as a `Whole`
(`whole.rs`), the `Probe` its `Listed` entry holds, taking no parameter,
its rows findings in `State::WORDS`, refusing a node's own configuration
(ADR-0072, amendment 2026-12-09): the file is handed in through
`Installation::cluster`. Three are Xmip's own, each a module of its own
nested here, which xmip-core-operate lists after the Firewall & Proxy
Report: the Security Report
([xmip-core-report-security](security/README.md)), a row per node with
its identity contexts and ADR-0022's clauses 3 and 4 evaluated on them;
the Resilience Report
([xmip-core-report-resilience](resilience/README.md)), a row per part —
each role, Xmip Storage, its standbys' lag and each piece of work — a gap
where one node stands; and the Dependency Report
([xmip-core-report-application-dependency](application-dependency/README.md)),
a row per Xmip Application with what it connects and every gap in it, its
module named for its rows since the manifest's `dependency` is a module's
own key. Each presents only: what it presents is read where its concern
lives — `configure::residence` and `xcore::Residency`,
`configure::redundancy`, `configure::dependency` — and the mechanisms a
context is read by are the ones the program composing the installation
links (`Installation::mechanisms`), which a test hands
`fixture::Composed::cluster`.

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
The Throughput and latency and the Capacity Reports read what the node
running on this computer publishes, asked at its local endpoint.

## Tests

Each test of this module and of each Report's module beneath it composes
its installation with `fixture::Composed`, and this module's tests a list
with `fixture::reports()`, both placed once here.
