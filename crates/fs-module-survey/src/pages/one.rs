//! One survey as a whole: its name, state, way in and its questions in order, read only.
//!
//! Pattern: Adapter (Projection) – the questions are the repeated channel `fields`, one value per question, under the path
//! `question`.

use fs_interfaces::module::{Context, Page, RecordView, Refusal, RightsRules, Value};

use super::scope::{creator_only, survey_of};
use crate::store::{Store, layer, question_titles, survey};

pub(super) async fn page(
    store: &Store,
    who: &Context,
    rules: &dyn RightsRules,
    scope: &str,
) -> Result<Page, Refusal> {
    let id = survey_of(scope)?;
    creator_only(who, rules, scope)?;
    let c = store.layer().begin().await.map_err(layer)?;
    let read = async {
        let row = survey(&c, id).await?;
        Ok((row, question_titles(&c, id).await?))
    }
    .await;
    c.finish(Ok(())).await.map_err(layer)?;
    let (row, titles) = read?;
    let mut view = RecordView::default();
    scope.clone_into(&mut view.id);
    view.values = vec![
        Value::new("name", &row.name),
        Value::new("state", row.state.word()),
        Value::new("way", &row.way),
    ];
    view.values
        .extend(titles.iter().map(|t| Value::new("question", t)));
    view.may = row.state.offers().iter().map(|k| (*k).to_owned()).collect();
    let mut page = Page::default();
    page.records = vec![view];
    page.total = Some(1);
    Ok(page)
}
