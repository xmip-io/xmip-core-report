//! What the Reports reading a cluster's file whole share — Resilience,
//! Security and Dependency (ADR-0072, amendment 2026-12-09): the row each
//! gives, and the cluster's file the installation was read from, which a
//! node's own document cannot stand in for.

use crate::finding::Finding;
use crate::quest::Installation;

/// One row: its name, its detail and what was found.
pub type Row = (String, String, Finding);

/// The cluster's file `installation` was read from, for the Report named
/// `report`.
///
/// # Errors
/// Where a node's own document was handed in, saying to open the cluster's
/// file.
pub fn cluster<'i>(installation: &'i dyn Installation, report: &str) -> Result<&'i str, String> {
    installation.cluster().ok_or_else(|| {
        format!(
            "the {report} Report reads a cluster's file whole, and this is node {}'s own \
             configuration: open the cluster's cluster.xmip",
            installation.configuration().service.node_name
        )
    })
}

#[cfg(test)]
mod tests {
    use crate::fixture::{Composed, LOCATIONS};

    #[test]
    fn a_node_s_own_document_is_refused_naming_the_cluster_s_file() {
        let own = Composed::of(LOCATIONS);
        let refused = super::cluster(&own, "Resilience").expect_err("a node's own");
        assert!(refused.contains("cluster.xmip"), "{refused}");
        let cluster = configure::fixture::test_cluster();
        let whole = Composed::cluster(&cluster.text);
        assert_eq!(
            super::cluster(&whole, "Resilience"),
            Ok(cluster.text.as_str())
        );
    }
}
