//! The result page keeps the promise of the way: below the smallest group nothing is counted, a named survey is counted.
//!
//! Pattern: Scenario test over the pages and the rules, with the fake ports of the other tests.

#![allow(clippy::result_large_err)]

mod common;

use std::sync::Arc;

use common::{BOSS, Fx, context};
use fs_interfaces::module::{Actor, PageQuery};
use fs_module_survey::pages::{FORM_ROWS, page};
use fs_module_survey::rules::SurveyRules;
use fs_module_survey::store::Ledger;
use fs_module_survey::way::Class;

async fn result(fx: &Fx, survey: &str) -> Vec<Vec<(String, String)>> {
    let ledger = Ledger::default();
    ledger.read(&fx.store).await.unwrap();
    let rules = SurveyRules::new(Arc::new(ledger));
    let mut q = PageQuery::default();
    q.form = FORM_ROWS.into();
    q.scope = survey.into();
    q = q.of_type(fs_interfaces::module::TargetType::parse("Result").unwrap());
    let who = context(BOSS, Actor::Person);
    let got = page(&fx.store, &who, &rules, &q).await.unwrap();
    got.records
        .iter()
        .map(|r| {
            r.values
                .iter()
                .map(|v| (v.path.clone(), v.text.clone()))
                .collect()
        })
        .collect()
}

fn of<'a>(row: &'a [(String, String)], path: &str) -> &'a str {
    row.iter().find(|(p, _)| p == path).map_or("", |(_, t)| t)
}

/// Two answers of three: the box stays shut, nothing is summed, not even a hint of it.
#[tokio::test]
async fn below_the_smallest_group_nothing_is_counted() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    fx.submit(2, &s, &f, "first").await.unwrap();
    fx.submit(3, &s, &f, "second").await.unwrap();
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    assert_eq!(fx.waiting(&s, Class::Person).await, 2);
    let rows = result(&fx, &s).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(of(&rows[0], "answers"), "0");
    assert_eq!(of(&rows[0], "summary"), "");
}

/// With the group in, the totals come, and an AI that was not allowed to answer has no lane.
#[tokio::test]
async fn the_group_is_in_the_totals_come() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    for who in [2, 3, 4] {
        fx.submit(who, &s, &f, &format!("said {who}"))
            .await
            .unwrap();
    }
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    let rows = result(&fx, &s).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(of(&rows[0], "answers"), "3");
    assert_eq!(of(&rows[0], "summary"), "said 2; said 3; said 4");
}

/// A named survey promises no anonymity: its submitted sheets are counted at once, and no person is in a row.
#[tokio::test]
async fn a_named_survey_is_counted_without_the_persons() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("named", &[]).await;
    fx.submit(2, &s, &f, "one").await.unwrap();
    fx.submit(3, &s, &f, "two").await.unwrap();
    let rows = result(&fx, &s).await;
    assert_eq!(of(&rows[0], "answers"), "2");
    assert_eq!(of(&rows[0], "summary"), "one; two");
    assert!(!format!("{rows:?}").contains("0190a000"));
}
