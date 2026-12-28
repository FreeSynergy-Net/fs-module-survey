//! The door: proofs, tokens, the AI rule, the electorate, the locks, the rules.

#![allow(clippy::result_large_err)]

mod common;

use std::sync::Arc;

use common::{AI, BOSS, Fx, context, person};
use fs_interfaces::module::{Actor, Ask, Context, RightsRules};
use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::{Decide, Ruling};
use fs_module_survey::ports::Ports;
use fs_module_survey::rules::{Creators, SurveyRules};
use fs_module_survey::way::{Class, IssuedTokens, Shown, Token, TokenHash, standard};
use fs_types::Utc;

/// The key of the answering command.
const SUBMIT: &str = "surveys.response.submit";

struct Any;
impl IssuedTokens for Any {
    fn class_of(&self, _t: &TokenHash) -> Option<Class> {
        Some(Class::Person)
    }
}

/// P1, P2, P5 over every registered way.
#[test]
fn four_ways() {
    let ways = standard();
    assert_eq!(ways.keys().count(), 4);
    let shown = [
        Shown::Sender {
            person: "p".into(),
            class: Class::Person,
        },
        Shown::Token(Token::new("secret-token")),
        Shown::Word { ai: None },
    ];
    for key in ways.keys() {
        let way = ways.get(key).unwrap();
        for s in &shown {
            assert!(!format!("{s:?}").contains("secret-token"));
            match way.admit(s, &Any) {
                Ok(entry) => assert!(way.floor().is_none() || entry.keeps.is_none(), "{key}"),
                Err(said) => assert!(!format!("{said:?}").contains("secret-token")),
            }
        }
        assert!(way.admit(&Shown::Word { ai: None }, &Any).is_err(), "{key}");
    }
}

/// P3: one token, one sheet; the token is never given to the inviter.
#[tokio::test]
async fn a_token_works_once() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-once", &[]).await;
    assert!(fx.submit(2, &s, &f, "no token").await.is_err());
    let who = person(2);
    let said = fx
        .run(BOSS, "surveys.invite", &s, &[("person.1", &who)])
        .await
        .unwrap();
    let (to, token) = fx.post.0.lock().unwrap()[0].clone();
    assert_eq!(to, who);
    assert!(!format!("{said:?}").contains(&token));
    let args = [("token", token.as_str()), (f.as_str(), "x")];
    fx.run(2, SUBMIT, &s, &args).await.unwrap();
    assert!(fx.run(2, SUBMIT, &s, &args).await.is_err());
    let wrong = [("token", "nothing"), (f.as_str(), "x")];
    assert!(fx.run(2, SUBMIT, &s, &wrong).await.is_err());
    assert_eq!(fx.waiting(&s, Class::Person).await, 1);
}

/// P4: an AI writes nothing without permission, also with a token issued while AIs were allowed.
#[tokio::test]
async fn ai_only_with_permission() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    assert!(fx.submit(AI, &s, &f, "x").await.is_err());
    // A bot is an AI, whatever the marking says about its person.
    let args = [(f.as_str(), "x")];
    let bot = fx.run_as(2, Actor::Bot, SUBMIT, Some(&s), &args);
    assert!(bot.await.is_err());
    assert_eq!(fx.waiting(&s, Class::Ai).await, 0);

    let (s, f) = fx.open("anonymous-once", &[]).await;
    let allow = [("allowed", "yes")];
    let by_bot = fx.run_as(BOSS, Actor::Bot, "surveys.allow-ai", Some(&s), &allow);
    assert!(by_bot.await.is_err());
    fx.run(BOSS, "surveys.allow-ai", &s, &allow).await.unwrap();
    let ai = person(AI);
    fx.run(BOSS, "surveys.invite", &s, &[("person.1", &ai)])
        .await
        .unwrap();
    fx.run(BOSS, "surveys.allow-ai", &s, &[("allowed", "no")])
        .await
        .unwrap();
    let token = fx.post.0.lock().unwrap()[0].1.clone();
    let args = [("token", token.as_str()), (f.as_str(), "x")];
    assert!(fx.run(AI, SUBMIT, &s, &args).await.is_err());
    assert_eq!(fx.waiting(&s, Class::Ai).await, 0);
    // The refused token is kept.
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_token").await, 1);
}

#[tokio::test]
async fn admits_and_locks() {
    let fx = Fx::new().await;
    let extra = [
        ("admits", "survey.invited"),
        ("admits_locked", "yes"),
        ("ai_locked", "yes"),
    ];
    let (s, f) = fx.open("named", &extra).await;
    let said = fx.submit(2, &s, &f, "x").await.unwrap_err();
    assert_eq!(said.detail(), "not-admitted");
    let who = person(2);
    fx.run(BOSS, "surveys.invite", &s, &[("person.1", &who)])
        .await
        .unwrap();
    fx.run(2, "surveys.response.save", &s, &[(&f, "draft")])
        .await
        .unwrap();
    fx.submit(2, &s, &f, "x").await.unwrap();
    fx.submit(2, &s, &f, "again").await.unwrap();
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_response").await, 1);
    let said = fx.run(BOSS, "surveys.widen", &s, &[]).await.unwrap_err();
    assert_eq!(said.detail(), "admits-locked");
    let yes = [("allowed", "yes")];
    let said = fx.run(BOSS, "surveys.allow-ai", &s, &yes);
    assert_eq!(said.await.unwrap_err().detail(), "ai-locked");
    fx.run(BOSS, "surveys.close", &s, &[]).await.unwrap();
    assert!(fx.submit(2, &s, &f, "late").await.is_err());
    fx.run(BOSS, "surveys.delete", &s, &[]).await.unwrap();
    fx.run(BOSS, "surveys.purge", &s, &[]).await.unwrap();
    for table in ["survey_response", "survey_answer_mark", "survey_invited"] {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        assert_eq!(fx.count(&sql).await, 0, "{table}");
    }
}

/// Without ports nobody is a person and no token goes out.
#[tokio::test]
async fn no_ports_fails_closed() {
    let mut fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-once", &[]).await;
    fx.all = fs_module_survey::command::handlers(&Ports::default()).unwrap();
    assert!(fx.submit(2, &s, &f, "x").await.is_err());
    let who = person(2);
    let args = [("person.1", who.as_str())];
    let invite = fx.run(BOSS, "surveys.invite", &s, &args);
    assert!(invite.await.is_err());
    assert_eq!(fx.count("SELECT COUNT(*) FROM survey_invited").await, 0);
}

struct Boss;
impl Creators for Boss {
    fn creator_of(&self, record: &str) -> Option<String> {
        (record == "s").then(|| person(BOSS))
    }
}

#[test]
fn create_for_all_the_rest_for_the_creator() {
    let rules = SurveyRules::new(Arc::new(Boss));
    let may = |who: &Context, command: &str, record| {
        matches!(
            rules.decide(&Ask::new(who, command, record, Utc::from_millis(1))),
            Ruling::Yes(_)
        )
    };
    let (boss, other) = (context(BOSS, Actor::Person), context(2, Actor::Person));
    assert!(may(&other, "surveys.create", None));
    for command in [
        "surveys.update",
        "surveys.invite",
        "surveys.widen",
        "surveys.response.other",
    ] {
        assert!(may(&boss, command, Some("s")), "{command}");
        assert!(!may(&other, command, Some("s")), "{command}");
        assert!(!may(&boss, command, Some("unknown")), "{command}");
        assert!(!may(&boss, command, None), "{command}");
    }
    // Decision A, first row: a sender who is not the creator reaches the door.
    for command in [
        SUBMIT,
        "surveys.response.save",
        "surveys.response.voluntary",
    ] {
        assert!(may(&other, command, Some("s")), "{command}");
    }
    assert!(may(&boss, "surveys.allow-ai", Some("s")));
    let bot = context(BOSS, Actor::Bot);
    assert!(!may(&bot, "surveys.allow-ai", Some("s")));
    // A run on the creator's own context is not the creator in person.
    assert!(!may(&in_a_run(BOSS), "surveys.allow-ai", Some("s")));
    assert!(rules.hidden(&other, "s", "name").is_some());
}

fn in_a_run(n: u8) -> Context {
    context(n, Actor::Person).in_run(ProfileRef::named("workflow").unwrap())
}

/// Decision A, second row: the door then refuses the uninvited.
#[tokio::test]
async fn the_door_refuses_the_uninvited() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("named", &[("admits", "survey.invited")]).await;
    for command in [SUBMIT, "surveys.response.save"] {
        let said = fx.run(2, command, &s, &[(&f, "x")]).await.unwrap_err();
        assert_eq!(said.detail(), "not-admitted", "{command}");
    }
}

/// The handler itself refuses a run, whatever the rules said.
#[tokio::test]
async fn allow_ai_is_refused_in_a_run() {
    let fx = Fx::new().await;
    let (s, _) = fx.open("named", &[]).await;
    for allowed in ["yes", "no"] {
        let args = [("allowed", allowed)];
        let said = fx.send(in_a_run(BOSS), "surveys.allow-ai", Some(&s), &args);
        assert_eq!(
            said.await.unwrap_err().detail(),
            "not-a-person",
            "{allowed}"
        );
    }
    let sql = "SELECT COUNT(*) FROM survey_survey WHERE ai_allowed = 1";
    assert_eq!(fx.count(sql).await, 0);
}

/// K5: a run on a person's context is counted as an AI, in every way in.
#[tokio::test]
async fn a_run_answers_as_an_ai() {
    let fx = Fx::new().await;
    let (s, f) = fx.open("anonymous-open", &[]).await;
    let args = [(f.as_str(), "x")];
    let by_run = || fx.send(in_a_run(2), SUBMIT, Some(&s), &args);
    assert_eq!(by_run().await.unwrap_err().detail(), "ai-not-allowed");
    fx.submit(2, &s, &f, "x").await.unwrap();
    let yes = [("allowed", "yes")];
    fx.run(BOSS, "surveys.allow-ai", &s, &yes).await.unwrap();
    by_run().await.unwrap();
    assert_eq!(fx.waiting(&s, Class::Person).await, 1);
    assert_eq!(fx.waiting(&s, Class::Ai).await, 1);

    // `named` keeps the person, in the AI class.
    let (s, f) = fx.open("named", &[]).await;
    fx.run(BOSS, "surveys.allow-ai", &s, &yes).await.unwrap();
    let args = [(f.as_str(), "x")];
    let said = fx.send(in_a_run(2), SUBMIT, Some(&s), &args);
    said.await.unwrap();
    let kept = format!(
        "SELECT COUNT(*) FROM survey_response WHERE person = '{}' AND class = '{}'",
        person(2),
        Class::Ai.word()
    );
    assert_eq!(fx.count(&kept).await, 1);

    // A token issued to a person does not make a run one.
    let (s, f) = fx.open("anonymous-once", &[]).await;
    let who = person(2);
    fx.run(BOSS, "surveys.invite", &s, &[("person.1", &who)])
        .await
        .unwrap();
    let token = fx.post.0.lock().unwrap()[0].1.clone();
    let args = [("token", token.as_str()), (f.as_str(), "x")];
    let said = fx.send(in_a_run(2), SUBMIT, Some(&s), &args);
    assert_eq!(said.await.unwrap_err().detail(), "ai-not-allowed");
}

/// An unknown survey, a draft and a trashed one answer the same.
#[tokio::test]
async fn the_door_does_not_say_which_surveys_exist() {
    let fx = Fx::new().await;
    let args = [("name", "n"), ("way", "named")];
    let draft = fx.run_as(BOSS, Actor::Person, "surveys.create", None, &args);
    let draft = draft.await.unwrap().record;
    let (trashed, _) = fx.open("named", &[]).await;
    fx.run(BOSS, "surveys.delete", &trashed, &[]).await.unwrap();
    let unknown = "urn:uuid:0190a000-0000-7000-8000-0000000000ff";
    let said = |s: String| {
        let fx = &fx;
        async move {
            let refused = fx.run(2, SUBMIT, &s, &[]).await.unwrap_err();
            format!("{refused:?}")
        }
    };
    let of_unknown = said(unknown.into()).await;
    assert!(of_unknown.contains("survey-is-not-open"), "{of_unknown}");
    assert_eq!(said(draft).await, of_unknown);
    assert_eq!(said(trashed).await, of_unknown);
}
