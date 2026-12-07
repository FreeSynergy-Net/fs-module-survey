//! The kinds of question: the registry, wrong mark parts, bounds, totals, ballots.

use fs_module_survey::condition::wire;
use fs_module_survey::kind::{Answer, Choice, Limits, Mark, Question, standard};

const KINDS: [&str; 8] = [
    "date",
    "multiple-choice",
    "number",
    "option-scores",
    "ranking",
    "scale",
    "single-choice",
    "text",
];

fn question(kind: &str) -> Question {
    let choice = |id: &str| Choice {
        id: id.into(),
        label: id.to_uppercase(),
    };
    let options = [
        "single-choice",
        "multiple-choice",
        "ranking",
        "option-scores",
    ];
    Question {
        id: "q".into(),
        kind: kind.into(),
        title: "?".into(),
        options: if options.contains(&kind) {
            vec![choice("a"), choice("b")]
        } else {
            Vec::new()
        },
        limits: Limits {
            min: Some(0),
            max: Some(10),
        },
        required: false,
    }
}

fn one(option: Option<&str>, weight: Option<i32>, text: Option<&str>) -> Answer {
    Answer(vec![Mark::new(option, weight, text)])
}

#[test]
fn eight_kinds() {
    assert_eq!(standard().keys().collect::<Vec<_>>(), KINDS);
}

#[test]
fn every_kind_takes_its_parts_and_refuses_the_others() {
    let good = [
        ("single-choice", one(Some("a"), None, None)),
        ("multiple-choice", one(Some("a"), None, None)),
        ("ranking", one(Some("a"), None, None)),
        ("option-scores", one(Some("a"), Some(3), None)),
        ("scale", one(None, Some(3), None)),
        ("text", one(None, None, Some("yes"))),
        ("number", one(None, None, Some("3"))),
        ("date", one(None, None, Some("2026-12-07"))),
    ];
    let kinds = standard();
    for (key, answer) in good {
        let (kind, q) = (kinds.get(key).unwrap(), question(key));
        kind.check_design(&q).unwrap();
        kind.check_answer(&q, &answer).unwrap();
        assert_eq!(
            kind.check_answer(&q, &Answer::default()),
            Ok(Answer::default())
        );
        let mut wrong = answer.clone();
        if wrong.0[0].text.is_none() {
            wrong.0[0] = Mark::new(wrong.0[0].option.as_deref(), wrong.0[0].weight, Some("x"));
        } else {
            wrong.0[0] = Mark::new(None, Some(1), wrong.0[0].text.as_deref());
        }
        assert!(kind.check_answer(&q, &wrong).is_err(), "{key}");
    }
}

#[test]
fn bounds_options_and_values_are_checked() {
    let kinds = standard();
    let refused = [
        ("scale", one(None, Some(11), None)),
        ("option-scores", one(Some("a"), Some(-1), None)),
        ("number", one(None, None, Some("11"))),
        ("date", one(None, None, Some("2026-02-30"))),
        ("single-choice", one(Some("z"), None, None)),
    ];
    for (key, answer) in refused {
        let said = kinds
            .get(key)
            .unwrap()
            .check_answer(&question(key), &answer);
        assert!(said.is_err(), "{key}");
    }
    let twice = Answer(vec![Mark::new(Some("a"), None, None); 2]);
    let ranking = kinds.get("ranking").unwrap();
    assert!(ranking.check_answer(&question("ranking"), &twice).is_err());
}

#[test]
fn hidden_totals_hold_only_the_number() {
    let kinds = standard();
    for key in KINDS {
        let answers = [one(Some("a"), Some(1), Some("1"))];
        let s = kinds
            .get(key)
            .unwrap()
            .summarize(&question(key), &answers, false);
        assert!(s.hidden && s.answers == 1, "{key}");
        assert!(
            s.counts.is_empty() && s.texts.is_empty() && s.mean.is_none(),
            "{key}"
        );
    }
}

#[test]
fn dates_are_counted_and_have_no_mean() {
    let answers = [one(None, None, Some("2026-01-01"))];
    let kinds = standard();
    let date = kinds.get("date").unwrap();
    let s = date.summarize(&question("date"), &answers, true);
    assert!(!s.hidden && s.answers == 1 && s.mean.is_none());
}

#[test]
fn two_rankings_of_the_same_options_differ_on_the_wire() {
    let mark = |id| Mark::new(Some(id), None, None);
    let mut ab = wire("q", &Answer(vec![mark("a"), mark("b")]));
    let mut ba = wire("q", &Answer(vec![mark("b"), mark("a")]));
    // The request fingerprint sorts by (path, text): the order must be in the names.
    for v in [&mut ab, &mut ba] {
        v.sort_by(|x, y| (&x.path, &x.text).cmp(&(&y.path, &y.text)));
    }
    assert_ne!(ab, ba);
}
