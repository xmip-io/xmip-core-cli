/// Each list of objects an operator acts on, and `--act`, `--yes` and the
/// preview: an action of the type of the objects listed (ADR-0052,
/// amendment 2026-12-09).
pub(crate) const USAGE: &str = r#"subscriptions lists the Subscriptions the cluster's nodes route by
(ADR-0013, amendment 2026-09-30). A Journey is created when
a Subscription matches a published Message, which is routing. Of each
Subscription it says its name, the cluster and the node that
routes by it, its filter, where it leads, its state, what it picked up
and what it holds. [pattern] is * and ? over each one's node, or its
node and name as xmip:///<cluster>/node/<node>/subscription/<name>. It
shares --location, --sort (subscription, cluster, node, filter,
destination, state, picked-up, held, since) and --order with audit,
and adds:

  --name <subscription>     one Subscription, by its name on its node

A Subscription's actions, for --act:

  pause                     hold what it matches: kept in the Ledger,
                            counted, not picked up; a pause survives a
                            restart of the node
  resume                    pick up what it held, oldest first
  debug                     set a breakpoint on it, the debugger active
                            ('xmip debug')

  xmip subscriptions --location xmip:///CL1/node/WP1
  xmip subscriptions --location xmip:///CL1/node/WP1 --name edi --act pause
  xmip subscriptions --location xmip:///CL1/node/WP1 --name edi --act pause --yes --who alice

A Subscription is added and removed only in the TOML configuration of
the Xmip Application that draws it: remove is none of its actions, and
--act remove is REFUSED naming them, exit 2.

event-subscriptions lists the Event subscriptions the cluster's nodes
hold (ADR-0065): the subscriber, a Party; the cluster and the node
whose hub holds it; the action it subscribes to; its state, and what
its queue queued, delivered and missed. The node is the one its
subscriber connected to, not the one it hears: it hears the matching
Events of every node of the cluster, and the links that carry them
between nodes are the cluster's, never listed here; a member a
node here does not hear is said under the table, one line each:
"RX1: not hearing <node> since <time>: <why>". [pattern] is * and ? over each
one's node and the scope it reaches. It shares --location, --sort
(subscriber, cluster, node, action, state, queued, delivered, missed,
since) and --order with audit, and adds:

  --id <n>                  one Event subscription, by its number on its node

An Event subscription's actions, for --act:

  pause                     hold its delivery; its queue keeps filling
  resume                    deliver again, what queued first
  remove                    unsubscribe it

  xmip event-subscriptions --location xmip:///CL1/node/RX1
  xmip event-subscriptions --location xmip:///CL1/node/RX1 --id 2 --act pause --yes --who alice

dead-messages lists what each node's Dead Message Queue keeps
(ADR-0052, amendment 2026-10-01): every accepted Message that no
Subscription matched, kept in the Ledger with its receive context. It
is not a dead letter queue: a failed Message never goes there. A row
is when it was received, the Message's identifier, the cluster and the
node whose queue keeps it, the Receive Location it arrived at and how
many Subscriptions declined it; a node lists its oldest hundred.
[pattern] is * and ? over each one's node, or its node and Message as
xmip:///<cluster>/node/<node>/dead-message/<message>. It shares
--location, --sort (received, message, cluster, node,
receive-location, declines) and --order with audit, and adds:

  --message <id>            one Message, by its identifier: opened, with
                            its gate verdicts, its promoted properties
                            and every Subscription's decline

A Message's action, for --act:

  replay                    once a Subscription is added or fixed: route
                            it again, create a Journey for each match and
                            take it out of the queue; a Message that
                            still matches nothing stays

  xmip dead-messages --location xmip:///CL1/node/RX1
  xmip dead-messages --location xmip:///CL1/node/RX1 --message <id>
  xmip dead-messages --location xmip:///CL1/node/RX1 --act replay
  xmip dead-messages --location xmip:///CL1/node/RX1 --message <id> --act replay --yes

secret lists the secrets a node keeps — each by name, kind, and when
and by whom it was set, never a value — and with --set sets one: the
proof a Location presents to the party it connects to, named by its
secret = "<name>" and kept in the Administration Database, sealed by
Xmip (ADR-0019, amendment 2026-10-29). The value is never typed on
the line: it is read from --file, or from standard input.

  --set                     set the secret [name] through the node
  --kind <kind>             password, key or certificate
  --file <path>             the file holding the value

  xmip secret
  xmip secret partner-x --set --kind key --file partner-x.key

debug shows the cluster's debugger: whether it is active, each Journey
paused at a breakpoint, one line each, and each breakpoint. A Journey
that reaches one pauses before its Subscription's destination takes it,
its place kept, those behind it in its sequence waiting and every other
passing; any node of the cluster shows them all, resumes them and keeps
them when another stops. The debugger is off until it is activated, and
off again once every node of the cluster stopped.

  --wait                    wait for the next Journey to pause, and show it;
                            Ctrl+C ends the wait within 25 seconds
  --section <n>             with <journey>: which Section's content, 0 the
                            first
  --page <n>                with <journey>: which page of it, 0 the first
  --set                     set a breakpoint on the Subscription named:
                            <cluster>/subscription/<name> on every node,
                            <cluster>/node/<node>/subscription/<name> on
                            one
  --expression <text>       with --set: pause only a Message whose
                            properties it holds for
  --from-hit <n>            with --set: pause from the n-th that reaches it
  --journey <id>            with --set: pause that Journey alone
  --all                     with --set: pause every Journey that reaches
                            it; else one at a time

<journey> opens one, with what its Message carries, so it is a
Developer's; the rest is an Operator's, and the list anyone's who reads.
The actions, for --act:

  activate                  let Journeys pause
  deactivate                let none pause; every paused one goes on, the
                            breakpoints stay
  resume                    every paused Journey, or <journey> alone
  remove                    every breakpoint, or the one of the identifier
                            named; a Journey paused there stays so

  xmip debug --act activate --yes
  xmip debug xmip:///CL1/subscription/edi --set --expression "message.Amount > 100"
  xmip debug --wait --toml
  xmip debug <journey> --act resume --yes

message lists the Messages that failed and acts on their Journeys
(runtime-model.md section 13): a Message travels to one Send Port on
each Journey, and when every Send Location of its Port failed its
tries it is written Failed, with why, and waits in its Port's queue.
Every one at or beneath --location is listed, Port by Port: how many wait,
and a page of them with why — read from Xmip Storage where the node
runs in this process, or the oldest its publication carries
([tuning] failed_window of each Port, a hundred by default).

  --offset <place>          where each Port's page starts, 0 the
                            oldest: read from Xmip Storage, a place
                            in the Port's index of failed Messages,
                            as the last page's 'more' said; read
                            from a publication, which carries only
                            its node's window and no index places,
                            a place in the Port's queue, and no
                            'more' follows
  --limit <count>           the most of each Port; a hundred if unsaid

  xmip message --location xmip:///CL1/node/TX1
  xmip message --location xmip:///CL1/node/TX1/SendPort/invoices --offset 40

A Journey's actions, for --act, on the Journeys of the Messages the
list shows — the one of <journey> alone where one is named; instances
--act takes them on those that failed in a Work Process's queue, or,
with --instance, on the one that failed the Instance:

  resume                    from its last checkpoint: its tries begun
                            anew, taken up again from the end of its
                            Port's queue, or from its place where it
                            blocks its sequence
  dismiss                   give it up: written Dismissed, its history,
                            Message and Stream kept, and taken out of
                            the Port's queue

  xmip message --location xmip:///CL1/node/TX1/SendPort/invoices --act resume
  xmip message <journey> --location xmip:///CL1/node/TX1 --act dismiss --yes --who alice
  xmip instances orders --instance <id> --act resume --yes

--act names an action of the type of the objects the line lists — a
Subscription's, an Event subscription's, a Message's, a Journey's —
never of the list; an action the type does not declare is REFUSED,
naming its actions, exit 2. It applies to every object the query
selects. Without --yes nothing is taken: the line says what a
confirmation asks, then each object, whether the action applies to it
and why not, and exits 0. With --yes it is taken on those it applies
to, each node asked once and each object carrying the state it was
listed in, so its node refuses one that moved since; the node applies
it and audits it. One line follows for each object, OK., ASKED.,
REFUSED: or UNCERTAIN: and the node's words — under --toml one
document, a result for each — and the line exits 1 where any was not
taken, 3 where any is uncertain: the node was lost after it was asked,
so check the object's state before repeating it. A snapshot is
never acted on: over one, --yes is REFUSED once, in its words, and
nothing is sent."#;
