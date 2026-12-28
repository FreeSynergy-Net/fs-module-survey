//! The sample survey (a test helper: it builds contexts of sample callers, which the shipped module never does): made through the commands of the module, as people would make and answer it.
//!
//! Pattern: Builder (from data) – `catalog/sample.toml` (the import format, TOML) read at the edge; every step is a command
//! of the module, so the rules check every sample value too. The people who answer are sample people with their own
//! contexts; the box releases only at the close, by the rule of the smallest group.

#![allow(dead_code, clippy::result_large_err)]

use std::sync::Arc;

use fs_interfaces::module::{Actor, Caller, Context};
use fs_interfaces::object::{Command, Handlers};
use fs_types::contract_name::{CheckedName, CommandKey, KindName};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference, Utc};
use toml::{Table, Value};

use fs_interfaces::module::Refusal;
use fs_module_survey::command::handlers;
use fs_module_survey::ports::{Marking, Ports};
use fs_module_survey::refuse::bad;
use fs_module_survey::store::Store;

/// The sample file the crate ships (a test holds it equal to `catalog/sample.toml`).
pub const SAMPLE: &str = include_str!("../../data/sample.toml");

/// Everybody who answers in the sample is a person.
struct People;

impl Marking for People {
    fn is_ai(&self, _person: &str) -> Option<bool> {
        Some(false)
    }
}

fn damaged() -> Refusal {
    bad("sample-malformed")
}

fn context(person: &str, actor: Actor) -> Result<Context, Refusal> {
    let id = Reference::parse(person).map_err(|_| damaged())?;
    let who = PersonRef {
        id,
        art: PersonArt::Person,
        abzug: None,
    };
    let caller = Caller::Connection {
        system_id: "sample".into(),
        system_name: None,
    };
    Ok(Context::from_connection(caller, actor, who))
}

/// One run of a command of the module as `who`.
struct Run<'a> {
    store: &'a Store,
    all: &'a Handlers<Store>,
    at: Utc,
}

impl Run<'_> {
    async fn command(
        &self,
        who: &Context,
        key: &str,
        record: Option<&str>,
        args: &[(String, String)],
    ) -> Result<String, Refusal> {
        let kind = KindName::parse("Survey").map_err(|_| damaged())?;
        let name = CommandKey::parse(key).map_err(|_| damaged())?;
        let mut command = Command::new(kind, "Update", &name);
        if let Some(r) = record {
            command = command.on(r);
        }
        for (k, v) in args {
            command = command.arg(k, v);
        }
        let sent = command.stamped_by_connection(who.clone(), self.at);
        let handler = self.all.get(key).ok_or_else(damaged)?;
        Ok(handler.run(self.store, &sent).await?.record)
    }
}

fn text<'a>(t: &'a Table, key: &str) -> Result<&'a str, Refusal> {
    t.get(key).and_then(Value::as_str).ok_or_else(damaged)
}

fn list<'a>(t: &'a Table, key: &str) -> &'a [Value] {
    t.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn pair(k: &str, v: &str) -> (String, String) {
    (k.to_owned(), v.to_owned())
}

/// The arguments that add one question.
fn question_args(q: &Table) -> Result<Vec<(String, String)>, Refusal> {
    let mut out = vec![
        pair("kind", text(q, "kind")?),
        pair("title", text(q, "title")?),
    ];
    for key in ["min", "max"] {
        if let Some(n) = q.get(key).and_then(Value::as_integer) {
            out.push(pair(key, &n.to_string()));
        }
    }
    for (n, o) in (1..).zip(list(q, "options")) {
        let o = o.as_table().ok_or_else(damaged)?;
        out.push((format!("option.{n}.id"), text(o, "id")?.to_owned()));
        out.push((format!("option.{n}.label"), text(o, "label")?.to_owned()));
    }
    Ok(out)
}

/// Make the surveys of the sample as `owner`, answer them and close them.
///
/// # Errors
/// `bad-arguments` (`sample-malformed`) when the file is not the shape of the sample format, or the refusal of the command
/// that did not take what the file says.
pub async fn load(store: &Store, owner: &PersonRef, at: Utc) -> Result<Vec<String>, Refusal> {
    let file: Table = SAMPLE.parse().map_err(|_| damaged())?;
    let ports = Ports {
        marking: Arc::new(People),
        ..Ports::default()
    };
    let all = handlers(&ports).map_err(|_| damaged())?;
    let run = Run {
        store,
        all: &all,
        at,
    };
    let creator = Context::from_connection(
        Caller::Connection {
            system_id: "sample".into(),
            system_name: None,
        },
        Actor::Person,
        owner.clone(),
    );
    let mut made = Vec::new();
    for survey in list(&file, "surveys") {
        let survey = survey.as_table().ok_or_else(damaged)?;
        let head = [
            pair("name", text(survey, "name")?),
            pair("way", text(survey, "way")?),
            pair(
                "min_group",
                &survey
                    .get("min_group")
                    .and_then(Value::as_integer)
                    .unwrap_or(3)
                    .to_string(),
            ),
        ];
        let id = run.command(&creator, "surveys.create", None, &head).await?;
        let mut sheets: Vec<Vec<(String, String)>> =
            vec![Vec::new(); list(survey, "respondents").len()];
        for q in list(survey, "questions") {
            let q = q.as_table().ok_or_else(damaged)?;
            let added = run
                .command(
                    &creator,
                    "surveys.question.add",
                    Some(&id),
                    &question_args(q)?,
                )
                .await?;
            let bare = added.trim_start_matches("urn:uuid:");
            for (sheet, a) in sheets.iter_mut().zip(list(q, "answers")) {
                let a = a.as_str().ok_or_else(damaged)?;
                if a != "-" {
                    sheet.push((
                        format!("answer.{bare}.1.{}", text(q, "part")?),
                        a.to_owned(),
                    ));
                }
            }
        }
        run.command(&creator, "surveys.publish", Some(&id), &[])
            .await?;
        for (person, sheet) in list(survey, "respondents").iter().zip(&sheets) {
            let who = context(person.as_str().ok_or_else(damaged)?, Actor::Person)?;
            run.command(&who, "surveys.response.submit", Some(&id), sheet)
                .await?;
        }
        run.command(&creator, "surveys.close", Some(&id), &[])
            .await?;
        made.push(id);
    }
    Ok(made)
}
