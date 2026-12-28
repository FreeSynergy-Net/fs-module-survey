//! A draft with two questions, for the tests of `survey.logic.set`.

use fs_interfaces::module::Actor;

use crate::common::{BOSS, Fx};

pub const ROWS: &str = "SELECT COUNT(*) FROM survey_condition";

/// A draft with a pick (options `a`, `b`) and a required text: `(survey, pick, text)`, the questions as bare ids.
pub async fn draft(fx: &Fx) -> (String, String, String) {
    let args = [("name", "Summer"), ("way", "named")];
    let made = fx.run_as(BOSS, Actor::Person, "surveys.create", None, &args);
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
    let pick = add(fx, &s, &pick).await;
    let text = add(fx, &s, &text).await;
    (s, pick, text)
}

/// One more question; its bare id.
pub async fn add(fx: &Fx, survey: &str, question: &[(&str, &str)]) -> String {
    let made = fx.run(BOSS, "surveys.question.add", survey, question).await;
    made.unwrap()
        .record
        .trim_start_matches("urn:uuid:")
        .to_owned()
}

pub async fn set(fx: &Fx, question: &str, args: &[(&str, &str)]) -> Result<(), String> {
    let done = fx.run(BOSS, "surveys.logic.set", question, args).await;
    done.map(drop).map_err(|r| r.detail().to_owned())
}
