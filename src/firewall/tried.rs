//! The firewall's part of each row: every crossing the cluster's file
//! declares, open, closed or not declared as its firewall says, with what
//! the nodes attempted across it set beside it, and each attempt no
//! crossing of the file is at as a crossing of its own (ADR-0072,
//! amendment 2026-12-08; the owner, 2026-12-08: *Open and closed, what are
//! Xmip banging*).
//!
//! An attempt is set at the crossing of its node, direction and place —
//! the port, or the path its Location's name folds to — on the open one
//! where several far ends share the place, since what was let through went
//! there, else on the first. A crossing inside the cluster is never
//! counted: the runtime counts at its Locations alone.

use codec::civil::CivilTime;
use xfirewall::{Crossing, Declared, Direction, Firewall, Place};

use super::NO_FIREWALL;

/// What the nodes attempted across one crossing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub attempts: u64,
    pub refused: u64,
    /// The last attempt, in unix nanoseconds; 0 where none was.
    pub last_unix_nanos: u64,
}

impl Counted {
    /// `one`'s attempts added.
    fn add(&mut self, one: &observe::Crossing) {
        self.attempts += one.attempts;
        self.refused += one.refused;
        self.last_unix_nanos = self.last_unix_nanos.max(one.last_unix_nanos);
    }

    /// When it was last attempted, as RFC 3339 in UTC; none where never.
    #[must_use]
    pub fn last(&self) -> Option<String> {
        (self.last_unix_nanos > 0)
            .then(|| CivilTime::from_unix_nanos(i128::from(self.last_unix_nanos)).rfc3339())
    }
}

/// One crossing tried against the firewall: what the firewall declares of
/// it, why in a sentence, and what the nodes attempted across it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tried {
    pub crossing: Crossing,
    pub declared: Declared,
    /// None where its attempts are not counted: inside the cluster, or no
    /// publication was handed in.
    pub counted: Option<Counted>,
    pub says: String,
}

/// Every crossing of `crossings`, declared as `firewall` says, with
/// `attempted` set beside them, in their order; then each attempt no
/// crossing is at, as a crossing of its own.
pub(super) fn tried(
    crossings: &[Crossing],
    firewall: Option<&Firewall>,
    attempted: Option<&[observe::Crossing]>,
) -> Vec<Tried> {
    let mut tried: Vec<Tried> = crossings
        .iter()
        .map(|crossing| declared(crossing, firewall, attempted.is_some()))
        .collect();
    let named = tried.len();
    for one in attempted.unwrap_or_default() {
        let Some(direction) = direction(&one.direction) else {
            continue;
        };
        let node = one.node_name();
        let at = |row: &Tried| {
            row.counted.is_some()
                && row.crossing.node == node
                && row.crossing.direction == direction
                && at_place(&row.crossing.place, &one.place)
        };
        let open = tried[..named]
            .iter()
            .position(|row| at(row) && row.declared == Declared::Open);
        let place = open.or_else(|| tried[..named].iter().position(at));
        let alike = |row: &Tried| {
            at(row) && row.crossing.protocol == one.protocol && row.crossing.peer == one.peer
        };
        let index = place
            .or_else(|| tried[named..].iter().position(alike).map(|at| named + at))
            .unwrap_or_else(|| {
                tried.push(unnamed(node, direction, one));
                tried.len() - 1
            });
        if let Some(counted) = tried[index].counted.as_mut() {
            counted.add(one);
        }
    }
    for row in &mut tried {
        if let Some(counted) = row.counted.filter(|counted| counted.attempts > 0) {
            row.says = format!(
                "{}; attempted {} times, {} refused",
                row.says, counted.attempts, counted.refused
            );
        }
    }
    tried
}

/// `crossing`, declared as `firewall` says, counted where `counting` and it
/// crosses the firewall.
fn declared(crossing: &Crossing, firewall: Option<&Firewall>, counting: bool) -> Tried {
    let (declared, says) = firewall.map_or_else(
        || (Declared::NotDeclared, NO_FIREWALL.to_string()),
        |firewall| firewall.tried(crossing),
    );
    Tried {
        crossing: crossing.clone(),
        declared,
        counted: (counting && !crossing.inside).then(Counted::default),
        says,
    }
}

/// An attempt of `node`'s no crossing of the cluster's file is at.
fn unnamed(node: &str, direction: Direction, one: &observe::Crossing) -> Tried {
    let place = one
        .place
        .parse()
        .map_or_else(|_| Place::Path(one.place.clone()), Place::Port);
    Tried {
        crossing: Crossing {
            node: node.to_string(),
            direction,
            protocol: one.protocol.clone(),
            place,
            peer: one.peer.clone(),
            inside: false,
        },
        declared: Declared::NotDeclared,
        counted: Some(Counted::default()),
        says: "attempted, and no crossing the cluster's file declares is at this place".to_string(),
    }
}

/// Whether `place` is the one a record says as `word`: the path, or the
/// port written in digits.
fn at_place(place: &Place, word: &str) -> bool {
    match place {
        Place::Path(path) => path == word,
        Place::Port(port) => word.parse::<u16>().is_ok_and(|said| said == *port),
    }
}

/// A direction's word as the record says it, where it is one of the two.
fn direction(word: &str) -> Option<Direction> {
    [Direction::Inbound, Direction::Outbound]
        .into_iter()
        .find(|one| one.word() == word)
}
