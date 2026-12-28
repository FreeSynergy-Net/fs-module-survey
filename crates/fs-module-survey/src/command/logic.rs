//! `survey.logic.set` – when a question is asked; draft only.
//!
//! Pattern: Command. The record is the question; the arguments are the contract's flat form below `condition.`; no
//! argument at all takes the condition away.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{ConditionSpec, Stamped};
use fs_objects::v5::Conn;
use fs_objects::v5::codec::id_text;
use fs_types::ObjectId;

use super::args::Args;
use super::question::of_record;
use super::unit::Script;
use crate::condition::well_made;
use crate::kind::standard;
use crate::refuse::not_found;
use crate::store::{put_condition, questions};

pub(super) struct Set;
impl Script for Set {
    const KEY: &'static str = "surveys.logic.set";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let (survey, id) = of_record(c, sent).await?;
        Args::of(sent, |n| n.starts_with("condition."))?;
        let spec = ConditionSpec::from_args("condition", &sent.command().what.args)?;
        if let Some(spec) = &spec {
            let all = questions(c, survey).await?;
            let own = id_text(id);
            let at = all.iter().position(|q| q.id == own);
            well_made(spec, &all[..at.ok_or_else(not_found)?], &standard())?;
        }
        put_condition(c, id, spec.as_ref()).await?;
        Ok(id)
    }
}
