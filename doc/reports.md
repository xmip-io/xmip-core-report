# The Reports

`xmip-core-report` answers *what happened over a period*, and *what an
installation shows* when a Quest probes it.

A Report presents existing data; a Quest probes for data to present in a
Report (the owner, 2026-11-07; `doc/terminology.md`, *Report and Quest*).
Every Report is in one list, on every surface, and each says which of the
two it is: a small icon where a surface draws one, its name where a surface
shows text (the owner, 2026-11-10: *I just want the user to know that a
report may go quicker than a report based on quests*; 2026-11-12: *Report
icon and a Probing report icon, not the text*; ADR-0072, amendments
2026-11-10 and 2026-11-12):

- **Report** — it presents data that already exists: what Xmip keeps, read
  as it is, at the view that presents it or by the runtime itself where no
  view does (ADR-0072, amendment 2026-12-09).
- **Probing report** — it presents what a Quest probes first. Its entry shows
  how long its last probe took, as the time to expect, or that it has not
  been probed yet.

Which a Report is follows from what it holds, never from its name. An
entry not built yet is listed and says *not yet available*. The list is
`Reports` in `src/catalog.rs`; a module adds a Report or a Quest to it.

## The list

| Report | Kind | Covers | Available |
| --- | --- | --- | --- |
| Audit | Report | What every Xmip program recorded, with each record's severity (information, warning or error), action and phase, over a time range. | Yes, presented by the audit's reader (`xmip_audit_read_v1`) |
| Dead Message Queue (DMQ) | Report | The Messages no Subscription matched, kept in each node's Dead Message Queue. | Yes (`xmip_dead_messages_v1`) |
| Throughput and latency | Report | Each integration's deliveries and the time from a document's drop to its arrival, and each send's steps, as the nodes measured them. | Not yet: the nodes measure it; no reader presents it as a Report |
| Capacity | Report | Each Storage node's size, each queue's depth, and how fast each grows. | Not yet |
| Expiring certificates and secrets | Report | The certificates and secrets each node holds, and when each expires. | Not yet |
| Parties | Report | The Parties each node recognizes, with the identities each is recognized by and presented with. | Not yet: no reader presents them; the Topology draws them |
| Regulation | Probing report | For each requirement of a regulation, the evidence or the gap a node's configuration shows, and the actions that close a gap. | Yes, below |
| Firewall | Probing report | Every TCP and UDP port, every path a file-based Location touches and every protocol a node opens or reaches, inbound and outbound. | Not yet |
| Security | Probing report | Every identity context, its class and where it runs, and every isolation rule evaluated on it with its result. | Yes, below |
| Resilience | Probing report | Every single point of failure, each standby's lag behind its primary, and what a failover would lose. | Yes, below |
| Dependency | Probing report | How each integration is connected within Xmip, and every gap in it with the action that closes it. | Yes, below |

The Dead Message Queue's Report carries its abbreviation beside its whole
name, as the GUI's bar shows the view as DMQ, so a novice reads that the
two are the same (the owner, 2026-12-08: *I like the header text DMQ, for a
novice, under reports it is not obvious that it is the same, Dead Message.
Maybe under Reports it should state Dead Message Queue (DMQ)*; ADR-0072,
amendment 2026-12-08).

What an operator or an auditor asks is in the list, never a second copy of
a view: the Locations and the Subscriptions are their own views, and were
taken out of the list on 2026-11-12 (the owner, the same day: *let's
reflect over what is actually needed. Compile Time we can drop*; ADR-0072,
amendment 2026-11-12).

Two are mandatory: the Firewall Report and the Security Report, whose
identity and isolation ADR-0022 clause 5 requires. A security review board asks for the first
before Xmip is permitted onto a network, and an auditor for the second
after something has gone wrong; neither knows to ask for a report by name,
and a report that must be requested before it exists is a report nobody
has. Being in the one list on every installation is what makes them
mandatory: nobody asks for them into being.

A quick Report is opened where its reader already presents it — the Audit
view, `xmip audit` and `Get-XmipAudit` for the Audit — never through a
second reader. A Report that takes longer is opened by its Quest probing an
installation: a node's configuration, or a cluster's `cluster.xmip` sliced
for one node. Probing reads and changes nothing, so every role may probe;
each probe is recorded in the audit with how long it took, and the newest
record of each Report is the time its entry shows.

## The Firewall Report

A security review board asks for it before Xmip is permitted onto a
network. It is derived, never authored: every TCP and UDP port,
every path a file-based Location touches and every protocol exposed,
inbound and outbound, computable from the Receive and Send Locations and
their transports' configuration. A hand-written network document describes
what someone believed the estate did when they wrote it, which is the
failure mode this replaces. Its Quest is not built yet.

## The Security Report: identity and isolation

An auditor asks for it after something has gone wrong, and an isolation
violation that blocked a node's start appears in it (ADR-0022 clause 5). It
is derived, never authored: every identity context, its class and where it
runs, and every isolation rule of ADR-0022 evaluated on it with its result,
computable from the identity contexts and those rules, so a Quest probes
for it. It presents what the rules found and never says an installation
complies (ADR-0072 clause 8; ADR-0022, amendment 2026-11-10).

It reads a cluster's `cluster.xmip` whole, a row per node, since a node's
Xmip Service runs its one Host Service in process (ADR-0022, amendment
2026-12-09): the identity contexts its work runs under, each with its class
and its work, as `configure::residence` reads them from the bindings, and
clauses 3 and 4 evaluated on them by `xcore::Residency`. Different contexts
in one Host Service are a gap, closed by binding the work of all but one to
another node; clause 4 is said where a `highAssurance` context shares a
node, and asks nothing while no configuration selects the `regulated`
profile. Work the cluster's nodes place rather than the file binding is a
gap too: clause 5 decides co-residency before anything starts, so its
context is said by binding it. A row's detail is the classes its contexts
are in.

## The Resilience Report

It takes in what *Redundancy* and *Fail Over* were named for (ADR-0072,
amendment 2026-11-12), reading a `cluster.xmip` whole, a row per part
(amendment 2026-12-09): each role, Xmip Storage, its standbys' lag and each
piece of work — a Receive Location, a Send Port, a Work Process — with the
nodes it is on, as `configure::redundancy` reads them. A part only one node
stands for, or none, is a gap with the setting that closes it; Xmip Storage
with standbys is a gap while a primary that vanishes is waited for, never
replaced, until a witness is built (ADR-0056, amendment 2026-11-08; open
problem 45), and says where each standby's lag is seen; a Send Port naming
no second Send Location to fail over to says that the Message fails once its
retries are spent.

## The Dependency Report

It takes in what *Sanity* was named for (ADR-0072, amendment 2026-11-11),
reading a `cluster.xmip` whole, a row per Xmip Application, the integrations
it groups (amendment 2026-12-09): what it connects, each connection, and
every gap with the action that closes it, as `configure::dependency` walks
them — a design its node refuses, work no node takes, a step no
Subscription routes to, a module a Work Process's node is not given, and a
Party that presents nothing. A Subscription's filter is not judged from the
file, since a Work Process sets properties no Receive Port promotes.

The three are opened as the Regulation Report is, on a `cluster.xmip` for
one of its nodes: `xmip report Resilience --configuration cluster.xmip
--node <node> [--row <part>]`, `Get-XmipReport -Name Security
-Configuration <path> -Node <node>`, and the GUI's Reports view at
`/reports?report=Dependency`. A node's own configuration they refuse,
naming the cluster's file. Each is a module of its own, nested in this
one — `xmip-core-report-security`, `xmip-core-report-resilience` and
`xmip-core-report-application-dependency` — answering through the shared
opening here (the owner, 2026-12-09: *Prefer repos, modules instead of
baking things into an existing module or repo where functionality, enums
or objects does not belong*). A platform service depends on no
technology, so xmip-core-operate, the library every surface loads,
carries them into the runtime's list after the Firewall Report.

## The Regulation Report

It presents what the Regulation Quest probes: the first Quest, and the
seam every later one uses (ADR-0072). One Quest, the regulation its
parameter — the General Data Protection Regulation (GDPR), PDL (Sweden's
Patient Data Act), the CLOUD Act, e-Evidence, the Data Act's Chapter VII
and the Artificial Intelligence Act, in that order on every surface
(ADR-0072, amendment 2026-12-08), the second Network and Information
Security Directive (NIS2) to follow — and a module may add one. For each
of the regulation's
requirements the Quest probes for the evidence or the gap, or that it does
not apply, and for the actions that close a gap; the operator applies an
action, the Quest never does. The Report presents evidence and gaps and
never a verdict: whether an installation meets a regulation is the
customer's legal judgment (the owner, 2026-11-08).

It reads at three levels (the owner, 2026-11-08):

1. **The regulation**, with a tally of evidence, gaps and not applicable.
2. **Its requirements**, one row each: the requirement, the article it
   cites and its state.
3. **One requirement**, with the Locations, Streams, settings and records
   behind it and the actions that close it.

**Derived from configuration.** GDPR, the first regulation, probes what a
node's configuration says today — encryption at rest from the data domains
and `[store]`, encryption on each Receive and Send Location's wire as its
technology declares it, and the audit — and shows each requirement Xmip
does not close itself as a gap whose action says what closes it outside
Xmip today (ADR-0072, amendment 2026-12-09): how long data is kept (a node
reads no retention window), erasure and
finding one data subject's data, masking personal data in logs and traces,
declaring the flows that carry personal data, and transfers outside the
European Union. ADR-0072 lists the nine with their articles.

**The other five.** PDL probes who holds a role on the node, the audit and
the wire, and shows patient-level logging, the five years and multifactor
authentication as gaps; the AI Act shows which flows reach an AI system,
and which carry its output, and the deployer's literacy, oversight,
monitoring and logs, as gaps closed outside Xmip. The
CLOUD Act, e-Evidence and the Data Act's Article 32 put their duties on
providers, so the Quest probes an installation's exposure to them with four
requirements written once (`exposure.rs`), each regulation citing them its
own way: where what Xmip keeps is kept, who holds the keys, where Messages
are sent, and nothing sent unasked — the last evidence behind a record,
`ADR-0045`, rather than a setting. ADR-0072's amendment of 2026-12-08
tables each. The runtime's
library opens it through `xmip_report_v1` (`xmip_operate.h` section 25)
over a configuration file it composes the installation from, refusing a
Report that cannot be opened before the file is read and a table whose
storage names none its database is kept on as a node starting is refused;
no transport declares its wire yet, so every Location is a gap (ADR-0072
Open 1). Its answer holds the tally as each state's words and count and
says what a row and its detail are called, so no surface keeps either.
Every Report the runtime opens answers in that one shape, the tally, a row
per item with its detail and one row in full, and says whether it was read
or probed (ADR-0072, amendment 2026-12-09). The
command line opens it as `xmip report Regulation --configuration <path>
--parameter GDPR [--row <requirement>]`, a name holding a space quoted
(`--parameter 'CLOUD Act'`), and PowerShell as `Get-XmipReport
-Name Regulation -Configuration <path> -Parameter GDPR [-Row
<requirement>]`, `--node` and `-Node` naming the node a `cluster.xmip` is
sliced for; both list every Report as `xmip report` and `Get-XmipReport`.
The GUI's Reports view lists every Report at `/reports` and opens this one
at `/reports?report=Regulation`, then `&parameter=GDPR`, then
`&row=<requirement>`; the desktop probes the `cluster.xmip` it edits, on
the node its `gui.toml` configures or the one `&node=` names, a web host
the one its `gui.toml` names as `ClusterConfiguration`, and a web host that
names none says where its Quest probes.
