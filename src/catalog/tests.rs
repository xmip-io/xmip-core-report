use abi::operate::audit;

use crate::catalog::{Data, Kind, Listed, Report, Reports};
use crate::fixture::{Sample, reports};
use crate::regulation::{Regulation, RegulationReport, Requirement};

/// A Report a module adds, holding what the test gives it.
struct Added {
    name: &'static str,
    data: Data<'static>,
}

impl Report for Added {
    fn name(&self) -> &'static str {
        self.name
    }

    fn covers(&self) -> &'static str {
        "What a module reports."
    }

    fn data(&self) -> Data<'_> {
        self.data
    }
}

fn names(reports: &Reports) -> Vec<&str> {
    reports.iter().map(Report::name).collect()
}

#[test]
fn the_kind_follows_from_what_a_report_holds() {
    let quest = Added {
        name: "Probed elsewhere",
        data: Data::Quest(None),
    };
    assert_eq!(quest.data().kind(), Kind::Quest);
    assert!(!quest.data().available());
    let existing = Added {
        name: "Kept elsewhere",
        data: Data::Existing(Some(audit::AUDIT_READ_ENTRYPOINT)),
    };
    assert_eq!(existing.data().kind(), Kind::ExistingData);
    assert!(existing.data().available());
    assert!(!Data::Existing(None).available());
    assert!(
        existing.data().opened().is_none(),
        "its own reader opens it"
    );
    let regulation = RegulationReport::default();
    let read = Data::Read(&regulation);
    assert_eq!(read.kind(), Kind::ExistingData);
    assert!(
        read.available() && read.opened().is_some(),
        "section 25 reads it"
    );
    assert!(Data::Quest(None).opened().is_none());
    assert_eq!(
        (Kind::ExistingData.done(), Kind::Quest.done()),
        ("read", "probed")
    );
    assert_eq!(Kind::Quest.word(), "quest");
    assert_eq!(Kind::ExistingData.name(), "Report");
    assert_eq!(Kind::Quest.name(), "Probing report");
}

#[test]
fn an_entry_a_list_declares_is_a_report_by_its_name_alone() {
    // A list above the Reports declares one a reader of its own presents,
    // or one not built yet, without a type of its own (ADR-0072, amendment
    // 2026-12-09).
    let listed = Listed {
        name: "Kept elsewhere",
        covers: "What another reader presents.",
        data: Data::Existing(Some(audit::AUDIT_READ_ENTRYPOINT)),
    };
    assert_eq!(
        (listed.name(), listed.covers()),
        ("Kept elsewhere", "What another reader presents.")
    );
    assert!(
        matches!(listed.data(), Data::Existing(Some(read)) if read == audit::AUDIT_READ_ENTRYPOINT)
    );
    let held = Reports::default().with(Box::new(listed)).expect("held");
    assert_eq!(names(&held), ["Kept elsewhere"]);
}

#[test]
fn a_module_adds_a_report_after_those_held_and_a_second_of_one_name_is_refused() {
    let added = reports()
        .with(Box::new(Added {
            name: "A module's own",
            data: Data::Quest(None),
        }))
        .expect("added");
    assert_eq!(names(&added).last(), Some(&"A module's own"));
    let refused = added
        .with(Box::new(Added {
            name: "Audit",
            data: Data::Existing(None),
        }))
        .err()
        .expect("refused");
    assert!(refused.contains("'Audit'"), "{refused}");
    let mut held = Reports::default();
    held.hold(Box::new(Added {
        name: "One",
        data: Data::Existing(None),
    }))
    .expect("held");
    assert!(
        held.hold(Box::new(Added {
            name: "One",
            data: Data::Quest(None),
        }))
        .is_err()
    );
    assert_eq!(names(&held), ["One"], "nothing added by a refusal");
}

/// A regulation a module of its own adds, asking nothing.
struct Regulated;

impl Regulation for Regulated {
    fn name(&self) -> &'static str {
        "Regulated"
    }

    fn title(&self) -> &'static str {
        "A regulation in a module of its own"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        &[]
    }
}

/// The choices the Regulation Report's parameter takes in `reports`.
fn choices(reports: &Reports) -> Vec<String> {
    let Some(Data::Quest(Some(probe))) = reports.named("Regulation").map(Report::data) else {
        panic!("the Regulation Report probes");
    };
    let (_, choices) = probe.parameter().expect("a parameter");
    choices.into_iter().map(str::to_string).collect()
}

#[test]
fn a_regulation_a_module_adds_is_the_regulation_reports_last_choice_once() {
    let mut listed = reports();
    listed.regulate(Box::new(Sample)).expect("taken");
    listed.regulate(Box::new(Regulated)).expect("taken");
    let taken = choices(&listed);
    assert_eq!(taken, ["Sample", "Regulated"]);
    let refused = listed
        .regulate(Box::new(Regulated))
        .expect_err("one name once");
    assert!(refused.contains("'Regulated'"), "{refused}");
    assert_eq!(choices(&listed).len(), taken.len(), "nothing added");
    let none = Reports::default()
        .regulate(Box::new(Regulated))
        .expect_err("no Regulation Report");
    assert!(none.contains("no Regulation Report"), "{none}");
}
