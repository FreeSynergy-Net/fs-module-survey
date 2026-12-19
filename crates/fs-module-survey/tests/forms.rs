//! The forms through the door: a person lists their surveys, opens one and reads its result; nobody else reads any of it.
//!
//! Pattern: Scenario test over the Abstract Factory `fs_rpc::Maker` and the door `Guarded`.

use capnp::capability::FromClientHook as _;
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::module::Actor;
use fs_module_survey::build;
#[path = "common/sample.rs"]
mod sample;
use fs_module_survey::store::Store;
use fs_rpc::{Caller, FixedActor, PerConnection as _, Start, prepare_data_dir};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference, Utc};
use tokio::task::LocalSet;

type Records = Vec<(String, Vec<(String, String)>)>;

fn person(n: u8) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!("urn:uuid:0190a000-0000-7000-8000-00000000000{n}")).unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

fn current_thread() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

async fn page(c: &form_source::Client, form: &str, kind: &str, scope: &str) -> Option<Records> {
    let mut req = c.page_request();
    req.get().set_form(form);
    req.get().set_scope(scope);
    req.get().set_type(kind);
    let answer = req.send().promise.await.ok()?;
    let mut out = Vec::new();
    for record in answer.get().ok()?.get_page().ok()?.get_records().ok()? {
        let mut values = Vec::new();
        for v in record.get_values().ok()? {
            let (path, text) = (v.get_path().ok()?, v.get_text().ok()?);
            values.push((path.to_string().ok()?, text.to_string().ok()?));
        }
        out.push((record.get_id().ok()?.to_string().ok()?, values));
    }
    Some(out)
}

fn value<'a>(values: &'a [(String, String)], path: &str) -> &'a str {
    values
        .iter()
        .find(|(p, _)| p == path)
        .map_or("", |(_, t)| t.as_str())
}

/// The folder of a module with the sample survey made by person 1, and the id of the survey.
async fn with_sample(dir: &std::path::Path) -> String {
    let data = dir.join("data");
    prepare_data_dir(&data).unwrap();
    let file = data.join("objects.db");
    let store = Store::open(file.to_str().unwrap(), 1_000).await.unwrap();
    let made = sample::load(&store, &person(1), Utc::from_millis(2_000))
        .await
        .unwrap();
    made[0].clone()
}

const ROWS: &str = "rows@1.0.0";
const RECORD: &str = "single-record@1.2.0";

/// The sample is listed, shown with its questions in order, and summed by the rule of the smallest group.
#[test]
fn the_creator_lists_opens_and_reads_the_result() {
    let dir = tempfile::tempdir().unwrap();
    LocalSet::new().block_on(&current_thread(), async {
        let survey = with_sample(dir.path()).await;
        let start =
            Start::new(dir.path().join("data"), FixedActor(Actor::Person)).with_owner(person(1));
        let mut door = build(&start).await.unwrap();
        let c = form_source::Client::new(door.bootstrap(&Caller::new("in-process", None)).hook);

        let list = page(&c, ROWS, "Survey", "").await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].0, survey);
        assert_eq!(value(&list[0].1, "name"), "Summer festival");
        assert_eq!(value(&list[0].1, "state"), "closed");
        assert_eq!(value(&list[0].1, "way"), "anonymous-open");
        assert_eq!(value(&list[0].1, "answers"), "4");

        let one = page(&c, RECORD, "Survey", &survey).await.unwrap();
        let titles: Vec<&str> = one[0]
            .1
            .iter()
            .filter(|(p, _)| p == "question")
            .map(|(_, t)| t.as_str())
            .collect();
        assert_eq!(
            titles,
            [
                "Which day suits you best?",
                "How was the music?",
                "What should we do differently?"
            ]
        );

        let result = page(&c, ROWS, "Result", &survey).await.unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(value(&result[0].1, "summary"), "Saturday: 3; Sunday: 1");
        assert_eq!(value(&result[1].1, "answers"), "3");
        assert_eq!(value(&result[1].1, "mean"), "4.33");
        assert_eq!(
            value(&result[2].1, "summary"),
            "A second stage; More shade; More shade"
        );
        // Nobody who answered is in any value of any form.
        let all = [&list, &one, &result];
        let said = format!("{all:?}");
        assert!(!said.contains("00000000a"), "{said}");
    });
}

/// Another person sees none of it, and the same refusal as for a survey that is not there.
#[test]
fn nobody_else_reads_a_survey_or_its_result() {
    let dir = tempfile::tempdir().unwrap();
    LocalSet::new().block_on(&current_thread(), async {
        let survey = with_sample(dir.path()).await;
        let start =
            Start::new(dir.path().join("data"), FixedActor(Actor::Person)).with_owner(person(2));
        let mut door = build(&start).await.unwrap();
        let c = form_source::Client::new(door.bootstrap(&Caller::new("in-process", None)).hook);
        assert_eq!(page(&c, ROWS, "Survey", "").await.unwrap().len(), 0);
        assert!(page(&c, RECORD, "Survey", &survey).await.is_none());
        assert!(page(&c, ROWS, "Result", &survey).await.is_none());
        let gone = "urn:uuid:0190a000-0000-7000-8000-0000000000ff";
        assert!(page(&c, ROWS, "Result", gone).await.is_none());
    });
}

/// A form this module does not draw, or a type it does not know, is refused.
#[test]
fn an_unknown_form_or_type_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    LocalSet::new().block_on(&current_thread(), async {
        let survey = with_sample(dir.path()).await;
        let start =
            Start::new(dir.path().join("data"), FixedActor(Actor::Person)).with_owner(person(1));
        let mut door = build(&start).await.unwrap();
        let c = form_source::Client::new(door.bootstrap(&Caller::new("in-process", None)).hook);
        assert!(page(&c, "tiles@1.0.0", "Survey", "").await.is_none());
        assert!(page(&c, ROWS, "Decision", "").await.is_none());
        assert!(
            page(&c, ROWS, "Survey", &survey).await.is_none(),
            "the list has no scopes"
        );
    });
}
