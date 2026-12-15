//! The ballot box in typed rows. The rules of the box are `fs-ballot`'s `Lane`: a sheet enters at a random place, a batch
//! leaves shuffled and only with at least the smallest group. No row holds a person, a time or a token.
//!
//! Pattern: Repository over the Aggregate `Lane`. The pending rows of a lane are rewritten in the lane's order at every
//! sheet, with new random sheet ids, so neither the row order nor an id says who came when.

use fs_ballot::Lane;
use fs_interfaces::module::Refusal;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{
    get_id, get_int, get_opt_int, get_opt_text, id_value, int, opt_int, opt_text, text,
};
use fs_types::ObjectId;

use super::layer;
use super::tables_box::BOX;
use crate::kind::{Answer, Mark};
use crate::way::Class;

/// One answer sheet: `(question id, answer)` in the order of the questions.
pub type Sheet = Vec<(String, Answer)>;

fn lost() -> Refusal {
    Refusal::from_wire("unavailable", 503, "store-unavailable", None)
}

fn random_id() -> Result<ObjectId, Refusal> {
    let mut bytes = [0_u8; 16];
    fs_ballot::random::fill(&mut bytes).map_err(|_| lost())?;
    Ok(ObjectId(bytes))
}

const COLUMNS: &str = "sheet, batch, stage, question, choice, weight, text";

/// The sheets of one lane that satisfy `which`, with batch and stage.
async fn sheets(
    c: &Conn<'_>,
    survey: ObjectId,
    class: Class,
    which: &str,
) -> Result<Vec<(Option<i64>, Option<i64>, Sheet)>, Refusal> {
    let sql = format!(
        "SELECT {COLUMNS} FROM survey_box WHERE survey = ? AND class = ? AND {which} ORDER BY rowid"
    );
    let rows = c
        .query(&sql, vec![id_value(survey), text(class.word())])
        .await
        .map_err(layer)?;
    let mut out: Vec<(Option<i64>, Option<i64>, Sheet)> = Vec::new();
    let mut last = None;
    for r in &rows {
        let sheet = get_id(r, 0).map_err(layer)?;
        if last != Some(sheet) {
            last = Some(sheet);
            let batch = get_opt_int(r, 1).map_err(layer)?;
            out.push((batch, get_opt_int(r, 2).map_err(layer)?, Vec::new()));
        }
        let Some(question) = get_opt_text(r, 3).map_err(layer)? else {
            continue; // the line that says "this sheet exists"
        };
        let weight = get_opt_int(r, 5).map_err(layer)?;
        let mark = Mark::new(
            get_opt_text(r, 4).map_err(layer)?.as_deref(),
            weight.and_then(|w| i32::try_from(w).ok()),
            get_opt_text(r, 6).map_err(layer)?.as_deref(),
        );
        let Some((_, _, lines)) = out.last_mut() else {
            return Err(lost());
        };
        match lines.last_mut() {
            Some((q, answer)) if *q == question => answer.0.push(mark),
            _ => lines.push((question, Answer(vec![mark]))),
        }
    }
    Ok(out)
}

async fn write(
    c: &Conn<'_>,
    survey: ObjectId,
    class: Class,
    released: Option<(i64, u16)>,
    sheet: &Sheet,
) -> Result<(), Refusal> {
    let id = random_id()?;
    let mut lines: Vec<(Option<&str>, Option<&Mark>)> = vec![(None, None)];
    for (question, answer) in sheet {
        lines.extend(answer.0.iter().map(|m| (Some(question.as_str()), Some(m))));
    }
    for (line, (question, mark)) in (0_i64..).zip(lines) {
        let row = vec![
            id_value(id),
            int(line),
            id_value(survey),
            text(class.word()),
            opt_int(released.map(|r| r.0)),
            opt_int(released.map(|r| i64::from(r.1))),
            opt_text(question),
            opt_text(mark.and_then(|m| m.option.as_deref())),
            opt_int(mark.and_then(|m| m.weight.map(i64::from))),
            opt_text(mark.and_then(|m| m.text.as_deref())),
        ];
        c.insert(&BOX, row).await.map_err(layer)?;
    }
    Ok(())
}

async fn pending(c: &Conn<'_>, survey: ObjectId, class: Class) -> Result<Lane<Sheet>, Refusal> {
    let mut lane = Lane::new();
    for (_, _, sheet) in sheets(c, survey, class, "batch IS NULL").await? {
        lane.add_ballot(sheet).map_err(|_| lost())?;
    }
    Ok(lane)
}

async fn clear_pending(c: &Conn<'_>, survey: ObjectId, class: Class) -> Result<(), Refusal> {
    let sql = "DELETE FROM survey_box WHERE survey = ? AND class = ? AND batch IS NULL";
    c.exec(sql, vec![id_value(survey), text(class.word())])
        .await
        .map_err(layer)?;
    Ok(())
}

/// Put a sheet into the lane of its class.
pub(crate) async fn add(
    c: &Conn<'_>,
    survey: ObjectId,
    class: Class,
    sheet: Sheet,
) -> Result<(), Refusal> {
    let mut lane = pending(c, survey, class).await?;
    lane.add_ballot(sheet).map_err(|_| lost())?;
    clear_pending(c, survey, class).await?;
    for sheet in lane.pending() {
        write(c, survey, class, None, sheet).await?;
    }
    Ok(())
}

/// Release each lane on its own, if it holds at least `min_group` pending sheets; a smaller rest stays.
pub(crate) async fn release(
    c: &Conn<'_>,
    survey: ObjectId,
    stage: u16,
    min_group: u16,
) -> Result<(), Refusal> {
    for class in [Class::Person, Class::Ai] {
        let mut lane = pending(c, survey, class).await?;
        if lane.release(stage, min_group).map_err(|_| lost())? == 0 {
            continue;
        }
        let sql = "SELECT COALESCE(MAX(batch), 0) FROM survey_box WHERE survey = ?";
        let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
        let batch = get_int(rows.first().ok_or_else(lost)?, 0).map_err(layer)? + 1;
        clear_pending(c, survey, class).await?;
        for sheet in lane.batches().iter().flat_map(fs_ballot::Batch::ballots) {
            write(c, survey, class, Some((batch, stage)), sheet).await?;
        }
    }
    Ok(())
}

/// The released sheets of one lane as `(stage, sheet)`. Reading never releases.
///
/// # Errors
/// `unavailable`.
pub async fn released(
    c: &Conn<'_>,
    survey: ObjectId,
    class: Class,
) -> Result<Vec<(i64, Sheet)>, Refusal> {
    let all = sheets(c, survey, class, "batch IS NOT NULL").await?;
    Ok(all
        .into_iter()
        .map(|(_, stage, sheet)| (stage.unwrap_or_default(), sheet))
        .collect())
}

/// How many sheets of one lane are held back: a count, never the sheets.
///
/// # Errors
/// `unavailable`.
pub async fn held_back(c: &Conn<'_>, survey: ObjectId, class: Class) -> Result<usize, Refusal> {
    let sql = "SELECT COUNT(*) FROM survey_box WHERE survey = ? AND class = ? AND batch IS NULL \
               AND line = 0";
    let rows = c
        .query(sql, vec![id_value(survey), text(class.word())])
        .await
        .map_err(layer)?;
    let n = get_int(rows.first().ok_or_else(lost)?, 0).map_err(layer)?;
    usize::try_from(n).map_err(|_| lost())
}
