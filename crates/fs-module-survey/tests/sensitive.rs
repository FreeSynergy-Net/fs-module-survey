//! Sensitive surveys (DS-8, the module's equivalent of the old core's tests/sensitive.rs): a category on the sensitive list
//! (data: `defaults/sensitive-categories.txt`) is refused while the store is not encrypted; others are not.

#![allow(clippy::result_large_err)]

mod common;

use common::{BOSS, Fx};
use fs_module_survey::sensitive::Sensitive;
use fs_module_survey::store::{Encryption, Store};
use fs_objects::{Cipher, EncryptionKey, StaticKeyProvider};

const HEALTH: &str = "pd:Health";
const CATEGORIES: &str = "SELECT COUNT(*) FROM survey_category";

async fn draft(fx: &Fx) -> String {
    let args = [("name", "Health check"), ("way", "anonymous-open")];
    let made = fx.run_as(
        BOSS,
        fs_interfaces::module::Actor::Person,
        "surveys.create",
        None,
        &args,
    );
    made.await.unwrap().record
}

#[tokio::test]
async fn an_unencrypted_store_refuses_a_sensitive_category_and_changes_nothing() {
    let fx = Fx::new().await;
    let s = draft(&fx).await;
    let said = fx
        .run(BOSS, "surveys.classify", &s, &[("category.1", HEALTH)])
        .await;
    assert_eq!(said.unwrap_err().detail(), "encryption-required");
    assert_eq!(fx.count(CATEGORIES).await, 0);
    // one sensitive among several refuses all of them
    let mixed = [("category.1", "club"), ("category.2", HEALTH)];
    assert!(fx.run(BOSS, "surveys.classify", &s, &mixed).await.is_err());
    assert_eq!(fx.count(CATEGORIES).await, 0);
}

/// Categories are free text until the sheet: another spelling of a sensitive name must not get past the check.
#[tokio::test]
async fn other_spellings_of_a_sensitive_name_are_refused_too() {
    let fx = Fx::new().await;
    let s = draft(&fx).await;
    for spelling in [
        "pd:health",
        "dpv:Health",
        "Health",
        " PD:HEALTH ",
        "dpv-pd:Health",
        "HEALTH",
        "https://w3id.org/dpv/pd#Health",
        "http://w3id.org/dpv/pd#health",
        "https://w3id.org/dpv#Health",
    ] {
        let said = fx
            .run(BOSS, "surveys.classify", &s, &[("category.1", spelling)])
            .await;
        assert_eq!(
            said.unwrap_err().detail(),
            "encryption-required",
            "{spelling}"
        );
    }
    assert_eq!(fx.count(CATEGORIES).await, 0);
}

#[tokio::test]
async fn a_category_that_is_not_sensitive_needs_no_encryption() {
    let fx = Fx::new().await;
    let s = draft(&fx).await;
    fx.run(BOSS, "surveys.classify", &s, &[("category.1", "club")])
        .await
        .unwrap();
    assert_eq!(fx.count(CATEGORIES).await, 1);
}

#[tokio::test]
async fn an_encrypted_store_takes_the_sensitive_category_and_reclassifying_replaces_it() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let path = dir.path().join("survey.db");
    let key = EncryptionKey::new(Cipher::Aes256Gcm, vec![7; 32]).unwrap();
    let keys = StaticKeyProvider::new(key);
    let store = Store::open_encrypted(path.to_str().unwrap(), 1_000, &keys, "survey")
        .await
        .unwrap();
    assert_eq!(store.encryption(), Encryption::Key);
    let fx = Fx::on(store);
    let s = draft(&fx).await;
    fx.run(BOSS, "surveys.classify", &s, &[("category.1", HEALTH)])
        .await
        .unwrap();
    let health = "SELECT COUNT(*) FROM survey_category WHERE category = 'pd:Health'";
    assert_eq!(fx.count(health).await, 1);
    fx.run(
        BOSS,
        "surveys.classify",
        &s,
        &[("category.1", "pd:Religion")],
    )
    .await
    .unwrap();
    assert_eq!(fx.count(health).await, 0);
    assert_eq!(fx.count(CATEGORIES).await, 1);
}

#[test]
fn the_list_is_data_comments_are_skipped_names_are_trimmed() {
    let list = Sensitive::parse("# a comment\n\n  pd:Health \npd:Religion\n");
    assert!(
        list.holds("pd:Health")
            && list.holds(" pd:Religion ")
            && list.holds("dpv:health")
            && list.holds(
                "https://w3id.org/dpv/pd#Pd:Health"
                    .replace("Pd:", "")
                    .as_str()
            )
    );
    assert!(!list.holds("# a comment") && !list.holds("club"));
    assert!(Sensitive::shipped().holds(HEALTH));
}
