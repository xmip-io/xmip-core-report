use serde_json::json;
use xcore::XmipStreamId;
use xcore::settings::Applies;

use crate::finding::{Action, Behind, Finding};
use crate::sheet::{Line, Sheet};

/// A sheet of two rows in states of its own, one of three states empty.
fn sheet() -> Sheet<'static> {
    Sheet {
        title: "What a module keeps".into(),
        row: "thing",
        detail: "ends",
        states: &["ended", "ending", "kept"],
        lines: vec![
            Line {
                name: "first".into(),
                detail: "2027-01-01".into(),
                state: "kept",
                says: "Kept until the new year.".into(),
                behind: vec![
                    Behind::location(Applies::Receive, "in"),
                    Behind::Stream(XmipStreamId::new(1)),
                    Behind::Record("ADR-0045"),
                ],
                actions: Vec::new(),
            },
            Line {
                name: "second".into(),
                detail: "2026-12-10".into(),
                state: "ending",
                says: "Ends tomorrow.".into(),
                behind: vec![Behind::setting("thing.second", "here")],
                actions: vec![
                    Action::configure("thing.second", "Renew it."),
                    Action::outside("Ask its owner."),
                ],
            },
        ],
    }
}

#[test]
fn every_state_is_tallied_in_the_reports_order_an_empty_one_too() {
    let answer = sheet().answered(None).expect("answered");
    assert_eq!(answer["title"], "What a module keeps");
    assert_eq!(answer["detail"], "ends", "what a row's detail is called");
    assert_eq!(
        answer["tally"],
        json!([
            { "state": "ended", "count": 0 },
            { "state": "ending", "count": 1 },
            { "state": "kept", "count": 1 },
        ])
    );
    assert_eq!(
        answer["rows"],
        json!([
            { "name": "first", "detail": "2027-01-01", "state": "kept" },
            { "name": "second", "detail": "2026-12-10", "state": "ending" },
        ])
    );
    assert!(answer.get("full").is_none());
    assert!(
        answer.get("row").is_none(),
        "what a row is called is the entry's, answered once by the open"
    );
}

#[test]
fn one_row_in_full_says_what_is_behind_it_and_what_closes_it_by_kind() {
    let first = sheet().answered(Some("first")).expect("answered");
    assert_eq!(
        first["full"]["behind"],
        json!([
            { "kind": "location", "side": "receive", "name": "in" },
            { "kind": "stream", "stream": XmipStreamId::new(1).to_string() },
            { "kind": "record", "record": "ADR-0045" },
        ])
    );
    assert_eq!(first["full"]["actions"], json!([]));
    let second = sheet().answered(Some("second")).expect("answered");
    assert_eq!(
        second["full"],
        json!({
            "name": "second", "detail": "2026-12-10", "state": "ending",
            "says": "Ends tomorrow.",
            "behind": [{ "kind": "setting", "key": "thing.second", "value": "here" }],
            "actions": [
                { "kind": "configure", "setting": "thing.second", "says": "Renew it." },
                { "kind": "outside", "says": "Ask its owner." },
            ],
        })
    );
    assert_eq!(second["rows"], first["rows"], "the levels above it too");
}

#[test]
fn a_row_that_is_none_is_refused_naming_those_there_are() {
    let refused = sheet().answered(Some("third")).expect_err("none");
    assert_eq!(
        refused,
        "no thing is named 'third'; there are: first, second"
    );
}

#[test]
fn a_finding_becomes_a_row_in_its_states_words() {
    let finding = Finding::gap(
        "Missing.",
        vec![Behind::setting("k", "v")],
        vec![Action::outside("Fix it.")],
    );
    let line = Line::found("one", "Article 1", finding.clone());
    assert_eq!(
        (line.state, &*line.says, &*line.detail),
        ("gap", "Missing.", "Article 1")
    );
    assert_eq!(line.behind, finding.behind());
    assert_eq!(line.actions, finding.actions());
}
