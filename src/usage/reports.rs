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
                            quote a name that holds a space
  --row <name>              one row of its second level in full: a
                            requirement, what is behind it and the
                            actions that close it

  xmip report
  xmip report Regulation --configuration cluster.xmip --node <node> --parameter GDPR
  xmip report Regulation --configuration node.xmip --parameter 'CLOUD Act' --row <name>

A probe reads and changes nothing, so an Observer may run it. It is
audited as quest.probe where this executable's records go, and the
list reads each Quest's last probe back from there. A Report that is
none, not yet available or quick, and a parameter or a row it does
not take, are REFUSED in the runtime's words and exit 1.";
