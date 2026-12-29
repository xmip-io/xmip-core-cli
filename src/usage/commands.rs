/// Every command and option, how a scope is written, and the commands that
/// make and read: audit, certificate, database and process.
pub(crate) const USAGE: &str = r#"xmip — the Xmip command line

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
  xmip integration <action> <file> <with> <new-file> [bindings.toml] [values.toml]
                            a new file made offline, never activated and
                            never over one that exists; <action> is one of
                            preprocess <design.xmip> <values.toml>
                            <candidate.xmip>;
                            export <source.xmip> <name> <package.toml>;
                            bindings <site.xmip> <package.toml>
                            <bindings.toml>;
                            import <target.xmip> <package.toml>
                            <candidate.xmip> [bindings.toml [values.toml]]
  xmip process <act> <design> [edit or module]
                            a Work Process design viewed, edited, checked
                            or compiled to the unit a node loads; <act> is
                            one of view <design>; edit <design> <edit>;
                            check <design>; compile <design> <module>
  xmip validate <toml>      check a node configuration without starting it
  xmip certificate [file]
                            a person's key and request (--operator) or
                            its signing (--sign); a node's key and
                            certificate from the cluster's authority
                            (--node), or its request, signing and
                            import across an air gap; the authority
                            set up, inspected, revoked from, exported
                            and backed up
  xmip database <server>
                            the scripts that upgrade each database on
                            a server from the schema version it holds
  xmip audit [pattern]      what the audit recorded, newest first
  xmip subscriptions [pattern]
                            the Subscriptions the nodes route by; --act
                            pause or resume those selected
  xmip event-subscriptions [pattern]
                            the Event subscriptions the nodes hold; --act
                            pause, resume or remove those selected
  xmip dead-messages [pattern]
                            the Messages no Subscription matched, in each
                            node's Dead Message Queue; open one, or --act
                            replay those selected
  xmip message [journey]    the Messages that failed, at a Send Port or a
                            Work Process; --act resume or dismiss their
                            Journeys
  xmip instances [work-process]
                            the Instances of each Work Process, Receive
                            Location and Send Location, newest started
                            first, running, waiting, failed or done, with
                            their values and the path their Messages took,
                            and the Messages that failed in its queue; each
                            named by its Xmip URI, any step of it a
                            --location; --kind chooses one kind; with
                            --instance <id>, one with its history; --act
                            resume or dismiss the Journeys that failed
  xmip secret [name]        the secrets a node keeps, never a value; with
                            --set, set one through the node
  xmip debug [journey]      the debugger: the Journeys paused at its
                            breakpoints, one line each, or one opened;
                            with --set, a breakpoint set on the
                            Subscription named; --act activate,
                            deactivate, resume or remove
  xmip report [name]        every Report, quick or taking longer; with
                            --configuration, opened on a configuration;
                            with --publication, what it counts attempts from
  xmip mcp                  a Model Context Protocol server on stdin and
                            stdout: the read commands as its tools, the
                            scopes as its resources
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
  --who <name>              with pause, --act or --set: who
                            acts, instead of the current user; over
                            --remote the node takes the act as your
                            certificate's subject, over --local as the
                            user you run as

A <scope> is one scope, or a wildcard over the scopes that exist:
* for any run of characters, ? for exactly one, everything else
literal, case-insensitive — what PowerShell's -like matches and what
the GUI's filter box matches (ADR-0059 clauses 7 and 8).

  xmip health "xmip:///CL1/node/RX*"     every node of cluster CL1 named RX…
  xmip health "xmip:///CL1/node/*/membership"
                                         each node's membership: Stressed
                                         where its save is not its peers',
                                         Done where a later start of the
                                         node is its member
  xmip list "xmip:///CL1/node/*/ReceivePort"
                                         each node's Receive Ports, their
                                         Receive Locations beneath them

CL1 and RX1 are names a cluster's file gives; they mean nothing to Xmip,
and a node receives because it declared receive, never because of its name.

health, measure, list and show answer for each scope a pattern names,
one after the other, and never add them together; pause and resume act
on each. A pattern that matches nothing is REFUSED, naming the pattern
and what there is, and exits 1 — never 0, which would read as all
clear. <toml>, <library> and <code> name a thing, not a selection, and
take no wildcard.

A paused scope takes no new work until it is resumed: a node, its
receive, send or process stage, named where it begins (<node>/SendPort
holds the send stage), or a Receive Location, Send Port or Work
Process it runs. The node it is on takes the act at its door and
says OK, or ASKED where it has not taken it yet (exit 0). UNCERTAIN
(exit 3) is neither taken nor refused: the node was lost after it was
asked, so check the scope's state before repeating it.

mcp is for an MCP client that starts it (ADR-0071): JSON-RPC 2.0 on
stdin and stdout, one message a line, and nothing else on stdout. Its
tools are the read commands — abi, status, health, measure, list,
show, validate, audit, subscriptions, event-subscriptions,
dead-messages, message, instances and report, each with its options as
arguments — and never an act. Its resources are the scopes, each a
Xmip URI, read as an operator drills: the scope's row, then the rows
beneath it.
--remote, --local and --snapshot on its line choose the surface
every answer reads, and each answer is audited as its command. On
another machine it is the same line over SSH.

Every invocation is audited as program xmip (ADR-0062): the
command as it begins and ends, a non-zero exit as a failure with what
it said here, a line that could not be obeyed, anything unhandled.
Records go to Xmip:AuditDirectory in the configuration, else
XMIP_AUDIT_DIRECTORY, else the operating system's log.

audit reads that file back, every program's records in it, through
the audit capability's one reader — the one the web's Audit view and
Get-XmipAudit read. Its options are the query's words:

  --location <scope>        at and beneath a scope a process declared
  --host <name>             programs that declared no location, on that machine
  --program <name>          one program, exactly
  --record <id>             one record, every field and property
  --category <name>         Audit subject, for example Routing or "Event Subscription"
  --severity <word>         Information, Warning or Error
  --action <word>           one action, exactly
  --from <time>             at or after; RFC 3339, or a date and time read as UTC
  --to <time>               at or before, the same
  --sort <column>           at, location, node, program, host, action, phase,
                            severity or summary
  --order <word>            ascending or descending, newest first by default
  --offset <n>              where the page starts
  --limit <n>               how long a page: 100 by default, 1000 at most
  --verify                 walk the audit chain of each writer of the records
                            matched and say where it breaks, or OK, and
                            say each record whose write was interrupted

  xmip audit "xmip:///CL1/*" --severity Error
  xmip audit --location xmip:///CL1 --from 2026-09-29

[pattern] is * and ? over the location each record's process declared;
a record with none is at the root, which only * names. Beneath the
header come the groups one step down — clusters and hosts, a
location's nodes and programs, a node's programs — then the records.
A query the capability does not take is REFUSED in its words and
exits 2; with no audit directory stated there is nothing to read,
which is said, and exits 1.

certificate makes and signs the certificates a cluster's own
authority stands behind (ADR-0034, amendments 2026-10-15 and
2026-10-22). A person's, for reaching a node's operate listener —
client authentication alone, CN=<person>:

  --operator <person>       make a fresh key and a request naming the
                            person, as their directory knows them —
                            alice@example.org — into --out, the
                            current folder unless said:
                            operator.key and operator.csr
  --sign <toml>             sign <request> by the authority the node
                            configuration's [provision.operator]
                            names, valid for its lifetime; a request
                            asking more than client authentication
                            for a person is REFUSED

A node's, for server and client authentication, valid ninety days:

  --node <node>             with --authority <folder> and --cluster
                            <cluster>, issue the node a fresh key and
                            a certificate from the authority kept
                            there, made where none is, for its own
                            name and every one of --names
                            <name,name>, into --out: node.pem,
                            node.key and anchors.pem (ADR-0015,
                            amendment 2026-10-21). Without
                            --authority, on a node no network route
                            reaches the authority from: write a fresh
                            key, node.next.key, which stays, and a
                            request, node.csr, into --out, to carry
  <request> --authority <folder>
                            sign a carried node.csr by the authority
                            kept there, never made: its signature
                            verified, its names exactly --names where
                            given; the chain to --out, never over a
                            file, or to stdout, to carry back
  <chain> --import <folder> on the node, import the chain into the
                            folder its request was made in: every
                            signature checked, the leaf for
                            node.next.key and the request's names,
                            valid now, reaching anchors.pem where the
                            node holds one; then node.pem, node.key
                            and anchors.pem are written. Where the
                            node held no anchor it says the
                            authority's SHA-256: compare it by
                            another way
  --inspect <path>          a certificate file: its leaf and whether
                            its renewal is due — make the next request
                            when it says RENEWAL DUE; an authority's
                            folder: the authority and every
                            certificate it signed with its standing

The cluster's authority — the premises' own ACME service, which a
node serves where [provision.node] names internal-ca and serve:

  --authority <folder> --cluster <cluster>
                            set it up: kept there, made where none
                            is; --publish http://host:port records
                            the plain-HTTP address its revocation
                            list (/crl) and certificate
                            (/authority.cer) are fetched from, which
                            every certificate it signs from then names
  --revoke <serial>         with --authority, revoke a certificate it
                            signed, --reason <word> (keyCompromise,
                            superseded, affiliationChanged,
                            cessationOfOperation, privilegeWithdrawn;
                            unspecified unless said), listed at once
  --export <file>           with --authority, write its certificate,
                            --format pem (the default, a .crt for a
                            Linux trust store), der (a .cer for
                            Windows) or crl (its revocation list),
                            never over a file
  --backup <folder>         with --authority, copy the whole
                            authority, its key among it, into an
                            empty folder; the copy is the same
                            authority
  --out <path>              where a request, a chain or a node's files
                            are written. Nothing of a person's is
                            overwritten.

  xmip certificate --operator alice@example.org --out phone
  xmip certificate phone/operator.csr --sign node.xmip --out phone/operator.pem
  xmip certificate --node RX1 --cluster CL1 --authority ca --names RX1.xmip.test --out RX1
  xmip certificate --node RX1 --names RX1.xmip.test --out tls
  xmip certificate tls/node.csr --authority ca --names RX1,RX1.xmip.test --out RX1.pem
  xmip certificate RX1.pem --import tls
  xmip certificate --inspect tls/node.pem
  xmip certificate --authority ca --cluster CL1 --publish http://ca.xmip.test:8080
  xmip certificate --revoke 5B8E9CC6D36BF3DB --authority ca --reason keyCompromise
  xmip certificate --export ca.cer --authority ca --format der

Running a signing is the approval: whoever may read the authority's
key signs, after checking out of band that the request is the
person's or the node's. Every act is audited.

database writes the scripts that bring each Xmip database on a server
IT runs — <server> is postgresql, mssql or mariadb — from the schema
version it holds to this build's (ADR-0015, amendment 2026-10-20). Every
database records its version, and every surface shows it, at
xmip:///<cluster>/node/<node>/storage/<domain>. An upgrade only adds:
tables, columns and indexes, and the version it reached. One script to
each database, 04-<domain>-upgrade-<from>-<to>.sql, run as the schema's
owner, as deploy/database/<server>/README.md says.

  --from <version>          the schema version the databases hold
  --to <version>            the version to bring them to; this build's
                            unless said
  --out <folder>            write the scripts there, made where it is
                            missing; printed unless said. Nothing is
                            overwritten.

  xmip database postgresql --from 1 --out upgrade

process works on a Work Process design's file (ADR-0066), reached by no
node: view writes the design as a designer draws it, its steps, flows
and problems, as JSON, or TOML with --toml; edit makes one edit, JSON in
the design format's own shape, and writes the file whole, the rest of it
as it was; check says each problem at the step it names, and exits 1
where there is one; compile writes the Work Process unit in a folder of
its crate's name, over what an earlier compile wrote there: Cargo.toml,
src/lib.rs, and module.toml, its [[modules]] entry for cluster.xmip.

  --format <word>           the format the design is read by: bpmn, BPMN
                            2.0, unless said
  --path <folder>           look for the format among the module
                            libraries in the folder too, after BPMN
                            2.0, which xmip holds itself; their code is
                            run, so name a folder you trust
  --version <a.b.c>         with compile, the module's version; 0.1.0
                            unless said
  --out <folder>            with compile, where the unit's folder is
                            written; beside the design unless said

  xmip process check orders.bpmn
  xmip process edit orders.bpmn '{"edit":"rename","id":"S","name":"Order in"}'
  xmip process compile orders.bpmn orders-flow --version 1.0.0"#;
