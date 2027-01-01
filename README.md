# xmip-core-cli

The `xmip` executable — the command line over a running Xmip, in Rust and
needing no .NET (the owner, 2026-10-12: *the CLI has to be usable without
.NET. If you are on an MCU or any kind of edge device, .NET might not be the
way to go*), named as every System Process Xmip owns is named (ADR-0053). A
surface module (ADR-0011, ADR-0012 clause 11) among the operator surfaces
ADR-0014 names, and the executable ADR-0052 clause 5 describes: text for a
person, `--toml` for one structured answer, `--follow`
as JSON Lines.

It is argument parsing and rendering over `operate::surface` in
xmip-core-operate, the surface every operator surface reads (ADR-0052), and
the runtime's crates beneath it, linked and called Rust to Rust through
traits — across a language boundary everything goes through the C
application binary interface (ABI), and Rust to Rust through traits (ADR-0014, amendments 2026-10-12 and
2026-11-17). The PowerShell module and the two GUI hosts reach the same
rules through the C ABI, so what `xmip` says and what a screen says cannot
disagree.

When a publication contains a test run, the `xmip health` run line shows
the selected cluster's published test names and stress level. For example,
`HeavyPayload` is a test and `normal` is its stress level. The corresponding
health scope segment is `heavy-payload`. A run with only served nodes
reports configured traffic instead.

From the estate's root, `cargo build --manifest-path
module/core/operation/cli/Cargo.toml` builds it into `target/debug`, and the
build puts `cli.toml` beside it (below). Over a node of your own, name its
local endpoint: `xmip show xmip:///<cluster> --local xmip-<node>` says the
scope's mood and its worst leaf, and `xmip measure xmip:///<cluster> --local
xmip-<node>` counts its Streams, Messages and Journeys — one file dropped
is one Stream, one Message and one Journey.

```text
xmip abi                  the two boundaries this build speaks
xmip status <code>        what a status code means
xmip probe <library>      load a module and report what it says it is
xmip health <scope>       health at and beneath a scope, from the runtime
xmip measure [scope]      streams, messages, journeys, bytes, retrying, failed,
                          and the pressure on what a node bounds, each
                          figure with what it means
xmip list [scope]         the direct children of a scope, the cluster by default,
                          a node's row with what the node is for
xmip show <scope>         one scope: its mood and what it means, its worst
                          leaf and why, its figures and pressure, and for a
                          node what it is for
xmip pause <scope>        pause everything at and beneath a scope
xmip resume <scope>       resume everything at and beneath a scope
xmip process <act> <design> [edit or module]
                          a Work Process design viewed, edited, checked
                          or compiled to the unit a node loads; <act> is
                          one of view <design>; edit <design> <edit>;
                          check <design>; compile <design> <module>
xmip validate <toml>      check a node configuration without starting it
xmip certificate [file]
                          a person's key and request (--operator) or its signing
                          (--sign); a node's key and certificate from the
                          cluster's authority (--node), or its request, signing
                          and import across an air gap; the authority set up,
                          inspected, revoked from, exported and backed up
xmip database <server>
                          the scripts that upgrade each database on a server from
                          the schema version it holds (--from, --to, --out)
xmip audit [pattern]      what the audit recorded, newest first
xmip subscriptions [pattern]
                          the Subscriptions the nodes route by; --act pause,
                          resume or debug those selected
xmip event-subscriptions [pattern]
                          the Event subscriptions the nodes hold; --act pause,
                          resume or remove those selected
xmip dead-messages [pattern]
                          the Messages no Subscription matched, in each node's Dead
                          Message Queue; open one, or --act replay those selected
xmip message [journey]    the Messages that failed, at a Send Port or a Work
                          Process; --act resume or dismiss their Journeys
xmip instances [work-process]
                          the Instances of each Work Process, Receive Location
                          and Send Location, running, waiting, failed or done, with
                          their values and the path their Messages took, and the
                          Messages that failed in its queue; each named by its
                          Xmip URI, any step of it a --location; --kind chooses
                          one kind; with --instance <id>, one with its history;
                          newest started first, or as --sort and --order ask;
                          --act resume or dismiss the Journeys that failed
xmip secret [name]        the secrets a node keeps, never a value; with --set,
                          set one through the node
xmip debug [journey]      the debugger: the Journeys paused at its breakpoints,
                          one line each, or one opened; with --set, a
                          breakpoint set on the Subscription named; --act
                          activate, deactivate, resume or remove
xmip report [name]        every Report, quick or taking longer; with
                          --configuration, opened on a configuration;
                          with --publication, what it counts attempts from
xmip mcp                  a Model Context Protocol server on stdin and stdout:
                          the read commands as its tools, the scopes as its
                          resources
xmip help                 this text

--toml                    one TOML document instead of text
--follow                  with health or measure: JSON Lines as they change
--remote <host:port>      a node on another machine, at its operate address
--local <endpoint>        a node on this machine, at its local endpoint;
                          on Linux and macOS in /run/xmip or /var/run/xmip,
                          or the folder XMIP_RUNTIME_DIRECTORY names
--snapshot <path>         a published snapshot to read, instead of the document's
--act <action>            with subscriptions, event-subscriptions,
                          dead-messages, message, instances or
                          debug: an action of the type they list, on every one
                          the query selects; previewed, nothing taken
--yes                     with --act: take it, on those it applies to
--who <name>              with pause, --act or --set: who acts, instead of
                          the current user; over --remote the node takes the act as
                          your certificate's subject, over --local as the user you
                          run as
```

Which surface a command reads is stated in `cli.toml` beside the
executable, with the same `[Xmip]` keys as the GUI hosts and the PowerShell
module — `Surface = "local" | "snapshot" | "remote"`, `Local`, `Address`,
`Snapshot` — and never guessed (ADR-0052 clause 3). As shipped, in a
developer's clone, it follows the System Tests roll of the Reference
Environment, `<cluster>-snapshot.xmip`, `<cluster>` the short name that file
declares, which names its cluster — the same file the PowerShell prompt
follows, so `xmip show xmip:///<cluster>` answers while a roll runs and says
`SNAPSHOT — no file at ...` before one has. With no surface named, no node
is named, and a command says so. The document is read by configure's one
reader (ADR-0031, amendment 2026-11-17), and the build copies `cli.toml` from
this repository beside the executable it makes, `target/<profile>`, where it
is newer than the one there. An installed `xmip` finds the one
`xmip-service --install` wrote beside the programs where there was none —
`Surface = "local"` at the installed node's local endpoint, and no
`AuditDirectory` — in the words this executable reads it by
(`operate::surface::choice::table`), and kept, as the node's configuration
is, when Xmip is removed; a link on the path, `/usr/bin/xmip`, finds the
document beside the program it names, `/opt/xmip/bin` (`surface_open::folder`,
which follows links on Unix). The runtime is linked, not found: no library is
loaded and no option names one. The line wins
over the document, in one order — `--remote`, then `--local`, then
`--snapshot` — which is `operate::surface::choice::stated`, the same
precedence `Get-XmipHealth -Remote -Local -Snapshot` follows in PowerShell.
`--snapshot` reads one cluster's publication — what each source answers, and
whether an act applies at once or is submitted as an order, is the table
*What each source answers* in `module/core/operation/operate/README.md` — and
`--local xmip-node1` follows the node on this machine whose `[operate]
local` names that endpoint, over gRPC on a named pipe on Windows and a Unix
domain socket elsewhere (ADR-0014, amendment 2026-10-13): no certificate,
the operating system proving to the node which user you run as, and the
node taking every act as that user where the role its `[operate]` grants
may act. On Linux and macOS the socket is in its node's folder, named as the
endpoint is, `/run/xmip/xmip-node1/xmip-node1.sock` or
`/var/run/xmip/xmip-node1/xmip-node1.sock`, or in the folder
`XMIP_RUNTIME_DIRECTORY` names for a node no service manager started, which
the shell you type in must name as the node's did
(ADR-0014, amendment 2026-11-15). `--remote node1:7401` reads the
node at that operate address over gRPC (ADR-0014, amendment 2026-10-12): the
runtime's remote surface reads its publication and is told when it
advances, so `--follow` on another machine never polls, and an act is taken
by the node as your certificate's subject where the role its `[operate]`
grants may act. It is Xmip's mutual Transport Layer Security (TLS) always,
presenting the certificate
the document's `Certificate` and `PrivateKey` name and taking the node only
where its certificate reaches `TrustAnchor` (else `XMIP_CERTIFICATE`,
`XMIP_PRIVATE_KEY`, `XMIP_TRUST_ANCHOR`; ADR-0063). At a node that gathers
its cluster's view — a node declaring the monitoring role — `--remote` and
`--local` answer for the whole cluster, every node's records and whether
each was reached, and `source`, in `health`, `measure`, `list`, `show` and
the other listings alike, says after where the node is reached what the
view says of itself: the cluster, gathered by which node, and how many of
its nodes it reached, the runtime's words (the design approved 2026-11-12,
section 3.5; `tests/gathered_cluster.rs`). A node gathering none answers for
itself; which of the two, its answer decides, never its name. `xmip status`
says what a status code means and reads no surface. `validate` asks the
runtime itself, since no node stands behind it, each Location held to its
technology's declaration as the desktop's library holds it
(`operate::catalogue::carried`; ADR-0064, amendment 2026-11-26), though
the command line loads no technology. Text
goes to stdout for a person, column-aligned, each line ended by a line feed;
`--toml` emits one TOML document. Absent optional fields are omitted.
Unsigned counters above the signed 64-bit limit are decimal strings to
preserve their exact values. Use `xmip abi --toml` to see a single reply.
For reports, `--configuration .` scans the current folder for TOML cluster
files with the `.xmip` extension. One loads automatically. In an interactive
text session select by number or enter a path if needed. For scripts, name
the file explicitly when the folder has several environments.

`--follow` subscribes to the shared operator
change stream and emits one JSON Lines record each time the snapshot it reads
changes, until Ctrl+C ends it cleanly (ADR-0014 clause 10). A streaming record
escapes what the command line always escaped — a quote, `<`, `>`, `&`, `'`,
`+`, `` ` ``, every control character and everything beyond ASCII — so what a
pipe reads stays what it read. Complaints go to stderr with a
non-zero exit: 2 when the line could not be obeyed, 1 when the thing asked
about is wrong.

`measure`, `list`, `show`, `pause` and `resume` render the `Figures`,
`ScopeItem` and `ScopeOperation` of `operate::surface`, the shapes the
PowerShell module emits as objects; `validate` renders its
`ConfigurationVerdict`, `status` abi's `StatusMeaning` and `abi` its
`Boundaries`, and `probe` says whether a module loaded and
conforms by the runtime loader's own answer, the one `xmip_module_probe_v1`
hands the cmdlet. A mood is the word `english::mood` gives it, lower
case, in text and TOML alike, and a row with no health recorded is `nothing
recorded`; a figure is `english::figure`'s, and one the runtime has not
published is a dash, never a zero; `Nothing at`, `Nothing beneath` and
`Nothing measured at` are `english`'s sentences too. A wildcard scope selects
through `ScopeSelection`, the one the cmdlets use, and which rows `show`
gives — the scopes that exist, worst first under a wildcard — is
`ScopeItem::selected`, the one `Get-XmipScope` calls. Whatever a wildcard
answered is one TOML document of one shape for every command: `pattern`,
`source`, `matched`, and `scopes`, an object per scope. Pause and resume are
the two acts the operator boundary carries (ADR-0027 clause 5); there is no
start, stop or restart, because the thing that watches must not be able to
stop the thing it watches. The node a scope is on takes its pause and resume
at its door, as it takes a Subscription's: a paused node, stage (named where
it begins, `<node>/SendPort` for the send stage), Receive Location, Send Port
or Work Process takes no new work until it is resumed,
and the command prints `OK.` where the node took it, `ASKED.` where it has
not yet (both exit 0, `--toml` saying `outcome`), and `REFUSED.` on stderr
with the node's reason (exit 1); a snapshot refuses both (ADR-0014,
amendment 2026-12-09). `UNCERTAIN:` on stderr (exit 3) is neither: the pause
or resume was sent and the node lost before it answered, so it may have been
done. Xmip never sends it again; check the scope's state before repeating
it. Who paused is `--who`, else the user the command
runs as — `acted::who`, the rule `Suspend-XmipScope -Who` and the GUI
follow. Over `--remote` no name crosses the wire: the node takes an act as
the subject of the client certificate this side presented, only where its role
may act, and refuses it in words otherwise (ADR-0009, amendment 2026-10-03).

**A person's certificate.** `certificate` makes and signs the certificate a
person's surface — the phone first — presents to a node's operate listener
(ADR-0034, amendment 2026-10-15): client authentication alone, its subject
the person, `CN=<person>`, the caller the listener proves and grants the
role its `[operate]` lists `CN=<person>` with, none where none does.
`xmip certificate --operator alice@example.org --out
phone` makes a fresh key and a request naming the person as
`phone/operator.key` and `phone/operator.csr`; `xmip certificate
phone/operator.csr --sign node.xmip --out phone/operator.pem` signs it by the
authority that node configuration's `[provision.operator]` names, for its
`lifetime`, the chain to stdout where `--out` names no file. The file is the
node's signed slice, read as its trust admits it, so one edited by hand is
refused (ADR-0031, amendment 2026-11-19). Running `--sign`
is the approval, out of band. A request asking more than client
authentication for a person is refused in the runtime's words, nothing is
overwritten, and both exit 1 when refused. The key and the request are written
by the runtime as private files — readable by the user it runs as alone, the
key never in the CLI's memory — and the chain whole and synced by the runtime
too; they and the rules are the runtime's
(`xmip_operate.h` section 19), called in `runtime::operator_certificate`
and `operate::certificate`, the same `New-XmipCertificate` reaches through
the C ABI. It is no MCP tool: it makes a key or signs.

**A node's certificate.** `xmip certificate --node RX1 --cluster CL1
--authority <folder> --names RX1.xmip.test,CL1 --out <folder>` issues a node
put on a machine of its own a fresh key and a certificate for server and
client authentication from the cluster's own authority kept in that folder,
made there where none is, for its own name and every one of `--names`,
written as `node.pem`, `node.key` and `anchors.pem` — the files its
`[operate]` names — in place of what was there (ADR-0015, amendment
2026-10-21; `xmip_operate.h` section 22, the rule `New-XmipCertificate
-Node` reaches through the C ABI).

**The cluster's authority** (ADR-0034, amendment 2026-10-22), the premises'
own Automatic Certificate Management Environment (ACME) service.
`xmip certificate --authority <folder> --cluster CL1
--publish http://ca.xmip.test:8080` sets it up — kept there, made where none
is — and the plain-HTTP address its revocation list and certificate are
fetched from, which every certificate it signs from then names.
`--inspect <folder>` says the authority, its SHA-256, its list and every
certificate it signed with its standing; `--revoke <serial> --authority
<folder> --reason keyCompromise` revokes one, listed at once; `--export
<file> --authority <folder> --format pem|der|crl` writes its certificate
for a Linux or Windows trust store, or its list, never over a file;
`--backup <folder> --authority <folder>` copies the whole authority, its
key among it, into an empty folder.

**A node's certificate across an air gap.** On the node, `xmip certificate
--node RX1 --names RX1.xmip.test --out <folder>` — no `--authority` — writes
a fresh key, `node.next.key`, which stays, and the request `node.csr`, to
carry. Where the authority is kept, `xmip certificate node.csr --authority
<folder> --names RX1,RX1.xmip.test --out node.pem` verifies and signs it for
ninety days. Back on the node, `xmip certificate node.pem --import
<folder>` checks every signature, the key, the names and the anchor, and
only then writes `node.pem`, `node.key` and `anchors.pem`; where the node
held no anchor it says the authority's SHA-256 to compare by another way.
`--inspect <file>` says whether a certificate's renewal is due. Each act is
the runtime's (`xmip_operate.h` section 23, `operate::authority`, the same
`New-XmipCertificate` and `Get-XmipCertificate` reach through the C ABI),
audited as every command is, and no MCP tool.

**The drill.** `list` with no scope lists what is beneath the cluster the
surface publishes at (`OperatorSurface::root`), never the one row of the
cluster itself, and every row carries its figures; a node and a stage have
figures of their own. A row that is not fine says on the lines beneath it
what its mood means — `observe::Health::meaning` through
`english::mood_meaning`, the words a screen gives as the mood's tooltip —
and which leaf explains it and why — `worst <scope>: <evidence>`, the next
scope to type — and `show` always does, so `list`, `list <that scope>`, …
reaches the cause the way the web's drill and `Get-XmipScope` do (ADR-0052;
the owner, 2026-09-26: *drill-down does not work*). TOML carries it as
`worst`.

**The pressure** on what a node bounds (ADR-0076 clauses 1 and 5) is
said beneath the six figures: `<node>/pressure/<resource>` and
`<node>/storage` publish threads, places and bytes held against their
most, what waits and how long, the Ledger's sync and the room left, each a
level rolled up beneath a scope as its kind reads, a time the longest and
room the least. A row says the published ones on one line, `threads 40
threads_most 48`; where it says why, and in `measure`, each figure has a
line of its own with its meaning beside it, `observe::Figure`'s
description through `english::meaning`, the words a screen gives as the
figure's tooltip. A pressure mood is a row like any other, its evidence
beneath it, so `list <node>/pressure` drills from a Stressed resource to
the figures that made it so. TOML carries them as `pressure`, an object of
the published figures by their words.

## What it audits

Every invocation is audited as program `xmip` through the audit
capability, linked (ADR-0062; `command_audit` over `xaudit`'s
`ProgramAudit`, handed the file sink and the operating system's log of its
platform): the command as it begins (action the command's name, lower case
— `eventsubscriptions` and `deadmessages` for the two hyphened words, as it
always was — phase `Begin`, the arguments and options as properties — a
web host's user and password are left out by the capability, as they are
from every program's record), its end (`Finished`, with `exit`), a
non-zero exit as a `Failure` with its exit code and what it said on stderr,
an act that may have been done (exit 3) as `Execute`, a warning whose
`outcome` is `uncertain`, neither finished nor failed, a line that could
not be obeyed as `refused`, and anything unhandled as
`unhandled` before the process ends as it would have. Records go to
`<AuditDirectory>/audit.toml`, `AuditDirectory` in `cli.toml`'s `[Xmip]`
table resolved from beside the executable; unset, the capability decides —
`XMIP_AUDIT_DIRECTORY`, else the operating system's log, which also takes a
record the directory cannot.

## MCP

`xmip mcp` is a Model Context Protocol server (ADR-0071): an MCP client
starts it and speaks JSON-RPC 2.0 on its standard input and output, one
message a line — the messages and the framing `net::rpc`'s, the one the VS
Code language server speaks — protocol revision `2025-11-25` (and `2025-06-18` and
`2025-03-26` when a client asks for one of them). Stdout carries protocol
messages and nothing else; what the server says of itself goes to stderr. It
answers `initialize`, `ping`, `tools/list`, `tools/call`, `resources/list`,
`resources/templates/list`, `resources/read`, `prompts/list` and `prompts/get`, takes
`notifications/initialized` and every other notification unanswered, and
answers any other method with JSON-RPC's *method not found*.

The prompts `explain-health` and `review-crossings` take one `scope` URI
from this installation's `resources/list`. Requesting a prompt only prepares
guidance. Opening a full report row through a proxy can contact that proxy.

**Its tools are the read commands**, named by their word on the line —
`abi`, `status`, `health`, `measure`, `list`, `show`, `validate`, `audit`,
`subscriptions`, `event-subscriptions`, `dead-messages`, `message`,
`instances` and `report` — each taking its options without the dashes as arguments
(`mcp::tools`: `scope` or `pattern`, `location`, `severity`, `verify`, `name`,
`configuration` and the rest). `report` is one because a Quest reads what it
probes and changes nothing (ADR-0072, amendment 2026-11-10). A call is the line
an operator would type, parsed by `Invocation::parse` and
answered by `run::answer`, the dispatch the executable runs; its text is the command's
JSON document, `isError` where the command exits non-zero, with what it said
on stderr beneath. No act is a tool: `pause`, `resume`, `--act` — even
previewed — and `--who` are not arguments, a line that would act is REFUSED, and `probe` is
left out because loading a library runs its code. Read only is the
Observer's reach (ADR-0009, amendment 2026-09-06). A tool that answers
moods, `health`, `list` and `show`, says in its description what each
mood means, `observe::Health::meaning`, the words a screen gives as a
mood's tooltip, so a client reading a mood's word alone has them; the JSON
it answers is unchanged.

**Its resources are the scopes.** Every scope is a Xmip URI (ADR-0027
clause 3): `resources/list` gives every scope the surface publishes, the
templates are the tree — `xmip:///{cluster}`, `xmip:///{cluster}/node/{node}`
and the path beneath a node — and `resources/read` drills as an operator
does: the scope's row as `show` gives it, then the rows beneath it as `list`
does, two JSON documents under the URI. A URI with a wildcard is not a
resource; the tools take wildcards. A scope with nothing at it is MCP's
*resource not found*, in `show`'s words.

`--remote`, `--local` and `--snapshot` on the `mcp` line choose the
surface every answer reads, as they do for any command. Every answer is
audited as its command (`command_audit`), the session as `mcp`. On another
machine it is the same line over Secure Shell (SSH), as every command is (ADR-0014 clause
6): a client configured to start `ssh <host> xmip mcp` reaches that
machine's Xmip with SSH's authentication, and Xmip adds no listener.

## An action on what a list selects

An action belongs to the type of an object, never to a list (ADR-0052,
amendment 2026-12-09): a Subscription declares Pause, Resume and Debug, an Event
subscription Pause, Resume and Remove, a Message in the Dead Message Queue
Replay, and a Journey that failed Resume and Dismiss, once, in
`xmip-core-action`, the declarations every surface reads. Each list that
holds objects of one type takes `--act <action>`, the action's name in any
case, looked up on that type (`ObjectType::action`); the type of each list
is that of the trait its objects implement (`action::Actionable`), so the
command line keeps no table of its own. An action the type does not declare
is REFUSED, naming its actions, exit 2. Retry is no action: a failed
Journey is resumed, and `--retry`, like `--pause`, `--resume`, `--remove`,
`--replay` and `--dismiss`, is no xmip option.

```text
xmip subscriptions [pattern] [query] --act pause|resume|debug [--yes] [--who <name>] [--toml]
xmip event-subscriptions [pattern] [query] --act pause|resume|remove [--yes] ...
xmip dead-messages [pattern] [query] --act replay [--yes] ...
xmip message [journey] --location <scope> --act resume|dismiss [--yes] ...
xmip instances [work-process] [--instance <id>] --act resume|dismiss [--yes] ...
```

The action applies to every object the query selects, as the list would
show them. Without `--yes` nothing is taken: the line says the one sentence
a confirmation asks — `Pause 2 of the 3 Subscriptions selected? 1 does not
apply.` — then each object, its node, the state it was listed in and
whether the action applies to it, and why not where it does not, and exits
0; under `--toml` the preview is one document — `type`, `action`, `kind`,
`asks`, `acted` false, `declines`, and `objects`, each with `node`,
`target`, `state`, `applies` and `said`. Over a surface that declines every
act — a snapshot, which is never acted on — the preview ends with
`Nothing is taken here:` and why, in place of how to take it, and
`declines` says the same; it is empty where the action is asked at a node's
door (`OperatorSurface::declines`, the capability every surface reads to
offer no act it would only decline). An action no node takes — one changed in
`cluster.xmip`, or not yet available — applies to none, each greyed in its
own words (`action::preview`, the words every surface greys in).
With `--yes` the action is taken on those it applies to in one ask of the
surface (`OperatorSurface::act`), which asks each node once with all of its
own, each object carrying the state it was listed in, so its node refuses
one that moved since. One line follows for each object: `OK.` where its
node took it, `ASKED.` where it was written to Xmip Storage and its node
takes it as soon as it runs (ADR-0014, amendment 2026-11-13), `REFUSED:`
on stderr where it was not — with the node's words, or `not asked:` and
why for one the action does not apply to, and `UNCERTAIN:` on stderr where
it was sent and the node lost before it answered, so it may have been done
and the object's state is checked before it is repeated; under `--toml` one document, a
result for each — `node`, `target`, `type`, `action`, `applied`,
`outcome` and `said`. Over a surface that declines every act, `--yes` is
refused once, up front, in its words — `REFUSED:` and why on stderr, under
`--toml` a document whose `refused` says it — and nothing is sent. The
line exits 3 where any object is uncertain, else 1 where any was not taken
or asked, where none was selected, or where the surface declines every act.
The node audits each action as its
type and action: `subscription.pause`, `event.remove`, `message.replay`,
`journey.resume`, `journey.dismiss`. A snapshot is never acted on, and
each object is declined in words. `--who` names who acts, as for `pause`.

## Subscriptions

`xmip subscriptions` lists the Subscriptions the cluster's nodes route by
(ADR-0013, amendment 2026-09-30; ADR-0052). A Xmip Journey is created when a
Subscription matches a published Message, which is routing. A Subscription is
drawn in a Xmip Application and bound in a node's TOML. Each one's name, the cluster, the node, its filter, where
it leads, its state, what it picked up, what it holds and since. One command
for the noun, and its actions on what it selects:

```text
xmip subscriptions [pattern] --location <scope> --name <subscription>
  --sort <column> --order ascending|descending --toml
xmip subscriptions [pattern] --location <scope> --name <subscription>
  --act pause|resume|debug --yes --who <name> --toml
```

The pattern is `*` and `?` over each Subscription's node, or its node and
name as `xmip:///<cluster>/node/<node>/subscription/<name>`; `--location`,
`--sort` and `--order` mean what they mean for `audit`, and the columns are
subscription, cluster, node, filter, destination, state, picked-up, held and
since. The table also has send-ports, the Send Ports its destination reaches,
`send_ports` in a document (ADR-0013, amendment 2026-11-11), which is not
sorted by. `xmip health`,
`list` and `show` say on each record and row where its work came from and
went, `from <from> → to <to>`, and a document's `from` and `to`, the
runtime's words for the scope where the publication draws it, else for the
Receive Location, Subscription or Send Port drawn above it; nothing else
beneath a node carries traffic or says either (`OperatorSurface::ends`;
ADR-0052, amendments 2026-11-11 and 2026-12-09). `xmip health`
says the cluster as every surface shows it, `cluster <short name>` and, in
parentheses where the publisher names it, what a tooltip would carry; a
document's `cluster` holds both, `shown` and `title` (`cluster_named`;
ADR-0028, amendment 2026-11-28). On a node's own
row, `xmip:///<cluster>/node/<name>`, `list` and `show` say beneath it what
the node is for, each role it declares with its meaning, a line each —
`receiving: takes Streams in and makes Messages` — and a document its
`purpose`, the same words (`ScopeItem.Purpose`, the runtime's
`node::NodeRole::purpose`); no other row has one (ADR-0056, amendment
2026-11-13; the owner, 2026-11-12: *what are nodes purpose*). Which
Subscriptions a line selects and in what order is
`operate::surface::subscription_query`'s, the one the web's Subscriptions view
and `Get-XmipSubscription` ask; `--act` takes an action on every one of them,
previewed until `--yes` (*An action on what a list selects*). Paused, the
Messages a Subscription matches are held — kept in the Ledger, counted, not
picked up — and a pause survives a restart of the node; resumed, it picks up
what it held, oldest first. Remove is none of its actions: a Subscription is
added and removed in the TOML configuration of the Xmip Application that
draws it, and `--act remove` is REFUSED naming Pause, Resume and Debug (exit 2).
Over a live node the action is asked at the node's door, written to Xmip
Storage and taken by the node that routes by the Subscription, audited there
as `subscription.pause` or `subscription.resume` (ADR-0014, amendment
2026-11-13).

## Event subscriptions

`xmip event-subscriptions` lists the Event subscriptions the cluster's
nodes hold (ADR-0065, amendment 2026-09-29): each one's number on its node,
the subscriber (a Party), the cluster, the node, the action it subscribes to,
its state, queued against capacity, delivered, missed and since. The node is
the one its subscriber connected to, not the one it hears: an Event
subscription on any node hears the matching Events of every node of the
cluster (ADR-0065, amendment 2026-10-02), and the links that carry them
between nodes are the cluster's, not Event subscriptions, and never listed.
A member a node there does not hear is said read-only under the table, one
line each — `RX1: not hearing xmip:///CL1/node/TX1 since
2026-10-02T12:00:00Z: connection refused` — and as `unheard` in `--toml`,
so no Event is missing silently.
An Event subscription is not a Subscription: it hands Events to a Party, and picks no
Message up. One command for the noun, and its actions on what it selects:

```text
xmip event-subscriptions [pattern] --location <scope> --id <n>
  --sort <column> --order ascending|descending --toml
xmip event-subscriptions [pattern] --location <scope> --id <n>
  --act pause|resume|remove --yes --who <name> --toml
```

The pattern is `*` and `?` over each Event subscription's node and the scope
it reaches; `--location`, `--sort` and `--order` mean what they mean for
`audit`, and the columns are subscriber, cluster, node, action, state, queued,
delivered, missed and since. Which Event subscriptions a line selects and in
what order is `operate::surface::event_subscription_query`'s, the one the web's
Event subscriptions view and `Get-XmipEventSubscription` ask; `--act` takes
an action on every one of them, previewed until `--yes` (*An action on what
a list selects*). Paused, an Event subscription keeps queuing and hands
nothing over, resumed it hands over what queued, removed it is gone, each
audited by its hub as `event.pause`, `event.resume` or `event.remove`. Over
a live node the action is asked at the node's door, and today the node
refuses it, since the hub that holds an Event subscription is another
process's (open problem 303).

## Dead Message Queue

`xmip dead-messages` lists what each node's Dead Message Queue keeps
(ADR-0052, amendment 2026-10-01): every accepted Message that no
Subscription matched, kept in the Ledger with its receive context, what its
gates concluded, its promoted properties and every Subscription's reason for
declining. It is not a dead letter queue: a failed Message never goes there.
A row is when it was received, the Message's identifier, the cluster, the
node whose queue keeps it, the Receive Location it arrived at and how many
Subscriptions declined it; a node publishes its oldest hundred. One command
for the noun, and its action on what it selects:

```text
xmip dead-messages [pattern] --location <scope> --message <id>
  --sort <column> --order ascending|descending --toml
xmip dead-messages [pattern] --location <scope> --message <id>
  --act replay --yes --who <name> --toml
```

The pattern is `*` and `?` over each entry's node, or its node and Message as
`xmip:///<cluster>/node/<node>/dead-message/<message>`; `--location`,
`--sort` and `--order` mean what they mean for `audit`, and the columns are
received (the default, oldest first), message, cluster, node,
receive-location and declines. Which entries a line selects and in what
order is `operate::surface::dead_message_query`'s, the one the web's Dead
Message Queue view and `Get-XmipDeadMessage` ask. `--message` alone opens
the one Message: its gate verdicts, its promoted properties and every
Subscription's decline, in the order written; `--toml` carries them as
`validation`, `promoted` and `declines`, each a list of `name` and `value`.
`--act replay`, once a Subscription is added or fixed, routes each Message
selected again against its node's Subscriptions of now, creates a Journey for
each match and takes it out of the queue, once; a Message that still matches
nothing stays and its Replay is REFUSED in words. Replay is a Message's one
action, and any other is REFUSED naming it (exit 2); it is previewed until
`--yes` (*An action on what a list selects*). Over a live node the Replay is
asked at the node's door, written to Xmip Storage and taken by the node
whose queue keeps the Message, audited there as `message.replay` (ADR-0014,
amendment 2026-11-13).

## A Work Process's Instances

`xmip instances [work-process]` lists the Instances of each Work Process at
or beneath `--location` (runtime-model.md section 22; ADR-0066,
amendment 2026-11-25; the owner, 2026-11-25: *A Work Process is like an
Orchestration in BizTalk. So it is aware via subscriptions, even when running
or not*), the one its argument names where it names one:

```text
xmip instances [work-process] --location <uri> --instance <id> --toml
xmip instances --kind <work-process|receive-location|send-location>
xmip instances --sort <name|state|started|duration> --order <ascending|descending>
xmip instances [work-process] --location <scope> --instance <id>
  --act resume|dismiss --yes --who <name> --toml
```

One table lists them, newest started first; `--sort` orders it by
`name` (kind, Definition), `state`, `started` or `duration` instead, a time
or a duration greatest first and a word ascending unless `--order` says,
the identifier only breaking a tie (ADR-0066, amendment 2026-12-08; the
owner: *The instances, sorted by id does not help*); a column it does not
take is refused (exit 2). Beneath it, each Work Process says its kind and
its URI, how many Instances the list holds and how many Messages that
failed wait in its queue. Each Instance is named by its complete Xmip URI
— the cluster, the node that runs its Definition, a Location's Port, the
Definition by its kind and name, then its identifier, the Journey of the
Message that started it:
`xmip:///<cluster>/node/<node>/WorkProcess/Order%20in%20parts/Instance/0198…`,
each name percent-encoded as a segment holds it, as every surface names it
(`operate::surface::instance_uri`; ADR-0066, amendment 2026-12-09; the
owner, 2026-12-09: *A guid does not tell a person what it is. A complete
Xmip Uri does, drillable*). Every step of it is a `--location` that drills
to what lies beneath it — the cluster, the node, the Port, the Definition,
the Instance alone — and, the node left out, the same Definition on every
node (ADR-0027, amendment 2026-10-06). Each shows its node, when it started
and how long it ran — to its stop, or to now — and whether it is running, waiting,
failed, dismissed or completed, what it waits for — `message`, `time` or
both — until its earliest deadline, each Correlation it holds a key in with
the key, its own values and its path: each node a Message of it took a step
on, by the node's name, oldest first — `RX1 › WP1 › TX3` — the count of
turns it replaces having said nothing of where (ADR-0066, amendment
2026-12-09; problem 445; the owner, 2026-12-08: *jumps between
processes or nodes is instructive. The number presented now is
uninformative*). A Receive Location's Instances are listed too, each a
Message it received, named `…/ReceivePort/Orders/ReceiveLocation/OrdersIn/Instance/<message>`,
and a Send Location's, each a Journey it sent a Message on — the Location
its Send Port's failover took, since the operator asks where it went —
named `…/SendPort/Billing/SendLocation/BillingHttps/Instance/<journey>`;
`--kind` lists one kind alone, and a word
that names none is refused (exit 2). Each Message that failed in the queue
is listed with its Journey, its place and why, and the line that resumes or
dismisses it, `xmip message <journey> --location <node> --act
resume|dismiss`. An Instance declares no action of its own: `--act` on
`instances` takes a Journey's action, Resume or Dismiss, on the Journeys of
the Messages that failed in the queues of the Definitions selected —
with `--instance`, on the one Journey that failed that Instance — previewed
until `--yes` (*An action on what a list selects*), each taken as every
failed Message's is, by the node that runs the Work Process.
`--instance` opens one: its URI and its state, and beneath it each step of
the URI with what it is, as a GUI's tooltip says it, and its own URI; its
code and why where it failed, its keys and values, its path with each step
beneath it in words — `received at OrdersIn on RX1`, `work-processed by
Order in parts on WP1`, `sent by Billing through BillingHttps on TX3`, each
with when, the Message and the URI of its Definition on that node — and its history
of Messages — when, what
(started, arrived, due, made, published, failed, resumed or dismissed), the
Message and the Journey — the newest sixty-four, the earlier counted. A node
publishes the newest twenty of each Work Process it runs; which are listed is
`operate::surface::instance_query`'s, the one the web's Instances view and
`Get-XmipInstance` ask. `--toml` writes `xmip_operate.h` section 29's shape, in the order listed,
each pair as `name` and `value`.

## A Message that failed

`xmip message` lists the Messages that failed and resumes or dismisses
their Journeys (runtime-model.md section 13; ADR-0013). A Message travels to one Send
Port on each Journey; when every Send Location of its Port failed its tries it is written
Failed, with why, and waits in its Port's queue. The node publishes, at the
Port's scope `xmip:///<cluster>/node/<node>/SendPort/<Port>`, what the Port
sent, what failed, how many failed wait in its queue and the last that
failed and why. With no Journey named, every Message that failed at or beneath
`--location` — a cluster, a node or one Send Port's scope — is listed Port by
Port: how many wait, and a page of them, each its Journey's identifier, its place in
the queue and why — read from Xmip Storage where the node runs in the
process, or the oldest its publication carries (`[tuning] failed_window` of
each Port, a hundred by default). `--offset` is where each Port's page
starts, 0 the oldest, and `--limit` the most of each Port. Read from Xmip
Storage, the list is the Port's index of failed Messages, in the order they
failed: `--offset` is a place in that index, as the last page's `more:`
said. A publication carries only its node's window, each Message with its
place in the Port's queue and none in the index, so read from one
`--offset` is a place in the Port's queue and no `more:` follows — the two
lists are kept in two places, and a `more:` is only ever given back to the
surface that said it:

```text
xmip message --location <scope> --offset <place> --limit <count> --toml
```

A list says plainly which of three it is. An answer exits 0, and where none
fails it says *No Message that failed waits at or beneath* and the scope. A surface
that cannot list failed Messages — no node reached, no runtime loaded, no
publication read yet — says `NOT LISTED:` on stderr, that whether any wait is
not known and not that none do, and exits 1. A surface that asked and was
not answered, Xmip Storage not answering the node, says `FAILED:` with the
runtime's words and exits 1. `--toml` carries the same as `listed` and
`failure` beside `failed_messages`, with the same exit.

`--act` takes a Journey's action, Resume or Dismiss, on the Journeys of the
Messages the list shows — the page `--offset` and `--limit` say — or, with a
Journey's identifier the argument, on that one alone; previewed until
`--yes` (*An action on what a list selects*):

```text
xmip message [journey] --location <scope> --offset <place> --limit <count>
  --act resume|dismiss --yes --who <name> --toml
```

Resume writes it Active, from its last checkpoint, its tries begun anew,
and takes it up again from the end of its Port's queue — or from its place,
where it blocks its sequence; Dismiss writes it Dismissed, its history,
Message and Stream kept, and takes it out of the queue. A Journey named with
no `--act` cannot be obeyed (exit 2): `message` alone lists. Over a live
node the action is asked at the node's door, written to Xmip Storage and
taken by the node that sends the Port, audited there as `journey.resume` or
`journey.dismiss` (ADR-0014, amendment 2026-11-13). A Journey that is no
longer Failed, or a node that does not send its Port, is REFUSED in the
node's words.

## The debugger

```text
xmip debug --act activate --yes --location <node scope>
xmip debug <cluster>/subscription/<name> --set --expression "<Expression>"
xmip debug [--wait] --toml
xmip debug <journey> [--section <n>] [--page <n>]
xmip debug [<journey>] --act resume --yes
```

A Journey that reaches a breakpoint pauses before its Subscription's
destination takes it, and `debug` lists it on a line of its own until it is
resumed, whichever node it paused on. `--wait` answers with the next one to
pause. A Journey created shows what its Message carries, one page of one
Section's content at a time, and needs the role Developer; setting a
breakpoint and every action need Operator. `xmip help` says each option.

## A secret

A Location names the proof it presents to the party it connects to with
`secret = "<name>"`; the secret is kept in the Administration Database, its
value sealed by Xmip, and never in the TOML (ADR-0019 and ADR-0063,
amendments 2026-10-29).

```text
xmip secret --location <node scope> --toml
xmip secret <name> --set --kind password|key|certificate --file <path>
  --location <node scope> --who <name>
```

`secret` alone lists what the node keeps: each secret's name, kind, and when
and by whom it was set — never a value; no surface reads one back. `--set`
sets the secret the argument names, through the node at `--location` — the
one node the surface reaches where it names none — admitted by role and
audited with the name, never the value (`xmip_operate.h` section 24,
`xmip_secret_v1` and `xmip_secrets_v1`). The value is never typed on the
line, where every process on the machine could read it: it is read from
`--file`, or from standard input where the line names none, its line end
taken off. Exit 0 when it was set, 1 when it was not, 2 for a line the
command does not take — a name with no `--set`, a set with no `--kind`, or
`--set` on another noun. `Set-XmipSecret` is the same act in PowerShell.

## Reports

A Report presents existing data; a Quest probes for data to present in a
Report. `xmip report` lists every Report in one list, Xmip's own and every
one a module adds, and each says which it is (ADR-0072, amendment
2026-11-10 and 2026-11-12): *Report*, it presents data that already exists,
or *Probing report*, it presents what a Quest probes first.

```text
xmip report [name] --toml
xmip report <name> --configuration <path> [--node <node>]
  [--parameter <choice>] [--row <name>] [--publication <path>] --toml
```

The list says both kinds in the runtime's words, then a row per Report: its
kind, its name, what to expect and what it covers, the long sentence last.
What to expect is the runtime's: *last probe took 4 ms*, read back from the
audit where this executable's records go, *not probed yet*, or *not yet
available* for one listed and not built. `xmip report <name>` shows one: a
quick one with the command that presents it — `xmip audit`, `xmip
dead-messages`, `xmip subscriptions`, `xmip list`, mapped here from the
reader's entrypoint the runtime names — and one the runtime opens, a quick
one it reads or a Quest's, with its parameter's choices, its levels and the
line that opens it; the name is the runtime's to find, and one that is none
is refused in its words, naming those there are. `--configuration` opens a
Report the runtime opens on a node's configuration, or a cluster's
`cluster.xmip` sliced for `--node`, told apart by what the file holds,
reading it or probing it with its Quest, and changes nothing (ADR-0072,
amendment 2026-12-09). A quick Report another command presents, or one not
yet available, is refused for what it is before the file is read. It
prints whether it was read or probed, the tally, each state in the
runtime's words with its count, and a row per item under the runtime's
words for a row and its detail, or with `--row` one row in full, what is
behind it and the actions that close it; what a Report does not answer is
left out. The Permission, Firewall & Proxy Report, `xmip report 'Permission, Firewall & Proxy'
--configuration cluster.xmip --node <node>`, shows what is blocked and why:
every node of the cluster's file, a row per crossing it makes or accepts,
open or blocked, by the firewall named beside it, by the proxy settings —
the file the cluster's file names in `[environment] proxy`, standing in for
the infrastructure's, and each node's own `[proxy]` — or by both, its cause
the firewall's word beside the proxy's (ADR-0072, amendment 2026-12-10;
ADR-0079). It counts how often Xmip attempted each, how often it was
refused and when last from the publication `--publication` names — a
node's own or its cluster's gathered one, read and handed to the runtime as
its text, a file that cannot be read FAILED, exit 1; without one nothing is
counted for crossings. Dependency reads deployments and traffic from the
publication. Capacity and Throughput and latency use the selected node's
measurements from it or ask the local node if omitted. A crossing opened in full with
`--row` that goes through a proxy is probed through it, an inspecting
proxy's certificate flagged. It takes no `--parameter`. Where the audit cannot be read, every Report is listed all
the same, each Quest's entry says its last probe could not be read, and the
runtime's sentence follows the list. `--node` is `certificate`'s option
too, read here as the node a cluster's file is sliced for;
`--configuration`, `--parameter`, `--row` and `--publication` are this
command's alone. `--toml` is the runtime's document whole: the list, one
entry, or the Report opened.

The list, each entry's kind, what an opening finds and every refusal are
the runtime's (`xmip_operate.h` section 25, `runtime::report`, the same
`Get-XmipReport` and the Reports view read through the C ABI). Each
opening is audited by the runtime under program `xmip`, where this
executable's records go: a probe as `quest.probe`, a read as
`report.read`. Opening reads, so an Observer may run it, and it is an MCP
tool. A Report that is none, not yet available or presented by another
command, a parameter or row it does not take, and a runtime that is a remote
build are REFUSED in words, exit 1, `refused = "…"` under `--toml`; a
probe naming another option than its own, or nothing to probe, is a line
that cannot be obeyed, exit 2.

## Reading the audit

`xmip audit` reads that file back — every program's records in it, not
only this one's — through the audit capability's one reader
(`xaudit::audit_read`, the one `xmip_audit_read_v1` answers by; ADR-0062,
amendment 2026-09-29), the reader the web's Audit view and `Get-XmipAudit`
call. Its argument and options are the query's words, and what each means is
the capability's:

```text
xmip audit [pattern] --location <scope> --host <name> --program <name>
  --record <id> --severity <word> --action <word> --from <time> --to <time>
  --sort <column> --order ascending|descending --offset <n> --limit <n>
  --verify --toml
```

The pattern is `*` and `?` over the location each record's process declared
(ADR-0053 clause 3); a record with none is at the root, which only `*` names.
`--location` is a scope and everything beneath it, `--host` the records of
programs that declared no location on that machine, `--program` one program
exactly: who a record is, is never read out of a program's name. `--from` and
`--to` are RFC 3339, or a date and time with no zone, read as Coordinated
Universal Time (UTC). Newest first, 100 records a page and 1000 at most.

Text is a header — `N of M records in <file>` — then the groups one step down
the drill (clusters and hosts at the top, a location's nodes and its own
programs, a node's programs), then a table: time, node, program, action,
phase, severity, summary. `--record <id>` prints that record's every field,
its scope and its properties. `--toml` is the read whole: `file`, `read`,
`matched`, `offset`, `limit`, `groups`, `records`, and the `actions`,
`columns` and `severities` there are to choose from.

`--verify` walks the audit chain of each writer of the records matched —
a node's location, or a program's name — whole, and prints one sentence for
each after the records: OK and how many records, or FAILED and the first
place it breaks, a record deleted, changed or out of order (ADR-0070 clause
5); `chains` in TOML, each with `writer`, `records`, `whole` and `said`.
After them comes one sentence for each part of the file that is not a whole
record: FAILED for a record whose write was interrupted, which the next
append kept as written and sealed, in no chain; UNFINISHED for the file's
end, a write still going on or not yet sealed; `fragments` in TOML, each
with `offset`, `length`, `sealed` and `said`. A chain that breaks exits 1,
and so does a sealed fragment; an unfinished end does not. It reads no payload, so an Observer may run it
(ADR-0009, amendment 2026-09-06). A query the capability
does not take is its REFUSED sentence on stderr, exit 2; with no audit
directory stated the records went to the operating system's log, which is
said, exit 1.

## Why this is Rust and not .NET

The owner, 2026-10-12: *the CLI has to be usable without .NET. If you are
on an MCU or any kind of edge device, .NET might not be the way to go*;
and *everything will go through the ABI unless it is Rust2Rust, then it is
traits*. So the command line links xmip-core-operate and the runtime's
crates and calls their Rust, and no native library is loaded and no C ABI
crossed (ADR-0014, amendments 2026-10-12 and 2026-11-17). The PowerShell
module and the two GUI hosts stay .NET for their tooling, and reach the
same rules through the C ABI.

## Shape

The package `xmip-core-cli`, a member of the estate's one workspace and its
own root when checked out alone (ADR-0016, amendment 2026-11-20), with one
binary, `xmip`.
`src/invocation.rs` and `src/invocation/` parse the line into a command, its
one argument and its options, knowing nothing of the runtime or the
console; one module per command in `src/command.rs` and `src/command/`
renders over the writers it is handed, so every rendering is tested without
a console; `src/run.rs` answers a parsed line over those writers — the
executable's console, or an MCP call's own (`src/mcp/`). `src/main.rs` wires
the console, the process's declaration and the audit (`src/command_audit.rs`),
and nothing else. `src/json.rs` writes a document, `src/time.rs` a moment and
`src/text_table.rs` a column, each as the command line always wrote them;
`src/system/` is the one folder that asks the operating system anything —
Ctrl+C, and who the command runs as — and the one that may hold unsafe code.
`build.rs` copies `cli.toml` beside the executable and, on Windows, links
into it what it says it is: the Xmip mark with the command line's badge,
`src/icon/xmip-x-command-line.ico`, which `Sync-XmipEstate -Brand` copies
here, and its version resource, "Xmip command line", both from
`xmip-core-node`'s `executable` (ADR-0053, amendment 2026-12-06).

`tests/` holds one file per command and one each for parsing, the usage,
the surface a line opens, the audit and the MCP server, over
`tests/support/fake.rs`, a surface a test writes, and `tests/support/noun.rs`,
real snapshots written to a
temporary folder. The rules the renderings rest on — which surface wins
when several are named, what a wildcard selects, what a status means,
whether a module conforms — are tested once, beside them in
`xmip-core-operate`, `xmip-core-abi` and the runtime. `command_audit` runs
the built executable once to prove a refused line lands as a record;
`audit_command` reads back records it wrote to a folder of its own;
`mcp_server` scripts one MCP session against the test cluster's names; the
gathered-cluster tests serve a real local operate listener.

## Public contracts and compatibility

None as a library. A command line is an operator surface; nothing depends on
it as a library. The TOML it emits is what a pipe reads (ADR-0014 clause 10),
and the commands and their output are pre-alpha and unstable.

Bound to `XMIP_ABI_VERSION` and `XMIP_OPERATE_VERSION` through `abi`. A
module that reports a different handshake version is reported as a
disagreement, not silently accepted.

## Dependencies

The Xmip crates it calls, Rust to Rust: `xmip-core-operate`, the surface
every command reads and the operating rules; `xmip-core-runtime`, the node's
rules — its plane, its loader, its report and its declarations;
`xmip-core-configure`, the cluster's file; `xmip-core-action`, the actions of
each type; `xmip-core-process` and `xmip-core-process-bpmn`, a Work Process's
design; `xmip-core-observe` and `xmip-core-node`, the publication's records and the
scope's words; `xmip-core-abi`, the boundaries and what a status means;
`xmip-core-audit` with its file sink and the operating system's logs;
`xmip-core-library-net`, JSON-RPC 2.0 (`net::rpc`); `xmip-core-library-codec`,
the civil calendar; `xmip-core-provision`, a person's request; and
`xmip-core`, the Clock and an audit record's words. Beyond them: `serde_json`,
and on Windows `windows-sys` and elsewhere `nix` for Ctrl+C and the user.
Each estate crate is taken from the root's `[workspace.dependencies]`, by
path, its working tree (ADR-0005, amendment 2026-11-28).

## Not this repository's

- Not a runtime. It drives a runtime, and holds no execution state.
- Not a place for domain logic. A rule that belongs in a Work Process does
  not belong in a subcommand.
- Not the PowerShell surface. `xmip-core-powershell` reaches the same rules
  through the C ABI; it does not shell out to this.
- Not where the scope tree, the surface precedence, the wildcard selection or
  the English live, nor what a status code means or whether a module
  conforms. A fix to any of those goes to `operate::surface`, the runtime or
  `abi`, and reaches every surface at once.

## Verification

`cargo test` and `cargo clippy --all-targets -- -D warnings` in this
repository; in the estate `xgit` builds and tests it against every crate's
working tree. `xmip probe` against a conforming module, abi's `conforming`
example, is the first of the seven conformance rules in section 11 of
`doc/specification.md` in xmip-core-abi.

Status: pre-alpha.

## A Work Process design

`xmip process view`, `edit`, `check` and `compile` work on a design's file
(ADR-0066), and `xmip help` says each and its options. What they answer is
the runtime's, `runtime::process_design`, the one `xmip_operate.h` section 31
hands the designer in VS Code, so a design draws, edits and compiles alike in
both. The command line links BPMN 2.0 and carries it to the runtime, which
names no format; another is found among the module libraries in the folder
`--path` names. `edit` replaces the design's file whole and nothing else in it
changes; `compile` writes the unit's folder beside the design or under `--out`.
The audit records the act and the files, never what is in them.

## Integration promotion

Use `xmip integration export`, `bindings` and `import` to stage a candidate offline.
See `module/platform/configure/doc/integration-promotion.md` in the Xmip workspace for examples.
