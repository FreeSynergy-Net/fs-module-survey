//! The tables of answering: sheets of people who are kept, the box, tokens, invitations.
//!
//! Pattern: Registry data – part of the one `Create` step. No table holds a token or a person beside a boxed sheet.

use fs_objects::v5::spec::{
    Col,
    Logical::{Bool, FreeText, Int, Ref, Text},
    Table,
};

const OF_SURVEY: &str = "FOREIGN KEY (survey) REFERENCES survey_survey(id) ON DELETE CASCADE";

/// The sheet of a person who stays with it (`named`).
pub(crate) const RESPONSE: Table = Table {
    name: "survey_response",
    cols: &[
        Col::req("id", Ref),
        Col::req("survey", Ref),
        Col::req("person", Text),
        Col::req("class", Text),
        Col::req("submitted", Bool),
        Col::req("stage", Int),
    ],
    constraints: &["PRIMARY KEY (id)", OF_SURVEY],
    indexes: &[
        "CREATE UNIQUE INDEX IF NOT EXISTS survey_response_of ON survey_response (survey, person, submitted)",
    ],
};

/// The ballot box: one line per mark; `batch` empty = held back.
pub(crate) const BOX: Table = Table {
    name: "survey_box",
    cols: &[
        Col::req("sheet", Ref),
        Col::req("line", Int),
        Col::req("survey", Ref),
        Col::req("class", Text),
        Col::opt("batch", Int),
        Col::opt("stage", Int),
        Col::opt("question", Text),
        Col::opt("choice", Text),
        Col::opt("weight", Int),
        Col::opt("text", FreeText),
    ],
    constraints: &["PRIMARY KEY (sheet, line)", OF_SURVEY],
    indexes: &["CREATE INDEX IF NOT EXISTS survey_box_of ON survey_box (survey, class)"],
};

/// The unspent tokens, as hashes.
pub(crate) const TOKEN: Table = Table {
    name: "survey_token",
    cols: &[
        Col::req("survey", Ref),
        Col::req("hash", Text),
        Col::req("class", Text),
    ],
    constraints: &["PRIMARY KEY (survey, hash)", OF_SURVEY],
    indexes: &[],
};

/// Who was invited.
pub(crate) const INVITED: Table = Table {
    name: "survey_invited",
    cols: &[Col::req("survey", Ref), Col::req("person", Text)],
    constraints: &["PRIMARY KEY (survey, person)", OF_SURVEY],
    indexes: &[],
};
