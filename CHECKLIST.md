# Checklist: fs-module-survey

What is left to complete THIS repo. Tick the existing line in the same commit that does the work.

- [x] 2026-12-14 Command keys follow the contract-word rule (`survey.question.*`, `survey.logic.set`, `survey.response.*`; branch `unreviewed/sv-keys`).
- [ ] Forms file `catalog/forms.json`: none exists yet. Needed: survey list, survey designer, answer form, results.
- [ ] Keys commit in fs-kernel-interfaces 0.7.1 (fs-kernel-interfaces maintainers), so the contract names the `survey.*` keys.
- [ ] Serve the module only after the keys commit above.
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [ ] Tag only after fs-tally is in the registry and pinned here (the pin card below).
- [ ] Program `fs-surveys` (repo FreeSynergy-Net/fs-surveys) depends on this module; keep both in step.
