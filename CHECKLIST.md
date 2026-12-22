# Checklist: fs-module-survey

What is left to complete THIS repo. Tick the existing line in the same commit that does the work.

- [x] 2026-12-14 Command keys follow the contract-word rule (`survey.question.*`, `survey.logic.set`, `survey.response.*`; branch `unreviewed/sv-keys`).
- [x] 2026-12-14 Forms file `catalog/forms.json`: survey list (`rows@1.0.0`), one survey with its questions (`single-record@1.2.0`) and its result (`rows@1.0.0`, type `Result`), served behind the door with a sample survey (branch `unreviewed/sv-forms`).
- [ ] Forms still missing: survey designer (add and move questions) and the answer form for people who answer. They need a rule of who may SEE an open survey (today reading is the creator only) and a form for entering a value; ask fs-kernel-forms whether `fields-in-groups` or a new form fits, never invent a form name here.
- [ ] Ports of the served module: the person module must bring `Marking` (who is an AI) and `Delivery` (tokens to people) before answering works for real; until then every answer counts as an AI and no token is issued.
- [ ] Question kind next to the title in the one-survey form: `single-record` carries one text per question, so the kind and the options are not shown yet; a later minor of the form or a rows form of the questions.
- [x] 2026-12-19 Keys commit in fs-kernel-interfaces 0.7.1 (fs-kernel-interfaces maintainers), so the contract names the `survey.*` keys (the 20 keys are in 0.7.1 and in 0.7.9).
- [x] 2026-12-19 Release the served module only after the keys commit above: the service crate `fs-survey-service` and the release caller exist (branch `unreviewed/survey-service`); the tag is the advisors' row.
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [x] Tag only after fs-tally is in the registry and pinned here (the pin card below): `fs-tally 0.4` is served and pinned (2026-12-15).
- [ ] Program `fs-surveys` (repo FreeSynergy-Net/fs-surveys) depends on this module; keep both in step.
- [x] Remove the dev `[patch]` block of the root `Cargo.toml` and take the registry versions once the 0.7.0 crates are published (2026-12-15; the package version bump to 0.7.0 is not done, the tag is 0.0.1).
- [ ] After CN-1 (platform connections): publish a survey as a platform poll (`PollMirror`) and take totals or ballots back the way the survey itself works: an anonymous survey goes only to an anonymous platform poll, and its totals come back in a separate lane, never joined to a person (CONTRACT-connection.md P2).
- [ ] AI floors as tests in this module (carried over from the old fs-forms-core security tests `ai_gate`, `ai_permission`, `ai_anonymous`, `ai_apart`; only `tests/anonymity.rs` exists today): an AI never answers a survey, never sees the answers of an anonymous survey, never acts for a person; the floors are enforced in the module and the tests fail if one is weakened.
- [ ] FULL review and mutation tests of fs-module-survey (rights, anonymity lanes, ballot box) before V1.
- [ ] The person module has a client of its own on the 0.9 line: `fs-person-service` 0.7 still pulls `fs-rpc` 0.7 next to 0.9 (owner source only); drop the second copy when the person service moves to 0.9.
- [ ] 23.12. Gaps of the dead program core `fs-forms-core` (deleted in fs-kernel-forms, branch unreviewed/c12-delete-forms-core, so these are module lines now; keyword scan 23.12.: none of them is in this module): CSV export of results with protection against spreadsheet formulas (a cell starting with `=`, `+`, `-`, `@` is neutralised), as an export format at the edge (the old `csv.rs` and its review tests)
- [ ] 23.12. Sensitive surveys: the DPV data categories of a survey, and refusal to open a sensitive survey on an unencrypted store (the old `sensitive` tests)
- [ ] 23.12. Response patterns and signals (the old `check/patterns.rs`) shown beside the results of an OPEN survey, never naming a person of an anonymous one
- [ ] 23.12. A group lookup port (`GroupLookup`): who belongs to the group a survey is addressed to, read through the group module, no copy of the member list
- [ ] 23.12. The feed of a survey (`Subscription`, `SurveyListener`, `SurveyFeed`): events of new answers and closing for listeners, with `sees` per record on every path
- [ ] 23.12. One lock per survey from read to save, shared by every clone of the handle (the old race tests): two answers at the same time never lose one
