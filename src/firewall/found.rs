//! The Firewall Quest's rows: each crossing the cluster's file declares,
//! open or closed as its firewall says, with what the nodes attempted
//! across it set beside it, and each attempt no crossing of the file is at
//! as a row of its own (ADR-0072, amendment 2026-12-08; the owner,
//! 2026-12-08: *Open and closed, what are Xmip banging*).
//!
//! An attempt is set at the crossing of its node, direction and place —
//! the port, or the path its Location's name folds to — on the open one
//! where several far ends share the place, since what was let through went
//! there, else on the first. A crossing inside the cluster is never
//! counted: the runtime counts at its Locations alone.

use codec::civil::CivilTime;
use configure::firewall::{Crossing, Declared, Direction, Firewall};

use super::UNDECLARED;

/// What a row comes to, in the order a tally counts them and the rows are
/// set out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// Attempted and refused at least once.
    Refused,
    /// Attempted, and no opening names it.
    Undeclared,
    /// Open, and never attempted.
    Unused,
    /// Open, attempted, and never refused.
    Used,
    /// Shut, and never attempted.
    Closed,
    /// No firewall declares it, and never attempted.
    NotDeclared,
    /// Its attempts are not counted: inside the cluster, or no publication
    /// was handed in.
    NotCounted,
}

impl State {
    /// Each, in the order a tally counts them.
    pub const ALL: [Self; 7] = [
        Self::Refused,
        Self::Undeclared,
        Self::Unused,
        Self::Used,
        Self::Closed,
        Self::NotDeclared,
        Self::NotCounted,
    ];

    /// Its words, as every answer says it.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::Refused => "refused",
            Self::Undeclared => "undeclared",
            Self::Unused => "unused",
            Self::Used => "used",
            Self::Closed => "closed",
            Self::NotDeclared => "not declared",
            Self::NotCounted => "not counted",
        }
    }

    /// What a crossing the firewall declares `declared` comes to, attempted
    /// as `counted` says; not counted where nothing was.
    const fn of(declared: Declared, counted: Option<Counted>) -> Self {
        let Some(counted) = counted else {
            return Self::NotCounted;
        };
        if counted.refused > 0 {
            return Self::Refused;
        }
        match (counted.attempts, declared) {
            (0, Declared::Open) => Self::Unused,
            (0, Declared::Closed) => Self::Closed,
            (0, Declared::NotDeclared) => Self::NotDeclared,
            (_, Declared::Open) => Self::Used,
            (_, Declared::Closed | Declared::NotDeclared) => Self::Undeclared,
        }
    }
}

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

/// One row: a crossing, what the firewall declares of it, what was
/// attempted across it, what that comes to, and why in a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The node's name.
    pub node: String,
    pub direction: &'static str,
    pub protocol: String,
    pub place: String,
    pub peer: String,
    pub declared: Declared,
    /// None where its attempts are not counted.
    pub counted: Option<Counted>,
    pub state: State,
    pub says: String,
}

/// Every crossing of `crossings`, declared as `firewall` says, with
/// `attempted` set beside them, and each attempt no crossing is at as a row
/// of its own; in the order of their states, each state's in the order
/// they were found.
pub(super) fn found(
    crossings: &[Crossing],
    firewall: Option<&Firewall>,
    attempted: Option<&[observe::Crossing]>,
) -> Vec<Found> {
    let mut found: Vec<Found> = crossings
        .iter()
        .map(|crossing| declared(crossing, firewall, attempted.is_some()))
        .collect();
    let named = found.len();
    for one in attempted.unwrap_or_default() {
        let Some(direction) = direction(&one.direction) else {
            continue;
        };
        let node = one.node_name();
        let at = |row: &Found| {
            row.counted.is_some()
                && row.node == node
                && row.direction == direction
                && row.place == one.place
        };
        let open = found[..named]
            .iter()
            .position(|row| at(row) && row.declared == Declared::Open);
        let place = open.or_else(|| found[..named].iter().position(at));
        let alike = |row: &Found| at(row) && row.protocol == one.protocol && row.peer == one.peer;
        let index = place
            .or_else(|| found[named..].iter().position(alike).map(|at| named + at))
            .unwrap_or_else(|| {
                found.push(unnamed(node, direction, one));
                found.len() - 1
            });
        if let Some(counted) = found[index].counted.as_mut() {
            counted.add(one);
        }
    }
    for row in &mut found {
        row.state = State::of(row.declared, row.counted);
        if let Some(counted) = row.counted.filter(|counted| counted.attempts > 0) {
            row.says = format!(
                "{}; attempted {} times, {} refused",
                row.says, counted.attempts, counted.refused
            );
        }
    }
    found.sort_by_key(|row| row.state);
    found
}

/// `crossing`, declared as `firewall` says, counted where `counting` and it
/// crosses the firewall.
fn declared(crossing: &Crossing, firewall: Option<&Firewall>, counting: bool) -> Found {
    let (declared, says) = firewall.map_or_else(
        || (Declared::NotDeclared, UNDECLARED.to_string()),
        |firewall| firewall.tried(crossing),
    );
    Found {
        node: crossing.node.clone(),
        direction: crossing.direction.word(),
        protocol: crossing.protocol.clone(),
        place: crossing.place.to_string(),
        peer: crossing.peer.clone(),
        declared,
        counted: (counting && !crossing.inside).then(Counted::default),
        state: State::NotCounted,
        says,
    }
}

/// An attempt of `node`'s no crossing of the cluster's file is at.
fn unnamed(node: &str, direction: &'static str, one: &observe::Crossing) -> Found {
    Found {
        node: node.to_string(),
        direction,
        protocol: one.protocol.clone(),
        place: one.place.clone(),
        peer: one.peer.clone(),
        declared: Declared::NotDeclared,
        counted: Some(Counted::default()),
        state: State::NotCounted,
        says: "attempted, and no crossing the cluster's file declares is at this place".to_string(),
    }
}

/// A direction's word as the record says it, where it is one of the two.
fn direction(word: &str) -> Option<&'static str> {
    [Direction::Inbound, Direction::Outbound]
        .into_iter()
        .map(Direction::word)
        .find(|one| *one == word)
}
