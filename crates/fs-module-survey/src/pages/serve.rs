//! Which form a read asks for, and the one place that answers it.
//!
//! Pattern: Specification – `PageQuery::pick` is the ONE rule which entry of `catalog/forms.json` answers.

use super::{list, one, results};
use crate::store::Store;
use fs_interfaces::module::{
    AnsweredType, Context, Page, PageQuery, Refusal, RightsRules, ServedKey, TargetType,
};

/// The list of surveys (scope empty), or the result of one survey (scope = its id); declared as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One survey as a whole (scope = its id); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";

/// Which of its forms an entry of `catalog/forms.json` is.
#[derive(Clone, Copy)]
enum Served {
    /// `rows@1.0` of the type `Survey`: the list.
    List,
    /// `rows@1.0` of the type `Result`: the totals of one survey (scope = its id).
    Results,
    /// `single-record@1.2` of the type `Survey`: one survey.
    One,
}

/// The entries in the order of the declaration: an asker that names no type gets the first entry of the form.
fn entries() -> Vec<(ServedKey, Served)> {
    let entry = |name: &str, form: &str, served| {
        TargetType::parse(name)
            .and_then(|t| ServedKey::new(t, form))
            .map(|key| (key, served))
    };
    [
        entry("Survey", FORM_ROWS, Served::List),
        entry("Result", FORM_ROWS, Served::Results),
        entry("Survey", FORM_RECORD, Served::One),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// One page of the form `q.form`, of what `who` may see.
///
/// # Errors
/// `unknown-form`, `unknown-scope`, `not-found`, a cursor of no page, or the store is unavailable.
pub async fn page(
    store: &Store,
    who: &Context,
    rules: &dyn RightsRules,
    q: &PageQuery,
) -> Result<Page, Refusal> {
    let all = entries();
    let Some((key, served)) = q.pick(all.iter().map(|(key, served)| (key, (key, *served)))) else {
        return Err(Refusal::from_wire(
            "unknown-form",
            404,
            "only rows@1.0.0 and single-record@1.2.0 of the types Survey and Result",
            None,
        ));
    };
    let mut page = match served {
        Served::List if q.scope.is_empty() => list::page(store, who, rules, q).await?,
        Served::List => return Err(Refusal::unknown_scope("the list has no scopes")),
        Served::Results => results::page(store, who, rules, &q.scope).await?,
        Served::One => one::page(store, who, rules, &q.scope).await?,
    };
    page.answered = AnsweredType::of(key);
    Ok(page)
}
