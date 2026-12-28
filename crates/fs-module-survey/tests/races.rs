//! Races: two commands at the same moment on one survey give ONE consistent result (DS-8: the module's
//! equivalent of the old core's "one lock per survey from read to save", tests `races`/`invite_lock`).
//!
//! The module runs every command in one unit of work on one database; these tests start the competing
//! commands together and check that the second one sees what the first one wrote.

#![allow(clippy::result_large_err)]

mod common;

use common::{BOSS, Fx, person};
use fs_module_survey::way::Class;

const SUBMIT: &str = "surveys.response.submit";

/// A token is spent by exactly one of two answers sent at once; the box holds one answer.
#[tokio::test]
async fn one_token_one_answer_when_sent_twice_at_once() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-once", &[]).await;
    let who = person(2);
    fx.run(BOSS, "surveys.invite", &s, &[("person.1", &who)])
        .await
        .unwrap();
    let (_, token) = fx.post.0.lock().unwrap()[0].clone();
    let args = [("token", token.as_str()), (f.as_str(), "x")];
    let (a, b) = tokio::join!(fx.run(2, SUBMIT, &s, &args), fx.run(2, SUBMIT, &s, &args));
    assert_eq!(
        [a.is_ok(), b.is_ok()].iter().filter(|ok| **ok).count(),
        1,
        "{a:?} {b:?}"
    );
    assert_eq!(fx.waiting(&s, Class::Person).await, 1);
}

/// A person has ONE response in a named survey (a second answer replaces it), also when two answers arrive at once.
#[tokio::test]
async fn a_person_has_one_response_when_two_answers_arrive_together() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("named", &[]).await;
    let (one, two) = ([(f.as_str(), "x")], [(f.as_str(), "y")]);
    let (a, b) = tokio::join!(fx.run(2, SUBMIT, &s, &one), fx.run(2, SUBMIT, &s, &two));
    a.unwrap();
    b.unwrap();
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_response").await, 1);
}

/// An answer and a close at the same moment: either the answer came first and is kept, or the close came first
/// and the answer is refused; never an answer in a closed survey that is not counted.
#[tokio::test]
async fn an_answer_and_a_close_at_the_same_moment_agree() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    let args = [(f.as_str(), "x")];
    let (answer, closed) = tokio::join!(
        fx.run(2, SUBMIT, &s, &args),
        fx.run(BOSS, "surveys.close", &s, &[])
    );
    closed.unwrap();
    let kept = fx.waiting(&s, Class::Person).await + fx.out(&s, Class::Person).await.len();
    assert_eq!(kept, usize::from(answer.is_ok()), "{answer:?}");
}
