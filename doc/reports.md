# The Reports

`xmip-core-report` answers *what happened over a period*, and *what an
installation shows* when a Quest probes it.

A Report presents existing data; a Quest probes for data to present in a
Report (the owner, 2026-11-07; `doc/terminology.md`, *Report and Quest*).
Every Report is in one list, alphabetically by name on every surface, and each says which of the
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
entry not built yet is listed and says *not yet available*. The list's
seam is `Reports` in `src/catalog.rs`; Xmip's own list is composed above
the Reports, by xmip-core-operate (`src/reports.rs`), which carries it into
the runtime's list; each Report built is a module of its own, and a module
adds a Report or a Quest to it (ADR-0072, amendment 2026-12-09).

## The list

| Report | Kind | Covers | Available |
| --- | --- | --- | --- |
| Audit | Report | What every Xmip program recorded, with each record's severity (information, warning or error), action and phase, over a time range. | Yes, presented by the audit's reader (`xmip_audit_read_v1`) |
| Dead Message Queue (DMQ) | Report | The Messages no Subscription matched, kept in each node's Dead Message Queue. | Yes (`xmip_dead_messages_v1`) |
| Throughput and latency | Report | Streams, routed Journeys and deliveries since the node started, with median delivery and send-step times where measured. | Yes, read by section 25 itself from the running node: [xmip-core-report-throughput](../throughput/README.md) |
| Capacity | Report | Each Storage node's size and how fast it grows, the room left beside it, and each queue's depth. | Yes, read by section 25 itself from the running node: [xmip-core-report-capacity](../capacity/README.md) |
| Expiring certificates and secrets | Report | The certificates and secrets each node holds, and when each expires. | Yes, read by section 25 itself: [xmip-core-report-expiring](../expiring/README.md) |
| Parties | Report | The Parties each node recognizes, with the identities each is recognized by and presented with. | Yes, read by section 25 itself: [xmip-core-report-parties](../parties/README.md) |
| Regulation | Probing report | For each requirement of a regulation, the evidence or the gap a node's configuration shows, and the actions that close a gap. | Yes, below |
| Permission, Firewall & Proxy | Probing report | Every crossing a node makes or accepts, open or blocked, by the firewall, the proxy or both, and why; what Xmip attempted across it; and, through a proxy, the far end's certificate, its own or an inspecting proxy's. | Yes, below |
| Security | Probing report | Every identity context, its class and where it runs, and every isolation rule evaluated on it with its result. | Yes, below: [xmip-core-report-security](../security/README.md) |
| Resilience | Probing report | Configured single points of failure, what a failover could lose, and where to check live standby lag. | Yes, below: [xmip-core-report-resilience](../resilience/README.md) |
| Dependency | Probing report | Integrations, their dependencies, who uses each resource, and what the selected cluster's nodes report as deployed. | Yes, below: [xmip-core-report-application-dependency](../application-dependency/README.md) |

When a publication is supplied, Capacity and Throughput and latency read
the selected node's measurements from it. Without one they ask the local
node. Dependency uses published deployments and traffic to compare the
design with what nodes actually run. Missing publication data cannot
establish that a resource is installed or that a route is idle.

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

Two are mandatory: the Permission, Firewall & Proxy Report and the Security Report,
whose identity and isolation ADR-0022 clause 5 requires. A security review
board asks for the first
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

## The Permission, Firewall & Proxy Report

A security review board asks for it before Xmip is permitted onto a
network, and a user, a developer or an operator asks what is blocked and
why. The owner, 2026-12-10: *A user, developer, operator just wants to know
what is blocked and why. Firewall or Proxy*; and, naming it, *Firewall &
Proxy report, please keep things short and singular* (ADR-0072, amendment
2026-12-10). It is derived, never authored: every TCP and UDP port, every
path a file-based Location touches and every protocol exposed, inbound and
outbound, computable from the Receive and Send Locations and their
transports' configuration. A hand-written network document describes what
someone believed the estate did when they wrote it, which is the failure
mode this replaces.

Its Quest, `FirewallQuest` (`module/core/operation/report/firewall/src/lib.rs`; ADR-0072, amendments
2026-12-08 and 2026-12-10; ADR-0079), takes no parameter and probes every
node of the cluster whose file it is opened over. Each **crossing** a node
makes or accepts is a row — inbound first, its operate listener, its
Storage listener where it keeps Xmip Storage and each Receive Location
placed on it; then each operate listener and Storage node it reaches and
each Send Port placed on it; and last what its machine itself needs of the
network, its name server (port 53, UDP and TCP), for a Windows machine its
domain controller, and for a node that is online the way out through the
gateway — named by its node, direction, protocol, port
or path and other side. Each answers three things:

- **Open or blocked**, its state, in the order the rows are set out and
  tallied: *blocked by firewall and proxy*; *blocked by firewall*;
  *blocked by proxy*; *refused*, where neither shuts it and it was refused
  on its way at least once; *open*; *not declared*, where neither the
  firewall nor the proxy settings declare anything of it.
- **What blocks it**: the firewall, the proxy, or both.
- **Why**, its cause, the detail beside it: what the firewall declares and
  what the proxy settings say, as `firewall closed, proxy reached
  directly`.

The firewall is the one the cluster's file names in `[environment]
firewall`, read from beside it (`xmip-core-firewall`, the one check the
System Tests' far ends enforce): *open* where an opening lets the crossing
through, or it stays inside the cluster; *closed* where none does, a
Location behind the firewall shown once for every far end of its side;
*not declared* where no firewall or no far end is named. What a machine needs
is open where the firewall's `[[infrastructure]]` lets its node reach it, the
machines being those `[environment]` names as `domain_controller` and
`gateway`, and no proxy carries it; its cause says first what it is, as `name
server: firewall open, proxy reached directly`. The proxy
settings are the infrastructure's, which on machines are the platform's
and the environment's and which the file the cluster's file names in
`[environment] proxy` stands in for, and each node's own `[proxy]` where
IT named a proxy there (`xmip-core-proxy`):

- **Reach**, outbound: *blocked* by the proxy; *not through its proxy*,
  where the node's `[proxy]` lets past what the infrastructure puts
  through one; *bypassing* it, the entry that lets it past named;
  *reached through* it; *reached directly*, where no setting names one.
- **Accept**, inbound: *accepted from an untrusted proxy*, one in front of
  the node that `[[proxy.trusted]]` does not name, so the far end is not
  known; *accepted through* a trusted proxy; *accepted directly*. A
  trusted proxy no crossing is accepted through is a row of its own,
  *trusted, unused*.
- *inside the cluster*, and *not declared* where no settings are.

Within a state, the crossings to the far ends come before those inside the
cluster, each in the order the cluster's file makes them. The
attempts are what the nodes published (`observe::Crossing`): each node
counts a send as its transport is tried, refused where the operating
system or a firewall refused it on its way, and a Stream as it arrives,
and carries the counts in Xmip Storage with the commits it makes anyway;
an attempt at a place no crossing of the file is at is a row of its own.

It answers as every opened Report does, at three levels: the cluster's
nodes, with a tally of the six states; a row per crossing; and one
crossing in full — what the firewall declares and the proxy settings say,
the proxy it crosses and who said the settings, the attempts and refused
behind it as the figures the nodes counted, and the last attempt. The
crossing opened in full, where it goes through a proxy, is probed through
it from where the Report is composed: *proxy unreachable*, *tunnel
refused*, *tunnel opened*, or *tunnel opened, certificate another's*,
where the far end's certificate is not the Party's own, as an inspecting
proxy's is. The list answers from what is declared and counted, and
probes nothing. Proxy bypass checks and tunnel probes use a declared
crossing port first, then the bound Send Location's explicit port, then
the protocol default. The runtime verifies the publication's cluster and
the scope of each crossing. When several peers share a path, an exact
peer and protocol match takes precedence over the open path fallback.

The command line opens it as `xmip report 'Permission, Firewall & Proxy'
--configuration <path> --node <node> --publication <path>`, PowerShell as
`Get-XmipReport -Name 'Permission, Firewall & Proxy' -Configuration <path> -Node
<node> -Publication <path>`, both taking a publication's file, a name
holding a space and an ampersand quoted, and the Reports view at
`/reports?report=Permission%2C%20Firewall%20%26%20Proxy` with the publication it follows.
An inbound attempt the machine's own firewall drops never reaches a node,
so it is counted nowhere yet (open problem 465). The Reference
Environment's firewall is
`test/core/system-test/configuration/Common Recommended Environment.firewall`
(ADR-0028, amendment 2026-12-08), and its proxy settings' stand-in
`test/core/system-test/configuration/Common Recommended Environment.proxy`.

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
(amendment 2026-12-09): each role, Xmip Storage, where to check standby lag and each
piece of work — a Receive Location, a Send Port, a Work Process — with the
nodes it is on, as `configure::redundancy` reads them. A part only one node
stands for, or none, deserves attention. The report distinguishes local
ownership, planned handover and the optional independent witness.
With the witness, an election can proceed after a crash. New writes
still wait for both copies. Database administrators own failover for
external database clusters. A Send Port naming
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

The selected cluster is the root of the Operations comparison. All Integrations
shows containment. All Dependencies lists references. All Resources also includes
unused declarations, with a badge and a tooltip naming the integrations that
use each one. All Nodes shows placement. Usage follows configuration, so an
idle route still counts. Secret references show names only.

On an existing `[[xmip_applications]]` entry, optional `parent_integration`
names its containing integration and `depends_on = ["Shared"]` names other
integrations it needs. Containment alone does not create a dependency.
Neither field changes routing. Invalid parents appear as gaps at the root.

The last observation shows modules started and integrations bound on that
cluster's node. Missing observations are unknown. Other resources show
configured placement only. Refusals and attempts describe the whole node.

Click a name or press Enter on its link. In Web, Ctrl opens a background
tab, Ctrl+Shift a foreground tab and Shift a window, subject to browser
settings. Windows Desktop opens a separate Operations window for any of
those modifiers. The disclosure arrow expands a branch in place.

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
technology, so xmip-core-operate, the library every surface loads, lists
them among Xmip's own after the Permission, Firewall & Proxy Report and carries the
list into the runtime's.

## The Reports each module of its own reads

Each Report section 25 reads itself is a module of its own beneath this
one, and its README says what it reads, how it reads it and how it is
opened (ADR-0072, amendment 2026-12-09):

- Throughput and latency:
  [xmip-core-report-throughput](../throughput/README.md), with the time
  from a document's drop to its arrival as the sending node measures it.
- Capacity: [xmip-core-report-capacity](../capacity/README.md).
- Parties: [xmip-core-report-parties](../parties/README.md).
- Expiring certificates and secrets:
  [xmip-core-report-expiring](../expiring/README.md).

## The Regulation Report

It presents what the Regulation Quest probes: the first Quest, and the
seam every later one uses (ADR-0072). One Quest, the regulation its
parameter — the General Data Protection Regulation (GDPR), PDL (Sweden's
Patient Data Act), the CLOUD Act, e-Evidence, the Data Act's Chapter VII
and the Artificial Intelligence Act (ADR-0072, amendment 2026-12-08); the
foreign laws that reach what a provider holds, FISA 702, FISA, Executive
Order 12333, National Security Letters, the Investigatory Powers Act, the
National Intelligence Law, the Yarovaya Law, the Assistance and Access Act
and the IT Act; then the second Network and Information Security
Directive (NIS2), the Digital Operational Resilience Act (DORA), eIDAS,
the European Health Data Space (EHDS), EU classified information (EUCI),
Säkerhetsskyddslagen, KSF and Bokföringslagen (amendment 2026-12-09), in
that order on every surface. Each is a module of its own,
`xmip-core-report-<name>` under this folder, which `xmip-core-operate`
composes, and any module may add one. For each of the regulation's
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
Xmip today (ADR-0072, amendment 2026-12-09): how long Messages are kept
(`[retention]` limits the audit alone), erasure and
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
requirements written once (`xmip-core-report-exposure`), each regulation
citing them its own way: where what Xmip keeps is kept, who holds the keys,
where Messages are sent, and nothing sent unasked — the last evidence
behind a record, `ADR-0045`, rather than a setting. ADR-0072's amendment of
2026-12-08 tables each.

**The seventeen of 2026-12-09.** The nine foreign laws probe the same
exposure, and encryption in transit where they reach a wire. NIS2, DORA,
EHDS, EUCI, Säkerhetsskyddslagen and KSF share the safeguards of
`xmip-core-report-safeguard` — unique identities and access by role as
evidence, the audit as evidence behind `[audit] storage`, multifactor
authentication, retention, backup, approved cryptography and security
updates as gaps — beside duties closed outside Xmip. eIDAS shows each
Location's signing, sealing and validation as a gap not yet declarable;
Bokföringslagen shows where accounting records are kept, and for how long,
as gaps. ADR-0072's amendment of 2026-12-09 tables each. The runtime's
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
