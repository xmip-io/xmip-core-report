//! How a clause another crate words — `the Send Port 'To A'` — opens a
//! sentence a Report says, written once for every Report.

/// `clause` opening a sentence: its first letter in capitals.
#[must_use]
pub fn opening(clause: &str) -> String {
    let mut letters = clause.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_clause_opens_a_sentence_with_a_capital() {
        assert_eq!(
            super::opening("the Send Port 'to a'"),
            "The Send Port 'to a'"
        );
        assert_eq!(super::opening(""), "");
    }
}
