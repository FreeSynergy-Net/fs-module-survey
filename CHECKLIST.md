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
- [ ] FULL review and mutation tests of fs-module-survey (rights, anonymity lanes, ballot box) before V1.
- [ ] The person module has a client of its own on the 0.9 line: `fs-person-service` 0.7 still pulls `fs-rpc` 0.7 next to 0.9 (owner source only); drop the second copy when the person service moves to 0.9.
- [ ] 21.12. Anonymity and security tests · A named person can never be read back from an anonymous box; a batch below the smallest group is never released; batches are released only at close and at widen; full review before release
- [ ] 21.12. Ballot box glue and module wiring · Module keeps only the ballot input and output glue and the model, and uses the ballot library
- [ ] 21.12. Conditions from the object model · Show-if conditions use the existing condition objects and five leaf makers; the old operator enum and interpret module go
- [ ] 21.12. Decision: in-person helper and calls to the survey conditions after the CX-1 landing (interfaces 71a24137 on main) · open
- [ ] 21.12. Forms for a survey designer and for answering
- [ ] 21.12. Full review and mutation tests of survey rights · Full review and mutation tests of the survey module (rights, anonymity lanes, ballot box) before V1
- [ ] 21.12. Logic-set (conditions) for survey: asked answers and combinators; the cut for combinator lines to rule out lost rows and the "not" case with skipped questions · open
- [ ] 21.12. Look for an open standard for group decisions · No open standard was found for group decisions; the look is the first step of the interfaces package DS-2
- [ ] 21.12. New module fs-module-survey (ask and collect) · Part of the decisions and surveys cut; programs fs-surveys and fs-decisions become descriptions only.
- [ ] 21.12. Participation as objects · Named, anonymous-open and anonymous-once are objects; public is not built and stays refused; the big match in the submit code goes
- [ ] 21.12. Person ports Marking and Delivery
- [ ] 21.12. Publish surveys as platform polls · After the platform connections step: publish a survey as a platform poll and take totals back in a separate lane, never joined to a person; an anonymous survey goes only to an anonymous poll
- [ ] 21.12. Question for the decider: should broken question conditions be refused at question.move, remove and update · Today only survey.publish refuses. (decision needed)
- [ ] 21.12. Question kind shown in survey form · The kind and options of each question are not shown in the one-survey form yet; needs a later form version or a rows form of the questions
- [ ] 21.12. Question kinds as a registry of objects · A question-kind trait with design check, answer check, summary, ballot, export cell and AS2 shape; the answer enum stops being matched in nine places
- [ ] 21.12. README still says not released · the README says not released although the module has releases
- [ ] 21.12. Survey marking adapter over person facts · the marking adapter reads the person facts command (agent yes, no or unknown; supervised); the shape was decided: a typed mark, a fail-closed unknown, a client in the person module
- [ ] 21.12. Survey module split (DS-0 to DS-8): the survey logic moves out of fs-forms-core in fs-kernel-forms into this module; the ballot stays four forms with an evidence table, and the procedure checks itself; lib fs-lib-tally stays
- [ ] 21.12. Survey service crate · Build the survey service on the service kit serving the module's commands and forms, as release kind module with first module package
