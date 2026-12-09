//! The four exposure requirements: where what Xmip keeps could be reached
//! through someone who holds it (ADR-0072, amendment 2026-12-08).
//!
//! The CLOUD Act reaches what a provider under United States jurisdiction
//! holds, wherever it is stored; the e-Evidence Regulation lets a judicial
//! authority of a member state order a service provider offering services
//! in the Union to produce or preserve it, wherever it is stored; the Data
//! Act's Article 32 has a provider of data processing services prevent a
//! third country's governmental access to non-personal data held in the
//! Union. Each asks the same four things of an installation: where its data
//! is kept, who holds the keys, where its Messages are sent, and whether it
//! sends anything unasked. The probes are written here once; each of the
//! three regulations gives them its own citations.
//!
//! What they find is exposure, never a verdict: whether an installation
//! meets any of the three is its owner's legal judgment (clause 8).

use crate::finding::{Action, Behind, Finding};
use crate::kept::Kept;
use crate::quest::{self, Installation};
use crate::regulation::Requirement;

/// Which of the four an [`Exposure`] asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Where what Xmip keeps is kept.
    Kept,
    /// Who holds the keys to what it keeps.
    Keys,
    /// Where its Messages are sent.
    Sent,
    /// Whether it sends anything its configuration does not ask for.
    Unasked,
}

/// One exposure requirement, with the citation its regulation gives it.
#[derive(Clone, Copy, Debug)]
pub struct Exposure {
    /// Which of the four it asks.
    pub reach: Reach,
    /// Where the regulation says it.
    pub citation: &'static str,
}

impl Requirement for Exposure {
    fn name(&self) -> &'static str {
        match self.reach {
            Reach::Kept => "Where what Xmip keeps is kept",
            Reach::Keys => "Who holds the keys",
            Reach::Sent => "Where Messages are sent",
            Reach::Unasked => "Nothing sent unasked",
        }
    }

    fn citation(&self) -> &'static str {
        self.citation
    }

    fn probe<'a>(&'a self, installation: &'a dyn Installation) -> Finding<'a> {
        match self.reach {
            Reach::Kept => kept(installation),
            Reach::Keys => keys(installation),
            Reach::Sent => sent(installation),
            Reach::Unasked => unasked(),
        }
    }
}

/// Evidence where every data domain is on Xmip Storage nodes the
/// installation runs; a gap closed outside Xmip where one is on a database
/// server someone else runs.
fn kept(installation: &dyn Installation) -> Finding<'_> {
    let kept = Kept::of(installation);
    if !kept.servers.is_empty() {
        return Finding::gap(
            "A database is kept on a database server someone else runs: under which \
             jurisdiction that party is, and so who may order it to produce or disclose what \
             it keeps, is that party's to say, and Xmip holds no evidence of it.",
            kept.servers,
            vec![Action::outside(
                "Ask whoever runs the database server under which jurisdiction it and its \
                 owner are, or keep the domain on Xmip Storage nodes the installation runs.",
            )],
        );
    }
    let domains: Vec<&str> = kept.sealed.iter().chain(&kept.listed).copied().collect();
    let behind = if kept.lists_nodes() {
        vec![kept.nodes]
    } else {
        Vec::new()
    };
    Finding::evidence(
        format!(
            "The {} databases are kept on Xmip Storage nodes the installation runs, this \
             node's own or those it lists, and on no one else's server. Who hosts the machines \
             those nodes run on is the installation's choice, which a node's configuration \
             does not say.",
            domains.join(", ")
        ),
        behind,
    )
}

/// Evidence where every record this node keeps is sealed by Xmip under a
/// key its key store wraps; a gap closed outside Xmip where a database
/// server someone else runs keeps a domain; not applicable where the
/// Storage nodes it lists keep everything.
fn keys(installation: &dyn Installation) -> Finding<'_> {
    let kept = Kept::of(installation);
    if !kept.servers.is_empty() {
        return Finding::gap(
            "A database is kept on a database server someone else runs, and Xmip does not seal \
             its records: whoever runs the server holds them readable, unless the server's own \
             encryption keeps its keys apart from it.",
            kept.servers,
            vec![Action::outside(
                "Encrypt the database server's data under keys the installation holds and \
                 whoever runs the server does not, or keep the domain on Xmip Storage nodes, \
                 where Xmip seals every record.",
            )],
        );
    }
    if kept.sealed.is_empty() {
        return Finding::not_applicable(
            "This node keeps no records: the Storage nodes it lists keep them, each probed on \
             its own.",
            vec![kept.nodes],
        );
    }
    Finding::evidence(
        format!(
            "Every record of the {} databases is sealed with authenticated encryption before its \
             engine sees it, under a data key the key store wraps on this node (ADR-0063): \
             whoever holds the stored records without the node's key store holds what it \
             cannot read. Whoever hosts the node's machine holds both.",
            kept.sealed.join(", ")
        ),
        vec![Behind::setting(
            "store.key_store",
            installation.configuration().store.key_store(),
        )],
    )
}

/// A gap per Send Location, whose destination's jurisdiction a node's
/// configuration does not say; not applicable with none.
fn sent(installation: &dyn Installation) -> Finding<'_> {
    let sends = Behind::located(quest::sends(installation.configuration()));
    if sends.is_empty() {
        return Finding::not_applicable(
            "The node has no Send Location: it sends no Message.",
            sends,
        );
    }
    Finding::gap(
        "Each Send Location sends to a destination someone runs, and under which jurisdiction \
         that is a node's configuration does not say. Xmip never reads it from an address or a \
         name.",
        sends,
        vec![Action::outside(
            "Record, for each Send Location, who runs its destination and under which \
             jurisdiction, from the agreement with that Party.",
        )],
    )
}

/// Evidence, always: a running node talks only to the far ends its
/// Locations are configured with (ADR-0045).
fn unasked() -> Finding<'static> {
    Finding::evidence(
        "Xmip sends nothing its configuration does not ask for. A running node talks only to \
         the far ends its Receive and Send Locations are configured with: it calls no license \
         server, resolves no public name, reports nothing home and fetches no module or update \
         by itself (ADR-0045, clause 1 and its amendments of 2026-09-26 and 2026-10-22).",
        vec![Behind::Record("ADR-0045")],
    )
}

#[cfg(test)]
mod tests;
