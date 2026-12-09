//! The refusals of a name this crate words, each a value with its words:
//! the list of Reports, the regulations a Quest is given and the rows of an
//! opened Report refuse a name alike, written here once.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// A name refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal<'r> {
    /// No `what` is named `name`; `names` are, in their order.
    NoneNamed {
        what: &'r str,
        name: &'r str,
        names: Vec<&'r str>,
    },
    /// A `what` named `name` is already held.
    AlreadyHeld { what: &'r str, name: &'r str },
}

impl Display for Refusal<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoneNamed { what, name, names } => {
                write!(f, "no {what} is named '{name}'; there are: ")?;
                listed(f, names)
            }
            Self::AlreadyHeld { what, name } => {
                write!(f, "a {what} named '{name}' is already held")
            }
        }
    }
}

impl Error for Refusal<'_> {}

/// `names` one after the other, a comma between each two: how a refusal
/// names those there are.
///
/// # Errors
/// Where `f` refuses what is written.
pub(crate) fn listed(f: &mut Formatter<'_>, names: &[&str]) -> fmt::Result {
    for (at, name) in names.iter().enumerate() {
        if at > 0 {
            f.write_str(", ")?;
        }
        f.write_str(name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_refusal_names_what_it_refuses() {
        let none = Refusal::NoneNamed {
            what: "thing",
            name: "third",
            names: vec!["first", "second"],
        };
        assert_eq!(
            none.to_string(),
            "no thing is named 'third'; there are: first, second"
        );
        let held = Refusal::AlreadyHeld {
            what: "Report",
            name: "Audit",
        };
        assert_eq!(held.to_string(), "a Report named 'Audit' is already held");
    }
}
