//! `survey.logic.set` with `all` / `any` / `one` / `not`: stored as rows, checked at every depth, bounded by the contract.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

mod common;
#[path = "common/draft.rs"]
mod logic_draft;

use common::{BOSS, Fx};
use fs_interfaces::module::Value;
use fs_interfaces::object::{ConditionSpec, SPEC_DEPTH_MAX, SPEC_NODES_MAX};
use fs_module_survey::condition::is_asked;
use logic_draft::{ROWS, add, draft, set};

/// A draft with a third, required question asked if `all(equals(pick, a), not(equals(text, no)))`.
async fn nested(fx: &Fx) -> (String, [String; 3]) {
    let (s, pick, text) = draft(fx).await;
    let more = [("kind", "text"), ("title", "More?"), ("required", "true")];
    let more = add(fx, &s, &more).await;
    let args = [
        ("condition.kind", "all"),
        ("condition.1.kind", "answer.equals"),
        ("condition.1.arg.question", pick.as_str()),
        ("condition.1.arg.value", "a"),
        ("condition.2.kind", "not"),
        ("condition.2.1.kind", "answer.equals"),
        ("condition.2.1.arg.question", text.as_str()),
        ("condition.2.1.arg.value", "no"),
    ];
    set(fx, &more, &args).await.unwrap();
    (s, [pick, text, more])
}

#[tokio::test]
async fn a_nested_condition_is_stored_as_rows_and_the_door_follows_it() {
    let fx = Fx::new().await;
    let (s, [pick, text, more]) = nested(&fx).await;
    assert_eq!(fx.count(ROWS).await, 8);
    let deep = "SELECT COUNT(*) FROM survey_condition WHERE path = '2.1.arg.value'";
    assert_eq!(fx.count(deep).await, 1);
    fx.run(BOSS, "surveys.publish", &s, &[]).await.unwrap();
    let choice = format!("answer.{pick}.1.option");
    let why = format!("answer.{text}.1.text");
    let rest = format!("answer.{more}.1.text");
    let june = (choice.as_str(), "a");
    let july = (choice.as_str(), "b");
    let sun = (why.as_str(), "sun");
    let no = (why.as_str(), "no");
    let x = (rest.as_str(), "x");
    for args in [[june, no, x], [july, sun, x]] {
        let refused = fx.run(2, "surveys.response.submit", &s, &args).await;
        assert_eq!(refused.unwrap_err().detail(), "question-not-asked");
    }
    let missing = fx.run(2, "surveys.response.submit", &s, &[june, sun]).await;
    let missing = missing.unwrap_err();
    assert_eq!(missing.detail(), "required-question-not-answered");
    let all = [june, sun, x];
    fx.run(2, "surveys.response.submit", &s, &all)
        .await
        .unwrap();
    fx.run(3, "surveys.response.submit", &s, &[june, no])
        .await
        .unwrap();
}

#[tokio::test]
async fn a_bad_node_anywhere_is_not_stored() {
    let fx = Fx::new().await;
    let (_, pick, text) = draft(&fx).await;
    let p = pick.as_str();
    let (k1, q1) = (
        ("condition.1.kind", "answer.answered"),
        ("condition.1.arg.question", p),
    );
    let (k2, q2) = (
        ("condition.2.kind", "answer.answered"),
        ("condition.2.arg.question", p),
    );
    let all = ("condition.kind", "all");
    let not = ("condition.kind", "not");
    let nobody = ("condition.1.kind", "answer.nobody");
    let later = ("condition.1.arg.question", text.as_str());
    let equals = ("condition.1.kind", "answer.equals");
    let no_option = ("condition.1.arg.value", "z");
    let cases: [&[(&str, &str)]; 7] = [
        &[all],
        &[not, k1, q1, k2, q2],
        &[all, k1, q1, ("condition.arg.question", p)],
        &[all, nobody, q1],
        &[all, k1, later],
        &[all, equals, q1, no_option],
        &[("condition.kind", "answer.answered"), k1, q1],
    ];
    for args in cases {
        assert!(set(&fx, &text, args).await.is_err(), "{args:?}");
    }
    assert_eq!(fx.count(ROWS).await, 0);
}

fn node(kind: &str, parts: Vec<ConditionSpec>) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = kind.into();
    spec.parts = parts;
    spec
}

fn answered(question: &str) -> ConditionSpec {
    let mut spec = node("answer.answered", Vec::new());
    spec.args = vec![Value::new("question", question)];
    spec
}

#[test]
fn only_a_clear_yes_asks_through_every_combinator() {
    // `y` is answered, `x` was never reached: what hangs on it is not decided.
    let facts = [
        Value::new("about.answered.y", "yes"),
        Value::new("about.answer.y.1.text", "sun"),
    ];
    let (y, x) = (|| answered("y"), || answered("x"));
    let no = || node("not", vec![y()]);
    let cases = [
        (node("not", vec![x()]), false),
        (node("not", vec![node("not", vec![x()])]), false),
        (node("all", vec![y(), x()]), false),
        (node("one", vec![y(), x()]), false),
        (node("any", vec![no(), x()]), false),
        (node("any", vec![x(), y()]), true),
        (node("not", vec![node("all", vec![x(), no()])]), true),
    ];
    for (spec, asked) in cases {
        assert_eq!(is_asked(&spec, &facts), Ok(asked), "{spec:?}");
    }
}

/// Delete the rows of the nested condition that `rows` names: publish and submit must both say damage.
async fn damaged(rows: &str) {
    for published in [false, true] {
        let fx = Fx::new().await;
        let (s, [pick, ..]) = nested(&fx).await;
        if published {
            fx.run(BOSS, "surveys.publish", &s, &[]).await.unwrap();
        }
        let c = fx.store.layer().begin().await.unwrap();
        let sql = format!("DELETE FROM survey_condition WHERE {rows}");
        c.exec(&sql, vec![]).await.unwrap();
        c.finish(Ok(())).await.unwrap();
        let choice = format!("answer.{pick}.1.option");
        let answer = [(choice.as_str(), "b")];
        let said = if published {
            fx.run(2, "surveys.response.submit", &s, &answer).await
        } else {
            fx.run(BOSS, "surveys.publish", &s, &[]).await
        };
        let refused = said.expect_err("damage is never a smaller condition");
        assert_eq!(refused.detail(), "store-damaged", "{rows} {published}");
    }
}

#[tokio::test]
async fn damaged_nested_rows_refuse_publish_and_submit() {
    // The kind of an inner node; the first part (a gap); the only part of a `not`; a value of a leaf.
    damaged("path = '2.1.kind'").await;
    damaged("path LIKE '1.%'").await;
    damaged("path LIKE '2.1.%'").await;
    damaged("path = '1.arg.value'").await;
}

/// `survey.logic.set` with `spec` below `condition.`, built by hand: `to_args` would refuse what is too big before it is sent.
fn pairs(spec: &ConditionSpec, at: &str, out: &mut Vec<(String, String)>) {
    out.push((format!("{at}.kind"), spec.kind.clone()));
    for a in &spec.args {
        out.push((format!("{at}.arg.{}", a.path), a.text.clone()));
    }
    for (i, part) in spec.parts.iter().enumerate() {
        pairs(part, &format!("{at}.{}", i + 1), out);
    }
}

#[tokio::test]
async fn the_bounds_of_the_contract_hold_for_a_stored_condition() {
    let fx = Fx::new().await;
    let (_, pick, text) = draft(&fx).await;
    let deep = |levels: usize| (1..levels).fold(answered(&pick), |p, _| node("not", vec![p]));
    let wide = |nodes: usize| node("any", vec![answered(&pick); nodes - 1]);
    for (spec, taken) in [
        (deep(SPEC_DEPTH_MAX), true),
        (deep(SPEC_DEPTH_MAX + 1), false),
        (wide(SPEC_NODES_MAX), true),
        (wide(SPEC_NODES_MAX + 1), false),
    ] {
        let mut owned = Vec::new();
        pairs(&spec, "condition", &mut owned);
        let args: Vec<(&str, &str)> = owned.iter().map(|(k, v)| (&**k, &**v)).collect();
        assert_eq!(
            set(&fx, &text, &args).await.is_ok(),
            taken,
            "{}",
            args.len()
        );
    }
}

#[tokio::test]
async fn a_skipped_question_is_open_and_an_empty_one_is_no() {
    let fx = Fx::new().await;
    let (s, pick, text) = draft(&fx).await;
    let mid = add(&fx, &s, &[("kind", "text"), ("title", "Where?")]).await;
    let last = add(&fx, &s, &[("kind", "text"), ("title", "Else?")]).await;
    let june_only = [
        ("condition.kind", "answer.equals"),
        ("condition.arg.question", pick.as_str()),
        ("condition.arg.value", "a"),
    ];
    set(&fx, &mid, &june_only).await.unwrap();
    let not_no = [
        ("condition.kind", "not"),
        ("condition.1.kind", "answer.equals"),
        ("condition.1.arg.question", mid.as_str()),
        ("condition.1.arg.value", "no"),
    ];
    set(&fx, &last, &not_no).await.unwrap();
    fx.run(BOSS, "surveys.publish", &s, &[]).await.unwrap();
    let choice = format!("answer.{pick}.1.option");
    let why = format!("answer.{text}.1.text");
    let rest = format!("answer.{last}.1.text");
    let (why, x) = ((why.as_str(), "sun"), (rest.as_str(), "x"));
    // `mid` skipped: nobody was asked, so `not` does not turn that into a yes.
    let skipped = [(choice.as_str(), "b"), why, x];
    let refused = fx.run(2, "surveys.response.submit", &s, &skipped).await;
    assert_eq!(refused.unwrap_err().detail(), "question-not-asked");
    // `mid` reached and left empty: it is known that it does not say `no`.
    let empty = [(choice.as_str(), "a"), why, x];
    fx.run(2, "surveys.response.submit", &s, &empty)
        .await
        .unwrap();
}
