//! `logic.set`: the stored condition, the publish check and the door.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

mod common;

use common::{BOSS, Fx};
use fs_interfaces::module::{Actor, Value};
use fs_interfaces::object::ConditionSpec;
use fs_module::check_leaf_maker;
use fs_module_survey::condition::{is_asked, standard};

const ROWS: &str = "SELECT COUNT(*) FROM survey_condition";

/// A draft with a pick (options `a`, `b`) and a required text: `(survey, pick, text)`, the questions as bare ids.
async fn draft(fx: &Fx) -> (String, String, String) {
    let args = [("name", "Summer"), ("way", "named")];
    let made = fx.run_as(BOSS, Actor::Person, "survey.create", None, &args);
    let s = made.await.unwrap().record;
    let pick = [
        ("kind", "single-choice"),
        ("title", "When?"),
        ("option.1.id", "a"),
        ("option.1.label", "June"),
        ("option.2.id", "b"),
        ("option.2.label", "July"),
    ];
    let text = [("kind", "text"), ("title", "Why?"), ("required", "true")];
    let mut ids = Vec::new();
    for q in [&pick[..], &text[..]] {
        let made = fx.run(BOSS, "question.add", &s, q).await.unwrap().record;
        ids.push(made.trim_start_matches("urn:uuid:").to_owned());
    }
    (s, ids[0].clone(), ids[1].clone())
}

fn equals<'a>(question: &'a str, value: &'a str) -> [(&'a str, &'a str); 3] {
    [
        ("condition.kind", "answer.equals"),
        ("condition.arg.question", question),
        ("condition.arg.value", value),
    ]
}

async fn set(fx: &Fx, question: &str, args: &[(&str, &str)]) -> Result<(), String> {
    let done = fx.run(BOSS, "logic.set", question, args).await;
    done.map(drop).map_err(|r| r.detail)
}

#[tokio::test]
async fn a_condition_is_stored_as_rows_replaced_and_taken_away() {
    let fx = Fx::new().await;
    let (_, pick, text) = draft(&fx).await;
    set(&fx, &text, &equals(&pick, "a")).await.unwrap();
    assert_eq!(fx.count(ROWS).await, 3);
    let stored =
        "SELECT COUNT(*) FROM survey_condition WHERE path = 'arg.value' AND \"text\" = 'a'";
    assert_eq!(fx.count(stored).await, 1);
    set(&fx, &text, &equals(&pick, "b")).await.unwrap();
    assert_eq!(fx.count(ROWS).await, 3);
    let renamed = [("title", "Why then?")];
    fx.run(BOSS, "question.update", &text, &renamed)
        .await
        .unwrap();
    assert_eq!(fx.count(ROWS).await, 3, "an update keeps the condition");
    set(&fx, &text, &[]).await.unwrap();
    assert_eq!(fx.count(ROWS).await, 0);
    set(&fx, &text, &equals(&pick, "a")).await.unwrap();
    fx.run(BOSS, "question.remove", &text, &[]).await.unwrap();
    assert_eq!(fx.count(ROWS).await, 0);
}

#[tokio::test]
async fn what_is_not_well_made_is_not_stored() {
    let fx = Fx::new().await;
    let (s, pick, text) = draft(&fx).await;
    let itself = equals(&text, "a");
    let later = [
        ("condition.kind", "answer.answered"),
        ("condition.arg.question", text.as_str()),
    ];
    let no_option = equals(&pick, "z");
    let combinator = [
        ("condition.kind", "all"),
        ("condition.1.kind", "answer.answered"),
        ("condition.1.arg.question", pick.as_str()),
    ];
    let about = [
        ("condition.kind", "answer.answered"),
        ("condition.arg.question", pick.as_str()),
        ("condition.arg.about.answered.x", "yes"),
    ];
    let foreign = [("title", "no")];
    for (on, args) in [
        (&text, &itself[..]),
        (&pick, &later[..]),
        (&text, &no_option[..]),
        (&text, &combinator[..]),
        (&text, &about[..]),
        (&text, &foreign[..]),
    ] {
        assert!(set(&fx, on, args).await.is_err(), "{args:?}");
    }
    assert_eq!(fx.count(ROWS).await, 0);
    fx.run(BOSS, "survey.publish", &s, &[]).await.unwrap();
    let late = set(&fx, &text, &equals(&pick, "a")).await;
    assert_eq!(late.unwrap_err(), "survey-is-no-draft");
}

#[tokio::test]
async fn publish_refuses_a_condition_that_lost_its_question() {
    let fx = Fx::new().await;
    let (s, pick, text) = draft(&fx).await;
    set(&fx, &text, &equals(&pick, "a")).await.unwrap();
    let first = [("position", "1")];
    fx.run(BOSS, "question.move", &text, &first).await.unwrap();
    let refused = fx.run(BOSS, "survey.publish", &s, &[]).await.unwrap_err();
    assert_eq!(refused.detail, "condition-needs-an-earlier-question");
    fx.run(BOSS, "question.move", &pick, &first).await.unwrap();
    fx.run(BOSS, "question.remove", &pick, &[]).await.unwrap();
    assert!(fx.run(BOSS, "survey.publish", &s, &[]).await.is_err());
}

#[tokio::test]
async fn the_door_takes_answers_only_to_what_is_asked() {
    let fx = Fx::new().await;
    let (s, pick, text) = draft(&fx).await;
    set(&fx, &text, &equals(&pick, "a")).await.unwrap();
    fx.run(BOSS, "survey.publish", &s, &[]).await.unwrap();
    let choice = format!("answer.{pick}.1.option");
    let why = format!("answer.{text}.1.text");
    let june = (choice.as_str(), "a");
    let july = (choice.as_str(), "b");
    let because = (why.as_str(), "sun");
    for key in ["response.save", "response.submit"] {
        for args in [&[july, because][..], &[because][..]] {
            let refused = fx.run(2, key, &s, args).await.unwrap_err();
            assert_eq!(refused.detail, "question-not-asked", "{key}");
        }
    }
    let missing = fx.run(2, "response.submit", &s, &[june]).await;
    assert_eq!(
        missing.unwrap_err().detail,
        "required-question-not-answered"
    );
    fx.run(2, "response.submit", &s, &[june, because])
        .await
        .unwrap();
    fx.run(3, "response.submit", &s, &[july]).await.unwrap();
}

#[test]
fn the_five_leaves_pass_the_kit_row_of_the_contract() {
    let makers = standard();
    for (key, value) in [
        ("answer.answered", None),
        ("answer.equals", Some("a")),
        ("answer.includes", Some("a")),
        ("answer.at-least", Some("1")),
        ("answer.at-most", Some("1")),
    ] {
        let mut good = ConditionSpec::default();
        good.kind = key.into();
        good.args = vec![Value::new("question", "q")];
        good.args.extend(value.map(|v| Value::new("value", v)));
        let maker = makers.get(key).unwrap();
        assert_eq!(
            check_leaf_maker(maker, &good, &makers),
            Vec::<String>::new(),
            "{key}"
        );
    }
}

#[test]
fn only_a_clear_yes_asks_a_question() {
    let mut spec = ConditionSpec::default();
    spec.kind = "answer.answered".into();
    spec.args = vec![Value::new("question", "q")];
    let answered = [
        Value::new("about.answered.q", "yes"),
        Value::new("about.answer.q.1.text", "sun"),
    ];
    let unanswered = [Value::new("about.answered.q", "no")];
    assert_eq!(is_asked(&spec, &answered), Ok(true));
    assert_eq!(is_asked(&spec, &unanswered), Ok(false));
    assert_eq!(is_asked(&spec, &[]), Ok(false), "not decided is not asked");
}

/// Take the `kind` pair away: the other pairs of the condition stay.
async fn damage(fx: &Fx) {
    let c = fx.store.layer().begin().await.unwrap();
    let sql = "DELETE FROM survey_condition WHERE path = 'kind'";
    c.exec(sql, vec![]).await.unwrap();
    c.finish(Ok(())).await.unwrap();
    assert_eq!(fx.count(ROWS).await, 2);
}

/// A draft whose second question has a condition: `(survey, pick)`.
async fn conditional(fx: &Fx) -> (String, String) {
    let (s, pick, text) = draft(fx).await;
    set(fx, &text, &equals(&pick, "a")).await.unwrap();
    (s, pick)
}

#[tokio::test]
async fn damaged_condition_rows_refuse_publish() {
    let fx = Fx::new().await;
    let (s, _) = conditional(&fx).await;
    damage(&fx).await;
    let said = fx.run(BOSS, "survey.publish", &s, &[]).await;
    let refused = said.expect_err("damage is never `no condition`");
    assert_eq!(refused.detail, "store-damaged");
}

#[tokio::test]
async fn damaged_condition_rows_refuse_submit() {
    let fx = Fx::new().await;
    let (s, pick) = conditional(&fx).await;
    fx.run(BOSS, "survey.publish", &s, &[]).await.unwrap();
    damage(&fx).await;
    let choice = format!("answer.{pick}.1.option");
    let args = [(choice.as_str(), "b")];
    let said = fx.run(2, "response.submit", &s, &args).await;
    let refused = said.expect_err("damage is never `no condition`");
    assert_eq!(refused.detail, "store-damaged");
}
