//! The `survey_` tables.
//!
//! Pattern: Registry – the module reports its table family once; one `Create` step.

use fs_objects::v5::Step;
use fs_objects::v5::registry::Domain;
use fs_objects::v5::spec::{
    Col,
    Logical::{Bool, Enum, FreeText, Int, Ref, Text, Utc},
    Table,
};

use super::tables_box::{BOX, INVITED, RESPONSE, TOKEN};
use crate::state::STATES;

/// The survey; id, name and owner are in the envelope too.
pub(crate) const SURVEY: Table = Table {
    name: "survey_survey",
    cols: &[
        Col::req("id", Ref),
        Col::req("name", FreeText),
        Col::req("way", Text),
        Col::req("min_group", Int),
        Col::opt("admits", Text),
        Col::req("state", Enum(STATES)),
        Col::req("created", Utc),
        Col::req("updated", Utc),
        Col::req("ai_allowed", Bool),
        Col::req("ai_locked", Bool),
        Col::req("admits_locked", Bool),
        Col::req("stage", Int),
    ],
    constraints: &[
        "PRIMARY KEY (id)",
        "FOREIGN KEY (id) REFERENCES objects(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

/// One question.
pub(crate) const QUESTION: Table = Table {
    name: "survey_question",
    cols: &[
        Col::req("id", Ref),
        Col::req("survey", Ref),
        Col::req("position", Int),
        Col::req("kind", Text),
        Col::req("title", FreeText),
        Col::req("required", Bool),
        Col::opt("low", Int),
        Col::opt("high", Int),
    ],
    constraints: &[
        "PRIMARY KEY (id)",
        "FOREIGN KEY (survey) REFERENCES survey_survey(id) ON DELETE CASCADE",
    ],
    indexes: &[
        "CREATE INDEX IF NOT EXISTS survey_question_of ON survey_question (survey, position)",
    ],
};

/// One option of a question.
pub(crate) const OPTION: Table = Table {
    name: "survey_option",
    cols: &[
        Col::req("question", Ref),
        Col::req("position", Int),
        Col::req("choice", Text),
        Col::req("label", FreeText),
    ],
    constraints: &[
        "PRIMARY KEY (question, choice)",
        "FOREIGN KEY (question) REFERENCES survey_question(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

/// One pair of the stored condition of a question (the contract's flat form, empty prefix).
pub(crate) const CONDITION: Table = Table {
    name: "survey_condition",
    cols: &[
        Col::req("owner", Ref),
        Col::req("path", Text),
        Col::req("text", FreeText),
    ],
    constraints: &[
        "PRIMARY KEY (owner, path)",
        "FOREIGN KEY (owner) REFERENCES survey_question(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

/// The categories of a survey.
pub(crate) const CATEGORY: Table = Table {
    name: "survey_category",
    cols: &[Col::req("survey", Ref), Col::req("category", FreeText)],
    constraints: &[
        "PRIMARY KEY (survey, category)",
        "FOREIGN KEY (survey) REFERENCES survey_survey(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

/// One mark of the answer of a kept person.
pub(crate) const ANSWER_MARK: Table = Table {
    name: "survey_answer_mark",
    cols: &[
        Col::req("response", Ref),
        Col::req("question", Ref),
        Col::req("position", Int),
        Col::opt("choice", Text),
        Col::opt("weight", Int),
        Col::opt("text", FreeText),
    ],
    constraints: &[
        "PRIMARY KEY (response, question, position)",
        "FOREIGN KEY (question) REFERENCES survey_question(id) ON DELETE CASCADE",
        "FOREIGN KEY (response) REFERENCES survey_response(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

const STEP1: [Table; 10] = [
    SURVEY,
    QUESTION,
    OPTION,
    CONDITION,
    CATEGORY,
    RESPONSE,
    ANSWER_MARK,
    BOX,
    TOKEN,
    INVITED,
];

/// The domain of the module `survey`.
pub const DOMAIN: Domain = Domain::new(
    "survey",
    "survey: surveys, their questions and answers",
    &STEP1,
    &[Step::Create(&STEP1)],
);
