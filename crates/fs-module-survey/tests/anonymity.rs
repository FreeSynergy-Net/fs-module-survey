//! The anonymity promise, tested as a promise (stock DS-0, the five release facts).

#![allow(clippy::result_large_err)]

mod common;

use common::{AI, BOSS, Fx, person};
use fs_module_survey::way::Class;
use fs_objects::v5::codec::{get_id, get_text};
use fs_types::ObjectId;

/// Facts 1, 2 and 5: nothing leaves at a submit or a read; close releases; what stays below the group stays pending.
#[tokio::test]
async fn released_only_at_close_and_a_small_rest_stays() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    for who in [2, 3, 4] {
        fx.submit(who, &s, &f, "yes").await.unwrap();
    }
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.waiting(&s, Class::Person).await, 3);
    // Reading twice changed nothing.
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 3);

    let (s, f) = fx.open("anonymous-open", &[]).await;
    for who in [5, 6] {
        fx.submit(who, &s, &f, "few").await.unwrap();
    }
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.waiting(&s, Class::Person).await, 2);
}

/// The box is released once: a widen that widens nothing releases nothing.
#[tokio::test]
async fn widen_releases_nothing() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    for who in [2, 3, 4] {
        fx.submit(who, &s, &f, "first").await.unwrap();
    }
    let said = fx.run(BOSS, "surveys.widen", &s, &[]).await.unwrap_err();
    assert_eq!(said.detail(), "nothing-to-widen");
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.waiting(&s, Class::Person).await, 3);
    let sql = "SELECT COUNT(*) FROM survey_survey WHERE stage <> 0";
    assert_eq!(fx.count(sql).await, 0);
}

/// The box is released once: a closed survey with a box is not opened again; a named one is.
#[tokio::test]
async fn a_survey_with_a_box_is_not_reopened() {
    let fx = Fx::new().await;
    for way in ["anonymous-open", "anonymous-once"] {
        let (s, _) = fx.open(way, &[]).await;
        fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
        let said = fx.run(BOSS, "surveys.reopen", &s, &[]).await.unwrap_err();
        assert_eq!(said.detail(), "box-was-released", "{way}");
    }
    let (s, f) = fx.open("named", &[]).await;
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    fx.run(BOSS, "surveys.reopen", &s, &[]).await.unwrap();
    fx.submit(2, &s, &f, "again").await.unwrap();
}

/// The sheet ids and the answers of the box, in row order.
async fn rows(fx: &Fx) -> Vec<(ObjectId, String)> {
    let c = fx.store.layer().begin().await.unwrap();
    let sql = "SELECT sheet, text FROM survey_box WHERE text IS NOT NULL ORDER BY rowid";
    let found = c.query(sql, vec![]).await.unwrap();
    let out = found
        .iter()
        .map(|r| (get_id(r, 0).unwrap(), get_text(r, 1).unwrap()))
        .collect();
    c.finish(Ok(())).await.unwrap();
    out
}

/// Every sheet rewrites the waiting rows: no id stays, and the row order is not the order of arrival.
#[tokio::test]
async fn the_waiting_rows_do_not_say_who_came_when() {
    let mut firsts = std::collections::BTreeSet::new();
    // Two sheets in 40 boxes: all in one order by chance is one in 2^39.
    for _ in 0..40 {
        let fx = Fx::new().await;
        let (s, f) = fx.open("anonymous-open", &[]).await;
        fx.submit(2, &s, &f, "earlier").await.unwrap();
        let before = rows(&fx).await;
        fx.submit(3, &s, &f, "later").await.unwrap();
        let after = rows(&fx).await;
        assert_eq!(after.len(), 2);
        assert!(after.iter().all(|a| a.0 != before[0].0), "an id stayed");
        firsts.insert(after[0].1.clone());
    }
    assert_eq!(firsts.len(), 2, "always in the same order: {firsts:?}");
}

/// Fact 3: a named survey has no box and never releases.
#[tokio::test]
async fn a_named_survey_never_releases() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("named", &[]).await;
    for who in [2, 3, 4] {
        fx.submit(who, &s, &f, "yes").await.unwrap();
    }
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_box").await, 0);
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_response").await, 3);
}

/// Fact 4: people and AI have own lanes, each counted against the smallest group alone.
#[tokio::test]
async fn each_lane_is_counted_alone() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    fx.run(BOSS, "surveys.allow-ai", &s, &[("allowed", "yes")])
        .await
        .unwrap();
    for who in [2, 3] {
        fx.submit(who, &s, &f, "person").await.unwrap();
    }
    fx.submit(AI, &s, &f, "machine").await.unwrap();
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    // Together they are three; neither lane is.
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.out(&s, Class::Ai).await.len(), 0);

    let (s, f) = fx.open("anonymous-open", &[]).await;
    fx.run(BOSS, "surveys.allow-ai", &s, &[("allowed", "yes")])
        .await
        .unwrap();
    for who in [2, 3, 4, AI] {
        fx.submit(who, &s, &f, "x").await.unwrap();
    }
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 3);
    assert_eq!(fx.out(&s, Class::Ai).await.len(), 0);
    assert_eq!(fx.waiting(&s, Class::Ai).await, 1);
}

/// A person can never be read back from a box: no row of any answer table names the sender.
#[tokio::test]
async fn nothing_of_the_sender_is_written() {
    let fx = Fx::new().await;
    for way in ["anonymous-open", "anonymous-once"] {
        let (s, f) = fx.open(way, &[]).await;
        if way == "anonymous-once" {
            let who = person(2);
            fx.run(BOSS, "surveys.invite", &s, &[("person.1", &who)])
                .await
                .unwrap();
            let token = fx.post.0.lock().unwrap()[0].1.clone();
            let args = [("token", token.as_str()), (f.as_str(), "x")];
            fx.run(2, "surveys.response.submit", &s, &args)
                .await
                .unwrap();
        } else {
            fx.submit(2, &s, &f, "x").await.unwrap();
        }
    }
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_response").await, 0);
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_token").await, 0);
    let named = format!(
        "SELECT COUNT(*) FROM survey_box WHERE text = '{0}' OR choice = '{0}' OR question = '{0}'",
        person(2)
    );
    assert_eq!(fx.count(&named).await, 0);
}

/// P6: below the floor a design is refused.
#[tokio::test]
async fn a_group_below_the_floor_is_refused() {
    let fx = Fx::new().await;
    for way in ["anonymous-open", "anonymous-once", "public"] {
        let args = [("name", "n"), ("way", way), ("min_group", "2")];
        let said = fx
            .run_as(
                BOSS,
                fs_interfaces::module::Actor::Person,
                "surveys.create",
                None,
                &args,
            )
            .await
            .unwrap_err();
        assert_eq!(said.detail(), "min-group-below-the-floor", "{way}");
    }
}
