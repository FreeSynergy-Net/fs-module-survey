//! The files of `catalog/` agree with the code: the copies inside the crate, the forms with the catalog of forms of the contract,
//! the words with the labels in both languages, the sample with the file the crate ships.
//!
//! Pattern: Contract test – the files are the declaration, `fs_interfaces` the contract.

use std::collections::BTreeSet;
use std::path::Path;

use fs_interfaces::forms::find_key;
use serde_json::Value;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");
const FORMS: &str = include_str!("../../../catalog/forms.json");
const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

/// The copies inside the crate (what the package ships) are `catalog/` byte for byte.
#[test]
fn the_copies_in_the_crate_are_the_catalog() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let outer = std::fs::read_dir(root.join("../../catalog"))
        .unwrap()
        .count();
    assert_eq!(std::fs::read_dir(root.join("data")).unwrap().count(), outer);
    for name in [
        "commands.json",
        "forms.json",
        "sample.toml",
        "settings.toml",
    ] {
        let (a, b) = (
            root.join("../../catalog").join(name),
            root.join("data").join(name),
        );
        assert!(
            std::fs::read(a).unwrap() == std::fs::read(b).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn the_forms_are_forms_of_the_contract_and_map_their_required_channels() {
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    for f in forms.as_array().unwrap() {
        let key = format!(
            "{}@{}",
            f["name"].as_str().unwrap(),
            f["version"].as_str().unwrap()
        );
        let form = find_key(&key).unwrap_or_else(|| panic!("{key} is no form of the catalog"));
        for name in f["map"].as_object().unwrap().keys() {
            assert!(
                form.channel(name).is_some(),
                "{key}: `{name}` is no channel"
            );
        }
        for c in form.required() {
            assert!(
                f["map"].get(&c.name).is_some(),
                "{key}: `{}` is not mapped",
                c.name
            );
        }
    }
}

fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once(" = "))
        .inspect(|(id, word)| assert!(!word.trim().is_empty(), "empty text for {id}"))
        .map(|(id, _)| id.to_owned())
        .collect()
}

/// Every label of the commands and every word of the forms has a text in both languages, and no text is left over.
#[test]
fn the_words_pair_up_and_cover_every_label() {
    let root: Value = serde_json::from_str(COMMANDS).unwrap();
    let mut labels = BTreeSet::from(["survey".to_owned()]);
    for c in root["commands"].as_array().unwrap() {
        labels.extend(c["label"].as_str().map(str::to_owned));
        labels.extend(c["help"]["text"].as_str().map(str::to_owned));
        for p in c["params"].as_array().into_iter().flatten() {
            labels.extend(p["label"].as_str().map(str::to_owned));
        }
    }
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    for f in forms.as_array().unwrap() {
        for field in f["fields"].as_object().unwrap().keys() {
            labels.insert(format!("surveys.field.{field}"));
        }
    }
    for (language, text) in [("en", EN), ("de", DE)] {
        let words = ids(text);
        assert_eq!(
            labels.difference(&words).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: missing"
        );
        assert_eq!(
            words.difference(&labels).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: left over"
        );
    }
}

/// The sample is the shape the loader reads: a survey, questions of three kinds, one answer per respondent for each question.
#[test]
fn the_sample_has_three_kinds_and_an_answer_for_every_respondent() {
    let file: toml::Table = toml::from_str(include_str!("../../../catalog/sample.toml")).unwrap();
    let survey = file["surveys"][0].as_table().unwrap();
    let people = survey["respondents"].as_array().unwrap().len();
    let questions = survey["questions"].as_array().unwrap();
    let kinds: BTreeSet<&str> = questions
        .iter()
        .map(|q| q["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds.len(), 3);
    for q in questions {
        assert_eq!(q["answers"].as_array().unwrap().len(), people);
    }
}

const SHEET: &str = include_str!("../../../commands.toml");

/// The sheet declares natives only: no kind with generic words, so no generic create or update can change the `way`, the `state` or
/// the group floor of a survey (the floor of the anonymous ways lives in the natives; a generic word would go around it).
#[test]
fn the_sheet_has_no_generic_word() {
    // the PARSED sheet has no `kinds` key at all (a line search would miss an inline `kinds = [...]`, a dotted key or a quoted key)
    let parsed: toml::Table = toml::from_str(SHEET).unwrap();
    assert!(
        !parsed.contains_key("kinds"),
        "commands.toml names a kind: a generic word could bypass the floor of the anonymous ways"
    );
    // and every word the sheet declares is in the catalog the crate embeds, in the same order
    let sheet: Vec<&str> = SHEET
        .lines()
        .filter_map(|l| l.strip_prefix("capability = \""))
        .filter_map(|l| l.strip_suffix('"'))
        .collect();
    let root: Value = serde_json::from_str(COMMANDS).unwrap();
    let catalog: Vec<&str> = root["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["capability"].as_str())
        .collect();
    assert_eq!(sheet, catalog);
    assert_eq!(sheet.len(), 20);
}
