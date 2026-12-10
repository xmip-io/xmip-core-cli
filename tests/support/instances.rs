//! What the tests of `xmip instances` read: the test cluster's first node
//! publishing a Work Process's Instances and a Receive Location's, and the
//! URIs and rows the list names them by (ADR-0066, amendment 2026-12-09).

use configure::fixture::{TestCluster, test_cluster};

use crate::noun_support::Published;

/// The test cluster's first node runs `Order in parts`: one Instance
/// waiting for the rest of its order, started by a Message received at
/// `OrdersIn` on the same node, and one failed by a Message that waits in
/// its queue; and the Receive Location `OrdersIn`, whose one Instance is
/// that Message.
pub(crate) fn published() -> (TestCluster, Published) {
    let cluster = test_cluster();
    let text = format!(
        "node = \"{}\"\n\
         [[work_process_instances]]\n\
         node = \"{node}\"\n\
         work_process = \"Order in parts\"\n\
         failed_count = 1\n\
         [[work_process_instances.instances]]\n\
         instance = \"i-1\"\n\
         state = \"waiting\"\n\
         waits_for = \"message or time\"\n\
         until_unix_nanos = 1789128000000000000\n\
         correlations = [[\"Order\", \"A-1001\"]]\n\
         values = [[\"Ordered\", \"3\"], [\"Delivered\", \"1\"]]\n\
         updated_unix_nanos = 5\n\
         started_unix_nanos = 1789127000000000000\n\
         [[work_process_instances.instances.history]]\n\
         at_unix_nanos = 1789127000000000000\n\
         what = \"started\"\n\
         message = \"m-1\"\n\
         journey = \"j-0\"\n\
         [[work_process_instances.instances.path]]\n\
         step = \"received\"\n\
         node = \"{node}\"\n\
         definition = \"OrdersIn\"\n\
         port = \"Orders\"\n\
         message = \"m-1\"\n\
         at_unix_nanos = 1789126990000000000\n\
         [[work_process_instances.instances.path]]\n\
         step = \"work-processed\"\n\
         node = \"{node}\"\n\
         definition = \"Order in parts\"\n\
         message = \"m-1\"\n\
         journey = \"j-0\"\n\
         at_unix_nanos = 1789127000000000000\n\
         [[work_process_instances.instances]]\n\
         instance = \"i-2\"\n\
         state = \"failed\"\n\
         code = \"offline\"\n\
         reason = \"the unit cannot reach its stock\"\n\
         failed_by = \"j-1\"\n\
         updated_unix_nanos = 4\n\
         started_unix_nanos = 1789127500000000000\n\
         stopped_unix_nanos = 1789127600000000000\n\
         [[work_process_instances.failed]]\n\
         journey = \"j-1\"\n\
         sequence = 7\n\
         reason = \"Order in parts threw offline: the unit cannot reach its stock\"\n\
         [[work_process_instances]]\n\
         node = \"{node}\"\n\
         kind = \"receive-location\"\n\
         work_process = \"OrdersIn\"\n\
         port = \"Orders\"\n\
         [[work_process_instances.instances]]\n\
         instance = \"m-1\"\n\
         state = \"completed\"\n\
         started_unix_nanos = 1789126990000000000\n\
         stopped_unix_nanos = 1789126990000000000\n\
         [[work_process_instances.instances.path]]\n\
         step = \"received\"\n\
         node = \"{node}\"\n\
         definition = \"OrdersIn\"\n\
         port = \"Orders\"\n\
         message = \"m-1\"\n\
         at_unix_nanos = 1789126990000000000\n",
        cluster.scope(),
        node = cluster.node_scope(0),
    );
    let published = Published::new("instances", &cluster.name, &text);
    (cluster, published)
}

/// The URI of `Order in parts` on the test cluster's first node.
pub(crate) fn order_in_parts() -> String {
    format!(
        "{}/WorkProcess/Order%20in%20parts",
        test_cluster().node_scope(0)
    )
}

/// The URI of the Receive Location `OrdersIn`, of its Receive Port
/// `Orders`, on the test cluster's first node.
pub(crate) fn orders_in() -> String {
    format!(
        "{}/ReceivePort/Orders/ReceiveLocation/OrdersIn",
        test_cluster().node_scope(0)
    )
}

/// The places of the rows the Instances `ids` of `Order in parts` begin,
/// each with its URI, in the list written.
#[expect(
    clippy::panic,
    reason = "a list without a row the test wrote fails the test, with the list"
)]
pub(crate) fn rows(text: &str, ids: &[&str]) -> Vec<usize> {
    let process = order_in_parts();
    ids.iter()
        .map(|id| {
            text.lines()
                .position(|row| row.starts_with(&format!("{process}/Instance/{id} ")))
                .unwrap_or_else(|| panic!("no row of {id}: {text}"))
        })
        .collect()
}

/// The name of the test cluster's first node, as a path shows it.
pub(crate) fn first_node(cluster: &TestCluster) -> String {
    cluster.node(0).name.clone()
}

/// The row the Instance `id` heads.
pub(crate) fn row<'a>(text: &'a str, id: &str) -> &'a str {
    text.lines().nth(rows(text, &[id])[0]).unwrap_or_default()
}
