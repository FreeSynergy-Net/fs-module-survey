//! The design commands against a real database, and the declaration file.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_interfaces::module::{Actor, Applied, Caller, Context, Refusal};
use fs_interfaces::object::{Command, Handlers};
use fs_module::{CommandKind, read_commands};
use fs_module_survey::command::handlers;
use fs_module_survey::ports::Ports;
use fs_module_survey::store::Store;
use fs_types::contract_name::{CheckedName, CommandKey, KindName};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference, Utc};

const COMMANDS: &str = include_str!("../../../catalog/commands.json");

struct Fx {
    store: Store,
    all: Handlers<Store>,
}

impl Fx {
    async fn new() -> Self {
        Self {
            store: Store::open(":memory:", 1_000).await.unwrap(),
            all: handlers(&Ports::default()).unwrap(),
        }
    }

    async fn run(
        &self,
        key: &str,
        record: Option<&str>,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        let mut command = Command::new(
            KindName::parse("Survey").expect("a kind name"),
            "Update",
            &CommandKey::parse(key).expect("a command key"),
        );
        if let Some(r) = record {
            command = command.on(r);
        }
        for (k, v) in args {
            command = command.arg(k, v);
        }
        let person = PersonRef {
            id: Reference::parse("urn:uuid:0190a000-0000-7000-8000-000000000001").unwrap(),
            art: PersonArt::Person,
            abzug: None,
        };
        let caller = Caller::Connection {
            system_id: "1".into(),
            system_name: None,
        };
        let who = Context::from_connection(caller, Actor::Person, person);
        let sent = command.stamped_by_connection(who, Utc::from_millis(2_000));
        self.all.get(key).unwrap().run(&self.store, &sent).await
    }

    async fn survey(&self, way: &str) -> String {
        let args = [("name", "Summer"), ("way", way)];
        self.run("surveys.create", None, &args)
            .await
            .unwrap()
            .record
    }
}

const PICK: [(&str, &str); 6] = [
    ("kind", "single-choice"),
    ("title", "When?"),
    ("option.1.id", "a"),
    ("option.1.label", "June"),
    ("option.2.id", "b"),
    ("option.2.label", "July"),
];

#[tokio::test]
async fn a_survey_is_designed_published_and_closed() {
    let fx = Fx::new().await;
    let s = fx.survey("named").await;
    let on = Some(s.as_str());
    assert!(
        fx.run("surveys.publish", on, &[]).await.is_err(),
        "no question yet"
    );
    let first = fx
        .run("surveys.question.add", on, &PICK)
        .await
        .unwrap()
        .record;
    let text = [("kind", "text"), ("title", "Why?")];
    let second = fx
        .run("surveys.question.add", on, &text)
        .await
        .unwrap()
        .record;
    let q = Some(second.as_str());
    fx.run("surveys.question.move", q, &[("position", "1")])
        .await
        .unwrap();
    fx.run("surveys.question.update", q, &[("title", "Why then?")])
        .await
        .unwrap();
    assert!(
        fx.run("surveys.question.update", q, &[("kind", "scale")])
            .await
            .is_err()
    );
    fx.run("surveys.question.remove", Some(&first), &[])
        .await
        .unwrap();
    fx.run("surveys.classify", on, &[("category.1", "club")])
        .await
        .unwrap();
    fx.run("surveys.publish", on, &[]).await.unwrap();
    assert!(
        fx.run("surveys.update", on, &[("name", "x")])
            .await
            .is_err()
    );
    assert!(fx.run("surveys.question.add", on, &PICK).await.is_err());
    for step in [
        "surveys.close",
        "surveys.reopen",
        "surveys.close",
        "surveys.archive",
    ] {
        fx.run(step, on, &[]).await.unwrap();
    }
}

#[tokio::test]
async fn admits_takes_one_leaf_and_the_public_way_does_not_open() {
    let fx = Fx::new().await;
    let s = fx.survey("public").await;
    let on = Some(s.as_str());
    assert!(
        fx.run("surveys.update", on, &[("admits", "group.member")])
            .await
            .is_err()
    );
    fx.run("surveys.update", on, &[("admits", "survey.invited")])
        .await
        .unwrap();
    fx.run("surveys.question.add", on, &PICK).await.unwrap();
    let said = fx.run("surveys.publish", on, &[]).await.unwrap_err();
    assert_eq!(said.detail(), "way-not-built-yet");
}

#[tokio::test]
async fn trash_restore_purge() {
    let fx = Fx::new().await;
    let s = fx.survey("named").await;
    let on = Some(s.as_str());
    fx.run("surveys.question.add", on, &PICK).await.unwrap();
    assert!(
        fx.run("surveys.purge", on, &[]).await.is_err(),
        "not in the trash"
    );
    fx.run("surveys.delete", on, &[]).await.unwrap();
    assert!(
        fx.run("surveys.update", on, &[("name", "x")])
            .await
            .is_err()
    );
    fx.run("surveys.restore", on, &[]).await.unwrap();
    fx.run("surveys.delete", on, &[]).await.unwrap();
    fx.run("surveys.purge", on, &[]).await.unwrap();
    assert!(fx.run("surveys.restore", on, &[]).await.is_err());
}

#[test]
fn declared_is_handled() {
    let declared = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    let mut keys: Vec<&str> = declared.iter().map(|c| c.key.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        handlers(&Ports::default())
            .unwrap()
            .keys()
            .collect::<Vec<_>>()
    );
}
