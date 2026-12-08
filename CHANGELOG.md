# Changelog

## 0.0.1 (not released)

- First package (DS-3): the survey, eight question kinds, five answer conditions, the design commands (`survey.update`, `question.update`; dates are counted, not averaged).
- DS-4: the ways in as objects (`named`, `anonymous-open`, `anonymous-once`; `public` refuses), the ballot box over `fs-ballot` (released once, at the close; a survey with a box is not reopened; `survey.widen` refuses until an electorate can grow), `response.submit` / `response.save`, `survey.invite` / `widen` / `allow-ai`, the rights rules (create and answering for every sender, where the door decides; everything else for the creator; `survey.allow-ai` for a person, not a run). `fs-tally` 0.3.0 from its commit until it is in the registry. The database of the DS-3 state is not migrated (nothing is released).
- DS-3 rest: `logic.set` and the stored condition of a question (table `survey_condition`, one row per pair of the contract's flat form); the door takes answers only to questions that are asked and demands a required one only then; `survey.publish` refuses a condition that no longer names an earlier question. `fs-interfaces` 0.5.5 from its commit until it is in the registry. The database of the DS-4 state is not migrated.
- Conditions with parts: `all` / `any` / `one` / `not` from the contract (`register_combinators`), at most 8 levels and 64 nodes as its flat form says; stored rows the makers do not build are `store-damaged`. `fs-interfaces` with CS-2 from its landed commit (`29f1ad39`).
- A question skipped by its condition has no fact: a condition on it is open (`not` does not turn it into a yes); one that was asked and left empty counts as not answered.
- CX-1: "a person themselves" is asked from the contract (`Context::in_person`), no longer read from the context's run field; the rules are unchanged. `fs-interfaces` from its landed commit (`6445ad9a`).
