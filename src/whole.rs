//! What the Reports reading a cluster's file whole share — Resilience,
//! Security and Dependency (ADR-0072, amendment 2026-12-09): each is a
//! [`Whole`], listed as a Quest probes it and opened as every opened Report
//! answers, a [`Sheet`] of findings, on the cluster's file the installation
//! was read from, which a node's own document cannot stand in for.

use serde_json::Value;

use crate::catalog::{Data, Probe, Report};
use crate::finding::State;
use crate::quest::Installation;
use crate::sheet::{Line, Sheet};

/// A Report reading a cluster's file whole: what it is listed by, the
/// words its rows go by, and how it reads the file.
#[derive(Clone, Copy)]
pub struct Whole {
    /// The name it is listed and opened by.
    pub name: &'static str,
    /// What it covers, in a sentence.
    pub covers: &'static str,
    /// What one row is called.
    pub row: &'static str,
    /// What a row's detail is called.
    pub detail: &'static str,
    /// Its levels, the first first.
    pub levels: &'static [&'static str],
    /// What it opened, said, for the cluster named.
    pub titled: fn(&str) -> String,
    /// Its rows: the cluster's file read whole, with the installation it
    /// was read for.
    pub lines: fn(&str, &dyn Installation) -> Result<Vec<Line>, String>,
}

impl Report for Whole {
    fn name(&self) -> &str {
        self.name
    }

    fn covers(&self) -> &str {
        self.covers
    }

    fn data(&self) -> Data<'_> {
        Data::Quest(Some(self))
    }
}

impl Probe for Whole {
    fn parameter(&self) -> Option<(&str, Vec<&str>)> {
        None
    }

    fn row(&self) -> &str {
        self.row
    }

    fn levels(&self) -> &[&str] {
        self.levels
    }

    fn open(
        &self,
        installation: &dyn Installation,
        _parameter: Option<&str>,
        row: Option<&str>,
    ) -> Result<Value, String> {
        let cluster = cluster(installation, self.name)?;
        Sheet {
            title: (self.titled)(&installation.configuration().service.cluster_name),
            row: self.row,
            detail: self.detail,
            states: &State::WORDS,
            lines: (self.lines)(cluster, installation)?,
        }
        .answered(row)
    }
}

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
