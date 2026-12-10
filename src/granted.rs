//! Who holds a role on a node, as a node's configuration says it: read once
//! here for every requirement that asks who may reach what a node keeps
//! (ADR-0009; ADR-0072).
//!
//! PDL's access by need and the access by role every regulation module
//! cites through xmip-core-report-safeguard read the same three lists of
//! `[operate]`: a caller no list names holds no role.

use crate::finding::Behind;
use crate::quest::Installation;

/// Each role list of `[operate]` that names anyone — its observers,
/// operators and developers, in that order — as the setting behind a
/// finding.
#[must_use]
pub fn granted(installation: &dyn Installation) -> Vec<Behind<'_>> {
    installation
        .configuration()
        .operate
        .iter()
        .flat_map(|operate| {
            [
                ("operate.observers", &operate.observers),
                ("operate.operators", &operate.operators),
                ("operate.developers", &operate.developers),
            ]
        })
        .filter(|(_, named)| !named.is_empty())
        .map(|(key, named)| Behind::setting(key, named.join(", ")))
        .collect()
}
