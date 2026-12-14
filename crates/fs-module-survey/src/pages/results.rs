//! The result of one survey: one row per question and lane (people; AIs only when they answered).
//!
//! Pattern: Adapter (Projection) over the totals of the question kinds. SECURITY: only what the rule of the smallest group
//! released is counted (the box never opens early, reading never releases); a named survey, which promises no anonymity,
//! counts its submitted sheets. No row holds a person, a time or a token; the order of the texts says nothing.

use fs_interfaces::module::{Context, Page, RecordView, Refusal, RightsRules, Value};
use fs_types::ObjectId;

use super::said;
use super::scope::{creator_only, survey_of};
use crate::kind::{Answer, Question, QuestionSummary, standard};
use crate::store::boxed::{Sheet, released};
use crate::store::{Store, layer, named_sheets, questions, survey};
use crate::way::{self, Class};

/// The answer of one sheet to a question; no line = not asked, not answered.
fn answer_of(sheet: &Sheet, q: &Question) -> Answer {
    sheet
        .iter()
        .find(|(id, _)| *id == q.id)
        .map(|(_, a)| a.clone())
        .unwrap_or_default()
}

async fn sheets(
    c: &fs_objects::v5::Conn<'_>,
    id: ObjectId,
    class: Class,
    named: bool,
) -> Result<Vec<Sheet>, Refusal> {
    if named {
        named_sheets(c, id, class).await
    } else {
        Ok(released(c, id, class)
            .await?
            .into_iter()
            .map(|(_, sheet)| sheet)
            .collect())
    }
}

fn row(q: &Question, class: Class, s: &QuestionSummary) -> RecordView {
    let mut view = RecordView::default();
    view.id = match class {
        Class::Person => format!("urn:uuid:{}", q.id),
        Class::Ai => format!("urn:uuid:{}#ai", q.id),
    };
    view.values = vec![
        Value::new("title", &q.title),
        Value::new("kind", &q.kind),
        Value::new("class", class.word()),
        Value::new("answers", &s.answers.to_string()),
        Value::new("summary", &said::cell(q, s)),
    ];
    if let Some(mean) = s.mean {
        view.values.push(Value::new("mean", &format!("{mean:.2}")));
    }
    view
}

pub(super) async fn page(
    store: &Store,
    who: &Context,
    rules: &dyn RightsRules,
    scope: &str,
) -> Result<Page, Refusal> {
    let id = survey_of(scope)?;
    creator_only(who, rules, scope)?;
    let kinds = standard();
    let c = store.layer().begin().await.map_err(layer)?;
    let read = async {
        let way = survey(&c, id).await?.way;
        let named = way::standard()
            .get(&way)
            .is_some_and(|w| w.floor().is_none());
        let all = questions(&c, id).await?;
        let lanes = [
            (Class::Person, sheets(&c, id, Class::Person, named).await?),
            (Class::Ai, sheets(&c, id, Class::Ai, named).await?),
        ];
        Ok::<_, Refusal>((all, lanes))
    }
    .await;
    c.finish(Ok(())).await.map_err(layer)?;
    let (all, lanes) = read?;
    let mut page = Page::default();
    for q in &all {
        let Some(kind) = kinds.get(&q.kind) else {
            continue;
        };
        for (class, sheets) in &lanes {
            if *class == Class::Ai && sheets.is_empty() {
                continue;
            }
            let given: Vec<Answer> = sheets.iter().map(|s| answer_of(s, q)).collect();
            let shown = !sheets.is_empty();
            page.records
                .push(row(q, *class, &kind.summarize(q, &given, shown)));
        }
    }
    Ok(page)
}
