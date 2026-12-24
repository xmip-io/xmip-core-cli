/// Every Report, one read, and a Quest probing a configuration.
pub(crate) const USAGE: &str = r"report lists every Report, in one list (ADR-0072, amendment
2026-11-10). A Report presents existing data; a Quest probes for data
to present in a Report. Each entry says which it is: Report, it
presents data that already exists, and is opened here or at the
command that presents it — xmip audit, xmip dead-messages — or
Probing report, it presents what a Quest probes first, and says how
long its last probe took. An entry not built is listed and says so.
[name] shows one entry, and how it is opened; a Report opened here,
read or probed, is opened with:

  --configuration <path>    node file, cluster file or folder (. for here)
                            One environment loads automatically. Otherwise
                            select a number or enter a file path. For
                            unattended use give the exact file.
                            For a node report such as Security, name
                            the node with --node when using a cluster.
  --node <node>             the node the selected cluster is sliced for
  --parameter <choice>      what it is opened for, as its entry names:
                            the regulation: GDPR, PDL, CLOUD Act,
                            e-Evidence, Data Act or AI Act; of the
                            laws that reach what a provider holds,
                            FISA 702, FISA,
                            Executive Order 12333,
                            National Security Letters,
                            Investigatory Powers Act,
                            National Intelligence Law,
                            Yarovaya Law, Assistance and Access Act
                            and IT Act; of the European Union's,
                            NIS2, DORA, eIDAS, EHDS and EUCI; of
                            Sweden's, Säkerhetsskyddslagen, KSF and
                            Bokföringslagen; or one a module adds;
                            quote a name that holds a space; the
                            Permission, Firewall & Proxy Report takes none
  --row <name>              one row of its second level in full: a
                            requirement, a Party, a certificate, a
                            crossing, a node, a part, an Application;
                            what is behind it and the actions that
                            close it
  --publication <path>      a publication, a node's own or its
                            cluster's gathered one. Supplies crossing
                            counts and Dependency evidence. Capacity
                            and Throughput and latency read the selected
                            node's measurements from it or, if omitted,
                            ask the local node.

The Permission, Firewall & Proxy Report shows what is blocked and why: for every
node of the cluster's file, each crossing it makes or accepts, inbound
and outbound, every TCP port and every path a file-based Location
touches, and the other side; whether it is open or blocked, by the
firewall, the proxy or both; and its cause, the firewall's word beside
the proxy's. The firewall the cluster's file names beside it opens a
crossing, closes it or does not declare it; the proxy settings, the
infrastructure's, which a file the cluster's file names beside it
stands in for, and each node's own [proxy], reach a crossing through a
proxy, block it, let it bypass, leave it not through its proxy or reach
it directly, and accept one through a trusted proxy, from an untrusted
one or directly. From the publication given, it says how often Xmip
attempted each crossing, how often it was refused and when last;
without one nothing is counted. A crossing opened in full with --row
that goes through a proxy is probed through it. The Send Location's
explicit destination port takes precedence over the protocol default.
An inspecting proxy's certificate is flagged as another's.

  xmip report
  xmip report Regulation --configuration cluster.xmip --node <node> --parameter GDPR
  xmip report Regulation --configuration node.xmip --parameter 'CLOUD Act' --row <name>
  xmip report 'Permission, Firewall & Proxy' --configuration node.xmip --publication <path>
  xmip report Resilience --configuration cluster.xmip --node <node> --row 'Xmip Storage'

Opening reads and changes nothing, so an Observer may run it. A probe
is audited as quest.probe, a read as report.read, where this
executable's records go, and the list reads each Quest's last probe
back from there. Each row is the runtime's: its state, its name and
its detail, under the words the runtime calls them. A Report that is
none, not built or opened at another command, and a parameter or a
row it does not take, are REFUSED in the runtime's words and exit 1.";
