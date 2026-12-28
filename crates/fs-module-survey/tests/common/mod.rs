//! A module with fake ports: persons whose id ends in an odd digit below 8 are people, `...9` is an AI.

#![allow(dead_code, clippy::result_large_err)]

use std::sync::{Arc, Mutex};

use fs_interfaces::module::{Actor, Applied, Caller, Context, Refusal};
use fs_interfaces::object::{Command, Handlers};
use fs_module_survey::command::handlers;
use fs_module_survey::ports::{Delivery, Marking, NotDelivered, Ports};
use fs_module_survey::store::Store;
use fs_module_survey::store::boxed::{Sheet, held_back, released};
use fs_module_survey::way::Class;
use fs_objects::v5::codec::{get_int, parse_id};
use fs_types::contract_name::{CheckedName, CommandKey, KindName};
use fs_types::{BasicValue, ObjectId, PersonArt, PersonRef, Reference, Utc};

pub fn person(n: u8) -> String {
    format!("urn:uuid:0190a000-0000-7000-8000-00000000000{n}")
}

/// The creator.
pub const BOSS: u8 = 1;
/// The AI.
pub const AI: u8 = 9;

struct Marked;
impl Marking for Marked {
    fn is_ai(&self, who: &str) -> Option<bool> {
        Some(who.ends_with('9'))
    }
}

#[derive(Default)]
pub struct Post(pub Mutex<Vec<(String, String)>>);
impl Delivery for Post {
    fn deliver(&self, who: &str, _survey: ObjectId, token: &str) -> Result<(), NotDelivered> {
        self.0.lock().unwrap().push((who.into(), token.into()));
        Ok(())
    }
}

pub struct Fx {
    pub store: Store,
    pub all: Handlers<Store>,
    pub post: Arc<Post>,
}

impl Fx {
    pub async fn new() -> Self {
        Self::on(Store::open(":memory:", 1_000).await.unwrap())
    }

    /// The module over a store the test opened itself (an encrypted file, for example).
    pub fn on(store: Store) -> Self {
        let post = Arc::new(Post::default());
        let ports = Ports {
            marking: Arc::new(Marked),
            delivery: post.clone(),
        };
        Self {
            store,
            all: handlers(&ports).unwrap(),
            post,
        }
    }

    pub async fn run_as(
        &self,
        who: u8,
        actor: Actor,
        key: &str,
        record: Option<&str>,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        self.send(context(who, actor), key, record, args).await
    }

    pub async fn send(
        &self,
        who: Context,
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
        let sent = command.stamped_by_connection(who, Utc::from_millis(2_000));
        self.all.get(key).unwrap().run(&self.store, &sent).await
    }

    pub async fn run(
        &self,
        who: u8,
        key: &str,
        record: &str,
        args: &[(&str, &str)],
    ) -> Result<Applied, Refusal> {
        self.run_as(who, Actor::Person, key, Some(record), args)
            .await
    }

    /// An open survey of `way` with one text question and a smallest group of 3: `(survey, answer argument)`.
    pub async fn open(&self, way: &str, extra: &[(&str, &str)]) -> (String, String) {
        let mut args = vec![("name", "Summer"), ("way", way), ("min_group", "3")];
        args.extend_from_slice(extra);
        let made = self.run_as(BOSS, Actor::Person, "surveys.create", None, &args);
        let s = made.await.unwrap().record;
        let q = [("kind", "text"), ("title", "Why?")];
        let q = self
            .run(BOSS, "surveys.question.add", &s, &q)
            .await
            .unwrap()
            .record;
        self.run(BOSS, "surveys.publish", &s, &[]).await.unwrap();
        let q = q.trim_start_matches("urn:uuid:").to_owned();
        (s, format!("answer.{q}.1.text"))
    }

    pub async fn submit(&self, who: u8, s: &str, field: &str, text: &str) -> Result<(), Refusal> {
        let args = [(field, text)];
        self.run(who, "surveys.response.submit", s, &args)
            .await
            .map(drop)
    }

    pub async fn out(&self, s: &str, class: Class) -> Vec<(i64, Sheet)> {
        let c = self.store.layer().begin().await.unwrap();
        let all = released(&c, id(s), class).await.unwrap();
        c.finish(Ok(())).await.unwrap();
        all
    }

    pub async fn waiting(&self, s: &str, class: Class) -> usize {
        let c = self.store.layer().begin().await.unwrap();
        let n = held_back(&c, id(s), class).await.unwrap();
        c.finish(Ok(())).await.unwrap();
        n
    }

    pub async fn count(&self, sql: &str) -> i64 {
        let c = self.store.layer().begin().await.unwrap();
        let rows = c.query(sql, vec![]).await.unwrap();
        let n = get_int(&rows[0], 0).unwrap();
        c.finish(Ok(())).await.unwrap();
        n
    }
}

/// The context of a connection of person `n`.
pub fn context(n: u8, actor: Actor) -> Context {
    let sender = PersonRef {
        id: Reference::parse(&person(n)).unwrap(),
        art: PersonArt::Person,
        abzug: None,
    };
    let caller = Caller::Connection {
        system_id: "1".into(),
        system_name: None,
    };
    Context::from_connection(caller, actor, sender)
}

pub fn id(record: &str) -> ObjectId {
    parse_id(record.trim_start_matches("urn:uuid:")).unwrap()
}
