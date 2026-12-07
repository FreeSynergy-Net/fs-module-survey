//! The five makers and the design check.

use fs_interfaces::module::Value;
use fs_interfaces::object::{Answer as Said, ConditionSpec, Router};
use fs_module_survey::condition::{check_design, facts, standard};
use fs_module_survey::kind::{self, Answer, Choice, Limits, Mark, Question};
use fs_types::Utc;

fn spec(kind: &str, args: &[(&str, &str)]) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = kind.into();
    s.args = args.iter().map(|(k, v)| Value::new(k, v)).collect();
    s
}

async fn ask(stored: &ConditionSpec, sheet: &[(&str, &Answer)]) -> Said {
    let makers = standard();
    let bound = stored.about(&facts(sheet)).unwrap();
    let made = makers
        .get(&bound.kind)
        .unwrap()
        .make(&bound, &makers)
        .unwrap();
    made.fulfilled(&Router::new(), Utc::from_millis(0)).await
}

#[test]
fn five_makers() {
    assert_eq!(standard().len(), 5);
}

#[tokio::test]
async fn the_leaves_answer_from_the_facts() {
    let pick = Answer(vec![Mark::new(Some("a"), None, None)]);
    let five = Answer(vec![Mark::new(None, Some(5), None)]);
    let none = Answer::default();
    let sheet = [("p", &pick), ("n", &five), ("e", &none)];
    let cases = [
        (spec("answer.answered", &[("question", "p")]), Said::Yes),
        (spec("answer.answered", &[("question", "e")]), Said::No),
        (
            spec("answer.answered", &[("question", "later")]),
            Said::Open,
        ),
        (
            spec("answer.equals", &[("question", "p"), ("value", "a")]),
            Said::Yes,
        ),
        (
            spec("answer.includes", &[("question", "p"), ("value", "b")]),
            Said::No,
        ),
        (
            spec("answer.at-least", &[("question", "n"), ("value", "5")]),
            Said::Yes,
        ),
        (
            spec("answer.at-most", &[("question", "n"), ("value", "4")]),
            Said::No,
        ),
        (
            spec("answer.equals", &[("question", "n"), ("value", "5")]),
            Said::Yes,
        ),
        (
            spec("answer.equals", &[("question", "n"), ("value", "4")]),
            Said::No,
        ),
    ];
    for (stored, expected) in cases {
        assert_eq!(ask(&stored, &sheet).await, expected, "{stored:?}");
    }
}

#[test]
fn a_maker_refuses_what_it_does_not_know() {
    let makers = standard();
    for bad in [
        spec("answer.answered", &[("question", "p"), ("value", "a")]),
        spec("answer.equals", &[("question", "p")]),
        spec("answer.at-least", &[("question", "p"), ("value", "x")]),
    ] {
        assert!(makers.get(&bad.kind).unwrap().make(&bad, &makers).is_err());
    }
}

#[test]
fn only_earlier_questions_and_numbers_only_where_there_is_one() {
    let q = |id: &str, kind: &str| Question {
        id: id.into(),
        kind: kind.into(),
        title: "?".into(),
        options: Vec::new(),
        limits: Limits {
            min: Some(1),
            max: Some(5),
        },
        required: false,
    };
    let mut choice = q("c", "single-choice");
    choice.options = vec![Choice {
        id: "a".into(),
        label: "A".into(),
    }];
    let earlier = [q("s", "scale"), q("n", "number"), q("t", "text"), choice];
    let kinds = kind::standard();
    let at_least = |id| spec("answer.at-least", &[("question", id), ("value", "2")]);
    assert!(check_design(&at_least("s"), &earlier, &kinds).is_ok());
    assert!(check_design(&at_least("n"), &earlier, &kinds).is_ok());
    assert!(check_design(&at_least("t"), &earlier, &kinds).is_err());
    assert!(check_design(&at_least("c"), &earlier, &kinds).is_err());
    assert!(check_design(&at_least("later"), &earlier, &kinds).is_err());
    let other = spec("answer.equals", &[("question", "c"), ("value", "z")]);
    assert!(check_design(&other, &earlier, &kinds).is_err());
}
