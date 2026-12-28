//! The list of surveys, newest first.
//!
//! Pattern: Query Object over the Repository; what may be seen is the `RightsRules` handed in. A survey with ANY hidden field
//! is left out whole, and nothing counts what was left out: no total, and the cursor is a survey that was shown.

use fs_interfaces::module::{Context, Page, PageQuery, RecordView, Refusal, RightsRules, Value};
use fs_objects::v5::codec::{id_text, parse_id};

use crate::refuse::bad;
use crate::store::{Store, answered, layer, lines};

const LIMIT: usize = 50;
/// What a page offers on the set.
const MAY_SET: [&str; 1] = ["surveys.create"];

pub(super) async fn page(
    store: &Store,
    who: &Context,
    rules: &dyn RightsRules,
    q: &PageQuery,
) -> Result<Page, Refusal> {
    let limit = match usize::try_from(q.limit).unwrap_or(LIMIT) {
        0 => LIMIT,
        n => n.min(LIMIT),
    };
    let after = match q.cursor.as_str() {
        "" => None,
        c => Some(parse_id(c).ok_or_else(|| bad("cursor-unknown"))?),
    };
    let c = store.layer().begin().await.map_err(layer)?;
    let out = read(&c, who, rules, after, limit).await;
    c.finish(Ok(())).await.map_err(layer)?;
    let mut page = out?;
    page.may = MAY_SET.map(str::to_owned).to_vec();
    Ok(page)
}

async fn read(
    c: &fs_objects::v5::Conn<'_>,
    who: &Context,
    rules: &dyn RightsRules,
    after: Option<fs_types::ObjectId>,
    limit: usize,
) -> Result<Page, Refusal> {
    let mut page = Page::default();
    let mut last = String::new();
    for line in lines(c, after).await? {
        let id = id_text(line.id);
        let record = format!("urn:uuid:{id}");
        if rules.hidden(who, &record, "name").is_some() {
            continue;
        }
        if page.records.len() == limit {
            page.next = last;
            break;
        }
        let mut view = RecordView::default();
        view.id = record;
        view.values = vec![
            Value::new("name", &line.name),
            Value::new("state", line.state.word()),
            Value::new("way", &line.way),
            Value::new("answers", &answered(c, line.id).await?.to_string()),
        ];
        view.may = line
            .state
            .offers()
            .iter()
            .map(|k| (*k).to_owned())
            .collect();
        page.records.push(view);
        last = id;
    }
    Ok(page)
}
