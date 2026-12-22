# Checklist: fs-module-survey

What is left to complete THIS repo. Tick the existing line in the same commit that does the work.

- [x] 2026-12-14 Command keys follow the contract-word rule (`survey.question.*`, `survey.logic.set`, `survey.response.*`; branch `unreviewed/sv-keys`).
- [x] 2026-12-14 Forms file `catalog/forms.json`: survey list (`rows@1.0.0`), one survey with its questions (`single-record@1.2.0`) and its result (`rows@1.0.0`, type `Result`), served behind the door with a sample survey (branch `unreviewed/sv-forms`).
- [x] 2026-12-23 DS-8 races: tests/races.rs (one token = one answer when sent twice at once; one response per person; answer and close at the same moment agree).
- [x] 2026-12-23 DS-8 sensitive: categories on the sensitive list (`defaults/sensitive-categories.txt`, data) are refused with `encryption-required` while the store is not encrypted (`Store::open_encrypted`, `is_encrypted`); tests/sensitive.rs.
- [ ] 2026-12-23 The program's store is opened WITHOUT a key (`maker.rs` uses `Store::open`), so every sensitive category is refused in production until the key source (vault) is wired: open the file through `Store::open_encrypted` once the host gives a `KeyProvider`.
- [ ] 2026-12-23 PARSE categories once at the edge into a category object from the DPV vocabulary (§7a.7; a name that does not parse, e.g. "Helth", is refused at create/classify, never stored as text; `Sensitive::holds` then compares objects). Today the minimum is in: `Sensitive` compares a normalised form (ASCII-lowercase, prefix `pd:`/`dpv:`/`dpv-pd:` dropped), tests/sensitive.rs other_spellings...; the parser needs the full DPV category list as data (the sheet's choice list) and ends the free-text categories ("club" in tests/commands.rs).
- [ ] 2026-12-23 Check each name of `defaults/sensitive-categories.txt` against the DPV release in use; unknown names are to be refused when the categories become a choice list of the survey sheet.
- [ ] 2026-12-23 DS-8 G1 export: kit rows written and pending in tests/export_pending.rs (formula protection, people/AI apart, floor, anonymous export); real once the survey sheet and the CSV format package (host `records.exchange`) exist.
- [ ] 2026-12-23 DS-8 G3 Patterns/Signals beside open results (old core): dropped unless a program shows it; G4 group lookup: the module has no GroupLookup port, the audience comes with the door's context; confirm at the sheet conversion; G5 change feed (`core.rs` feed): becomes the host's feed set (Observable facet) at the conversion.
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
- [ ] FULL review and mutation tests of fs-module-survey (rights, anonymity lanes, ballot box) before V1.
- [ ] The person module has a client of its own on the 0.9 line: `fs-person-service` 0.7 still pulls `fs-rpc` 0.7 next to 0.9 (owner source only); drop the second copy when the person service moves to 0.9.
