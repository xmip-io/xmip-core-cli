/// Every Report, and a Quest probing a configuration.
pub const USAGE: &str = r"report lists every Report, in one list (ADR-0072, amendment
2026-11-10). A Report presents existing data; a Quest probes for data
to present in a Report. Each entry says which it is: Report, it
presents data that already exists and is opened at the command that
presents it — xmip audit, xmip dead-messages, xmip subscriptions,
xmip list — or Probing report, it presents what a Quest probes
first, and says how long its last probe took. An entry not built yet is
listed and says not yet available. [name] shows one entry; a Report
that presents what a Quest probes is opened with:

  --configuration <path>    the node configuration its Quest probes,
                            or a cluster's cluster.xmip with --node
  --node <node>             the node a cluster.xmip is sliced for
  --parameter <choice>      what it is opened for, as its entry names:
                            the regulation, one of GDPR, PDL,
                            CLOUD Act, e-Evidence, Data Act and
                            AI Act, or one a module adds; quote a
                            name that holds a space; the Firewall
                            and Proxy Reports take none
  --row <name>              one row of its second level in full: a
                            requirement, what is behind it and the
                            actions that close it; a Report whose rows
                            are already in full, the Firewall and
                            Proxy Reports' crossings, opens none
  --publication <path>      a publication, a node's own or its
                            cluster's gathered one: the Firewall
                            Report counts each crossing's attempts
                            from it; every other Report ignores it

Its rows are shown under the columns its Quest names. The Firewall
Report shows, for every node of the cluster's file, each crossing it
makes, inbound and outbound: every TCP port and every path a
file-based Location touches, the other side, whether the firewall the
cluster's file names beside it opens it, closes it or does not
declare it, and, from the publication given, how often Xmip attempted
it, how often it was refused and when last. Refused attempts come
first, then attempts no opening names, then openings never used;
without a publication nothing is counted. The Proxy Report shows the
same crossings, each reached or accepted within the proxy settings:
the infrastructure's, which a file the cluster's file names beside it
stands in for, and each node's own [proxy]. A crossing is reached
through a proxy, blocked by it, bypassing it, not through its proxy
or reached directly; accepted through a trusted proxy, from an
untrusted one or directly; and each one through a proxy is probed
through it, an inspecting proxy's certificate flagged as another's.

  xmip report
  xmip report Regulation --configuration cluster.xmip --node <node> --parameter GDPR
  xmip report Regulation --configuration node.xmip --parameter 'CLOUD Act' --row <name>
  xmip report Firewall --configuration cluster.xmip --node <node> --publication <path>
  xmip report Proxy --configuration cluster.xmip --node <node>

A probe reads and changes nothing, so an Observer may run it. It is
audited as quest.probe where this executable's records go, and the
list reads each Quest's last probe back from there. A Report that is
none, not yet available or quick, and a parameter or a row it does
not take, are REFUSED in the runtime's words and exit 1.";
