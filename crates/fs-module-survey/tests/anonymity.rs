//! The anonymity promise, tested as a promise (stock DS-0, the five release facts).

#![allow(clippy::result_large_err)]

mod common;

use common::{AI, BOSS, Fx, person};
use fs_module_survey::way::Class;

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
    fx.run(BOSS, "survey.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 3);
    fx.run(BOSS, "survey.reopen", &s, &[]).await.unwrap();
    for who in [5, 6] {
        fx.submit(who, &s, &f, "late").await.unwrap();
    }
    fx.run(BOSS, "survey.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 3);
    assert_eq!(fx.waiting(&s, Class::Person).await, 2);
}

/// Fact 1, second half: widen releases at the OLD stage, then raises it.
#[tokio::test]
async fn widen_releases_at_the_old_stage() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    for who in [2, 3, 4] {
        fx.submit(who, &s, &f, "first").await.unwrap();
    }
    fx.run(BOSS, "survey.widen", &s, &[]).await.unwrap();
    for who in [5, 6, 7] {
        fx.submit(who, &s, &f, "second").await.unwrap();
    }
    let stages = |all: Vec<(i64, _)>| all.into_iter().map(|x| x.0).collect::<Vec<_>>();
    assert_eq!(stages(fx.out(&s, Class::Person).await), [0, 0, 0]);
    fx.run(BOSS, "survey.close", &s, &[]).await.unwrap();
    assert_eq!(stages(fx.out(&s, Class::Person).await), [0, 0, 0, 1, 1, 1]);
}

/// Fact 3: a named survey has no box and never releases.
#[tokio::test]
async fn a_named_survey_never_releases() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("named", &[]).await;
    for who in [2, 3, 4] {
        fx.submit(who, &s, &f, "yes").await.unwrap();
    }
    fx.run(BOSS, "survey.widen", &s, &[]).await.unwrap();
    fx.run(BOSS, "survey.close", &s, &[]).await.unwrap();
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_box").await, 0);
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_response").await, 3);
}

/// Fact 4: people and AI have own lanes, each counted against the smallest group alone.
#[tokio::test]
async fn each_lane_is_counted_alone() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    fx.run(BOSS, "survey.allow-ai", &s, &[("allowed", "yes")])
        .await
        .unwrap();
    for who in [2, 3] {
        fx.submit(who, &s, &f, "person").await.unwrap();
    }
    fx.submit(AI, &s, &f, "machine").await.unwrap();
    fx.run(BOSS, "survey.close", &s, &[]).await.unwrap();
    // Together they are three; neither lane is.
    assert_eq!(fx.out(&s, Class::Person).await.len(), 0);
    assert_eq!(fx.out(&s, Class::Ai).await.len(), 0);
    fx.run(BOSS, "survey.reopen", &s, &[]).await.unwrap();
    fx.submit(4, &s, &f, "person").await.unwrap();
    fx.run(BOSS, "survey.close", &s, &[]).await.unwrap();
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
            fx.run(BOSS, "survey.invite", &s, &[("person.1", &who)])
                .await
                .unwrap();
            let token = fx.post.0.lock().unwrap()[0].1.clone();
            let args = [("token", token.as_str()), (f.as_str(), "x")];
            fx.run(2, "response.submit", &s, &args).await.unwrap();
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
                "survey.create",
                None,
                &args,
            )
            .await
            .unwrap_err();
        assert_eq!(said.detail, "min-group-below-the-floor", "{way}");
    }
}
