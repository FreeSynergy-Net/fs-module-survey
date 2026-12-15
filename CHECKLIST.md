# Checklist: fs-module-survey

What is left to complete THIS repo. Tick the existing line in the same commit that does the work.

- [x] 2026-12-14 Command keys follow the contract-word rule (`survey.question.*`, `survey.logic.set`, `survey.response.*`; branch `unreviewed/sv-keys`).
- [x] 2026-12-14 Forms file `catalog/forms.json`: survey list (`rows@1.0.0`), one survey with its questions (`single-record@1.2.0`) and its result (`rows@1.0.0`, type `Result`), served behind the door with a sample survey (branch `unreviewed/sv-forms`).
- [ ] Forms still missing: survey designer (add and move questions) and the answer form for people who answer. They need a rule of who may SEE an open survey (today reading is the creator only) and a form for entering a value; ask fs-kernel-forms whether `fields-in-groups` or a new form fits, never invent a form name here.
- [ ] Ports of the served module: the person module must bring `Marking` (who is an AI) and `Delivery` (tokens to people) before answering works for real; until then every answer counts as an AI and no token is issued.
- [ ] Question kind next to the title in the one-survey form: `single-record` carries one text per question, so the kind and the options are not shown yet; a later minor of the form or a rows form of the questions.
- [ ] Keys commit in fs-kernel-interfaces 0.7.1 (fs-kernel-interfaces maintainers), so the contract names the `survey.*` keys.
- [ ] Release the served module only after the keys commit above (it is served from the dev branch already).
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [x] Tag only after fs-tally is in the registry and pinned here (the pin card below): `fs-tally 0.4` is served and pinned (2026-12-15).
- [ ] Program `fs-surveys` (repo FreeSynergy-Net/fs-surveys) depends on this module; keep both in step.
- [x] Remove the dev `[patch]` block of the root `Cargo.toml` and take the registry versions once the 0.7.0 crates are published (2026-12-15; the package version bump to 0.7.0 is not done, the tag is 0.0.1).
- [ ] After CN-1 (platform connections): publish a survey as a platform poll (`PollMirror`) and take totals or ballots back the way the survey itself works: an anonymous survey goes only to an anonymous platform poll, and its totals come back in a separate lane, never joined to a person (CONTRACT-connection.md P2).
- [ ] FULL review and mutation tests of fs-module-survey (rights, anonymity lanes, ballot box) before V1.
