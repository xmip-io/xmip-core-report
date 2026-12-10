//! Each row of the Firewall & Proxy Report: one crossing a node makes or
//! accepts, tried against the firewall and judged within the proxy
//! settings, the two composed here once, and what it comes to — open or
//! blocked, and by what (ADR-0072, amendment 2026-12-10; the owner,
//! 2026-12-10: *A user, developer, operator just wants to know what is
//! blocked and why. Firewall or Proxy*).

use xfirewall::{Crossing, Declared};
use xproxy::{Judged, Verdict};

use super::tried::{Counted, Tried};

/// What a row comes to, in the order a tally counts them and the rows are
/// set out: what is blocked first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// The firewall shuts it, and its proxy bars its far end.
    Both,
    /// The firewall shuts it: no opening lets it through.
    Firewall,
    /// Its proxy bars its far end.
    Proxy,
    /// Neither shuts it, and it was refused on its way at least once.
    Refused,
    /// Neither shuts it.
    Open,
    /// Neither the firewall nor the proxy settings declare anything of it.
    NotDeclared,
}

impl State {
    /// Each, in the order a tally counts them.
    pub const ALL: [Self; 6] = [
        Self::Both,
        Self::Firewall,
        Self::Proxy,
        Self::Refused,
        Self::Open,
        Self::NotDeclared,
    ];

    /// Its words, as every answer says it.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::Both => "blocked by firewall and proxy",
            Self::Firewall => "blocked by firewall",
            Self::Proxy => "blocked by proxy",
            Self::Refused => "refused",
            Self::Open => "open",
            Self::NotDeclared => "not declared",
        }
    }

    /// What a crossing comes to, `tried` against the firewall where it is
    /// one of the firewall's, judged `verdict` within the proxy settings.
    fn of(tried: Option<&Tried>, verdict: &Verdict) -> Self {
        let walled = tried.is_some_and(|tried| tried.declared == Declared::Closed);
        let barred = matches!(verdict, Verdict::Blocked { .. });
        let refused = tried
            .and_then(|tried| tried.counted)
            .is_some_and(|counted| counted.refused > 0);
        let undeclared = tried.is_none_or(|tried| tried.declared == Declared::NotDeclared)
            && matches!(verdict, Verdict::NotDeclared);
        match (walled, barred) {
            (true, true) => Self::Both,
            (true, false) => Self::Firewall,
            (false, true) => Self::Proxy,
            (false, false) if refused => Self::Refused,
            (false, false) if undeclared => Self::NotDeclared,
            (false, false) => Self::Open,
        }
    }
}

/// One row: a crossing, tried against the firewall where it is one of the
/// firewall's, judged within the proxy settings, and what it comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// What the firewall declares of it and what the nodes attempted across
    /// it; none for a trusted proxy no crossing is accepted through, which
    /// crosses no firewall.
    pub tried: Option<Tried>,
    /// What the proxy settings say of it.
    pub judged: Judged,
    pub state: State,
}

impl Found {
    /// The crossing.
    #[must_use]
    pub const fn crossing(&self) -> &Crossing {
        &self.judged.crossing
    }

    /// What the nodes attempted across it, where it is counted.
    #[must_use]
    pub fn counted(&self) -> Option<Counted> {
        self.tried.as_ref().and_then(|tried| tried.counted)
    }

    /// Its cause, in a few words: what the firewall declares and what the
    /// proxy settings say; inside the cluster, where neither stands
    /// between.
    #[must_use]
    pub fn cause(&self) -> String {
        let verdict = self.judged.verdict.words();
        if self.crossing().inside {
            return verdict.to_string();
        }
        self.tried.as_ref().map_or_else(
            || format!("proxy {verdict}"),
            |tried| format!("firewall {}, proxy {verdict}", tried.declared.words()),
        )
    }
}

/// Each crossing `tried` against the firewall with its judgment of
/// `judged`, which holds one for each, in their order, and then each
/// trusted proxy no crossing is accepted through; set out in the order of
/// their states, each state's to the far ends before those inside the
/// cluster, then as found.
pub(super) fn found(tried: Vec<Tried>, judged: Vec<Judged>) -> Vec<Found> {
    let mut tried = tried.into_iter();
    let mut found: Vec<Found> = judged
        .into_iter()
        .map(|judged| {
            let tried = tried.next();
            let state = State::of(tried.as_ref(), &judged.verdict);
            Found {
                tried,
                judged,
                state,
            }
        })
        .collect();
    found.sort_by_key(|one| (one.state, one.crossing().inside));
    found
}
