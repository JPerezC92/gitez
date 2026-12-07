# Working analysis — consistency checklist

> Canonical contract for artifacts written by the `incident-workflow` skill. Applied at write-time by the skill's post-write self-verification loop (analysis) and mechanically by `scripts/validate_incident_workflow.ts` (repetitive subset). The script is a helper, not the authority — semantic correctness is the loop's analysis job.

## Validation modes

Run every command from the project root. The validator enforces only the mechanical/repetitive subset; this checklist's evidence analysis remains the agent's responsibility.

- **Fresh scaffold:** run `node .agents/skills/incident-workflow/scripts/validate_incident_workflow.ts <analysis-dir> --scaffold`. It requires the copied `analysis/` structure but intentionally permits template-body fill tokens. The analysis pass verifies `01-identify.md` `Pre` contains this ticket's context; later step bodies are intentionally still template content.
- **Scaffold-only invocation (`… <id> scaffold`):** check mandatory ticket context before creation and populate ticket identity, metadata, symptom summary and identify `Pre` before validation. Perform only creation/header initialization, not the normal identification-result step: matching and discriminator/exclusion evaluation are explicitly not performed, with `identification_verdict` still `pending`, counters unchanged and step gates unchecked. Run both structural and semantic self-verification; exit 0 alone does not establish truthful context. Validation passing here never authorizes identification, hypotheses, queries, or dispatch; the invocation stops after reporting the created set.
- **Completed step:** before advancing completed step `NAME` (`identify`, `investigate`, `synthesize`), run `node .agents/skills/incident-workflow/scripts/validate_incident_workflow.ts <analysis-dir> --step NAME`. That completed step must have no unfilled tokens.
- **Completed working state:** after the `Phase:` header advances, reserve `node .agents/skills/incident-workflow/scripts/validate_incident_workflow.ts <analysis-dir>` for full validation of all completed steps through that header.
- **Pre-close readiness (before collapse):** run `node .agents/skills/incident-workflow/scripts/validate_incident_workflow.ts <ticket-folder> --pre-close`. It is read-only and proves the durable record and complete working set are ready before any deletion.
- **Close-out postcondition (after collapse):** run `node .agents/skills/incident-workflow/scripts/validate_incident_workflow.ts <ticket-folder> --close-out`. It verifies the durable set and confirms the working set is gone.

## analysis/state.md

- Header has the 7 required YAML fields: `Phase`, `SLA-due`, `Updated`, `Hypotheses-outstanding`, `Query-budget`, `identification_verdict`, `Same-query-reruns`; optional `SLA-start` and `SLA-basis` hold evidenced monitoring inputs. Coordination lives in existing Markdown/dispatch. _(required-field presence delegated; evidence is analysis)_
- `Phase` is one of `identify` / `investigate` / `synthesize` and advances only after the previous step's gate passes and the validator exits clean. _(enum delegated)_
- `identification_verdict` is one of `pending` / `exact` / `structural` / `no_match`. _(enum delegated; verdict-vs-register is delegated for cited `P-NNN`/lifecycle consistency and is analysis for discriminator evidence)_
- `Query-budget` is `used/limit` with used less than or equal to the current limit (default 6), or `?/limit` when historical consumption is unknown. A fresh scaffold is `0/6`; exhausted means used equals limit. Unknown consumption is disclosed, blocks affected further execution until the applicable control is established, and is never replaced by an invented total. _(shape delegated; execution authority and evidence are analysis)_
- Other kill-switch counters reflect what was actually consumed: hypotheses ≤ 3 and same-query reruns ≤ 2. _(delegated)_
- `SLA-due` is an evidenced deadline, `unavailable`, or `not_applicable`; disclose the reason and monitoring limitation. Elapsed percentage monitoring requires an evidenced `SLA-start`, an applicable `SLA-basis`, and offset-bearing timestamps for start and deadline; never use `Updated` as the window start. Confirmed overdue is reported and is never suppressed. A missing deadline blocks only where an applicable obligation requires it. _(analysis — match evidence and local SLA contract)_

## Coordination, ownership and conserved accounting

- A delegated run's assignment declares workflow/ticket, task/instance, role/responsibility, accepted predecessors/input identities, exact writes/other access, allocated output destinations, gates, continuation/join owner and capacity/accounting owner; Cipher 🔓 (Lead Orchestrator) owns dispatch/acceptance and authoritative incident accounting for it. **Direct execution needs no assignment**: Cipher is the sole writer and owner of every incident resource and of the single budget, records the same state and counters itself, and creates no dispatch, handoff or acceptance event. _(analysis)_
- One current authorized step instance owns `state.md`, its artifact and recorded counters — in direct execution, Cipher itself — while supporting instances return bounded attributed evidence without state/counter writes, verdict authority, competing hypothesis framing or incident-query execution. Independent ready evidence reads require stable inputs, compatible resources and declared capacity. _(analysis)_
- Check whole-file/directory/alias overlaps, generated/autofix outputs, canonical reports, inbound `downloads/` versus response `screenshots/response-N/` as distinct destinations, session-validation destinations, durable records, response drafts, registers, browser/auth refresh, adapters and external capacity. Fixed paths remain exclusively owned/serialized; unknown isolation/capacity blocks access. Supporting outputs add no analysis files. _(analysis)_
- Preserve hypotheses `3/3` outstanding with decrement per resolved hypothesis (cap 3), Query-budget `0/6` initially used/limit, Same-query-reruns `0/2` with stop at 2 and the 75%-SLA warning, which needs an authoritative start and an applicable basis. Record actual consumption once. Exhaustion is used = authorized limit; only user authorization raises the denominator before execution; never used > limit or `14/6`. Handoffs clone/reset no allowance. _(analysis)_
- A query the agent executed consumes the budget once, including an inconclusive result. A query the user or an external source executed and supplied as evidence does not consume the agent's budget retroactively, and a query the agent requested, coordinated or delegated for external execution remains subject to the same budget and production controls. Resource accounting and evidence attribution are recorded separately: the evidence states who executed it and with what limitations, and the counter states what the agent consumed. _(analysis)_
- Handoffs carry task/instance, consumed input/output identities, actual counter snapshot, relevant finished producer/consumer results, current gates and resource-use status. The coordinator accepts the join and observes prior-user cessation before explicit successor assignment. Old timestamps, stop requests, timeouts and completed returns alone prove no cessation. The ten-minute warning remains an alert, not a lock/lease. _(analysis)_
- Keep reviewed inputs/outputs stable; relevant changes invalidate affected assignments/verdicts. Incomplete, failed, stale or still-mutating results never unblock transitions. **In a delegated run**, required checkpoints return `AWAITING_REVIEW` and the parent accepts the existing owner gate and redispatches continuation; direct execution has no checkpoint and no parent, so Cipher accepts its own evidenced completion and advances without dispatching anyone. Missing boundaries return `BLOCKED` without expanded scope or a worker question call. _(analysis)_
- Completed-step validation plus the applicable semantic gates and the acceptance of whoever owns the write — Cipher's own in direct execution — precede header advance. Preserve sequential H1→H2→H3 and stored pack precedence; non-production examples are guidance, not execution evidence. _(analysis)_

## Register-first identification (`incidents/diagnostics/problems.md` → verdict)

- A class matches only when every `Required signals` entry in the shared baseline `.aicore/core/knowledge/diagnostics/symptoms.md` or the project catalog `incidents/diagnostics/symptoms.md` is present and no `Exclusions` entry is present. _(analysis)_
- Only `S-xx` → `Team: incident` `P-NNN` can produce `exact` or `structural`. Resolved-ticket archives, patterns registers, KBA/RCA catalogs, and knowledge search MUST NOT issue a verdict. _(analysis)_
- **An empty register is valid and yields `no_match`; never halt on an empty register.** _(delegated when `identification_verdict`/cited IDs are parsed)_
- `exact`: exactly one cited `P-NNN`, `Lifecycle: active`, `Allow_exact: yes`, and every discriminator already evidenced in the current ticket. _(cited-ID/lifecycle delegated; discriminator evidence is analysis)_
- `structural`: exactly one cited `P-NNN` with `Lifecycle: candidate`, `active`, or `mitigated`. _(delegated)_
- `no_match`: no eligible incident `P-NNN` and no cited `P-NNN`. `pending` remains while identification is unresolved, including an ambiguity, and must be replaced before the identify step closes. _(citation delegated; eligibility and ambiguity are analysis)_
- Lifecycle `resolved` / `retired` rows are never matched; `mitigated` is `structural` only. _(analysis)_

## analysis/01-identify.md, 02-investigate.md, 03-synthesize.md

- Required `##` sections present: `Steps`, `Output`, `Gate`, `Abort conditions`. _(delegated)_
- Blockquote labels present: `Owner`, `Pre`, `Reads`, `Writes`. _(delegated)_
- No unfilled `<...>` placeholder tokens (except the boilerplate tokens in `validate_incident_workflow.ts`). _(delegated)_
- `01-identify.md` `Pre` is populated with THIS ticket's context; `Step`/`Gate`/`Abort` remain template-intact. _(analysis)_
- Every result value is verbatim (no paraphrase, no rounding). _(analysis)_

## Synthesis routing semantics

- For synthesis, read `.aicore/core/knowledge/escalation-policy.md`, the canonical escalation contract and sole matrix-template owner; verify the decision against this project's routing row and ticket-system mappings, not a second matrix maintained here. Record selected row locator/input identity and current ticket evidence/gaps. _(analysis)_
- Escalation references diagnostics' existing identification result without issuing, upgrading or echoing a verdict. Generic conditions can route without a problem ID; no invented `P-NNN` is required. _(analysis)_
- Check required ticket fields and local values/IDs, target/team and tool mappings against current evidence, or record justified N/A where the contract requires none. Missing/ambiguous owner, row, target, evidence or required mapping is reported and blocks affected execution, never guessed or silently filled. _(analysis)_
- Distinguish proposed action/tool/authorized owner/required approval from actual execution status supported by the authorized executor's tool result. Pending approval may accompany an evidenced recommendation, never the affected action; routing and field selection do not authorize execution. Apply the canonical owner's read-first verification and approval requirements before action. _(analysis)_
- A justified outcome requiring no derivation records the reason and justifies target, row and mappings as N/A; no target is invented to satisfy the template. When routing is needed, the escalation contract's read-first verification, mappings and approval requirements apply unchanged. _(analysis)_
- Existing root-cause labels and ≤3-bullet limit, conditional named-target gate, ≤15-line response surface, conserved counters, screenshot readiness and approval/collapse safeguards remain applicable. Routing adds no analysis file, query allowance, migration or retirement authority. _(analysis)_

## Folder structure while open

- Ticket folder contains inbound `downloads/`, `screenshots/`, `validations/`, the ticket record, and `response-draft.md`. _(analysis)_
- Screenshots follow the `NN_<source>_<entity>[_<distinguisher>].png` convention under `screenshots/response-N/`; files for the response being drafted exist on disk in that response folder before the response phase. A response `path:` never points at `downloads/`. _(analysis)_

## Pre-close readiness (before collapse)

- Exactly one `ticket_<id>.md` record exists — zero or multiple is a halt. _(delegated)_
- Working set complete and exact: `analysis/state.md`, `01-identify.md`, `02-investigate.md`, `03-synthesize.md` — nothing missing, nothing unexpected; `Phase: synthesize`. _(delegated)_
- `response-draft.md` and the `screenshots/` and `validations/` directories are present. _(delegated)_
- Every machine-addressable `path:` recorded in the ticket record is spelled ticket-folder-relative (`screenshots/response-N/<filename>`) and resolves inside the ticket folder to an existing file; repo-relative spellings and `downloads/` paths fail. _(delegated)_
- Identification/register consistency holds for the cited `P-NNN`. _(delegated)_
- The mode is read-only: no ticket file is created, edited, renamed, or deleted. _(delegated — non-mutation)_

## Semantic close-out confirmation (before authorization)

- All relevant finished producer/consumer results are coordinator-accepted, including investigation, synthesis, screenshots, drafting, posted-response synchronization, retention and register admission or occurrence recording as applicable; no active user accesses working files. Collapse's exclusive writer is explicitly assigned; directory deletion conflicts with descendant access. Relevant changes require renewed readiness validation/acceptance. Validator success alone proves neither semantic ownership nor cessation. _(analysis)_
- Register admission or occurrence recording from a verified observable failure signature is complete: `case:` pointer recorded, plus an optional `pack:` pointer for a reusable identification pack, under the pack content contract owned by `.aicore/core/knowledge/diagnostics/diagnostic-guidance.md`. _(analysis)_
- The durable record's `derivation` object holds the executed `application`, `group` and `assignee`, copied from the accepted synthesis decision and the actual tool response before collapse, or `null` values when no derivation executed; a value that contradicts the tool response is corrected to it. _(analysis)_
- Every actual query execution and every externally supplied observed result is preserved verbatim in `ticket_<id>.md` or a cited `validations/` artifact BEFORE collapse deletes the working file, including query text, executor, provenance, execution status, available results and limitations even when results are unavailable, incomplete or unsuccessful. A reference-only query is retained as reference text, never as an execution or result. Retention writers require exact assignment, not implied scope. _(analysis)_
- Every non-`path:` evidence citation (prose/backtick references) in the ticket record resolves to real evidence. _(analysis)_
- Each used image records `url:` when the ticket system returned one, and never records a fabricated `url:`. _(analysis)_
- Posted-response fidelity: the responses block mirrors the latest response posted by us — identified from the ticket tool's author evidence and note id — never the draft and never a third-party/requester note; an edit to a selected note updates its matching block; missing authorship is reported, not inferred. Ordering follows the tool-returned note chronology: an edited note keeps its original creation position and is updated in place by note id, and a tool that reports an edit as a new note/new id is treated as a new note. Content/completeness gates pass. _(analysis)_
- Non-image evidence artifacts live under the ticket's session `validations/` directory, not the ticket root; before collapse every artifact under `validations/` is accounted for as either durably cited in `ticket_<id>.md` or intentionally uncited with an evidenced reason, and that accounting is recorded in the ticket record's existing durable content as `intentionally uncited — <reason>` — no new field, registry, manifest file or schema, and it never authorizes deleting a cited artifact. _(analysis)_
- The project's close-out authorization phrase (see Project extensions) is obtained before any deletion. _(analysis)_
- A recovered working set preserves the original identification verdict and the actual execution attribution of its evidence. Reconstructed records are labeled with their reconstruction date, provenance and unknowns; a reconstructed query is never presented as an executed one, and an already-completed external action is not repeated. A missing historical counter stays unknown rather than being reset or guessed. _(analysis)_
- Ticket-record metadata that the ticket system does not expose is recorded as unknown with its limitation noted, never substituted with another date or field. A confirmed value is never replaced by an inferred one. _(analysis)_

## Authorization and collapse

- Only `analysis/state.md`, every `analysis/*.md`, and `response-draft.md` are deleted, plus unused files in `downloads/` — only after pre-close passes plus exact authorization. _(analysis)_
- `ticket_<id>.md`, `screenshots/`, `validations/`, and every other cited evidence file are never deleted at close. _(delegated)_

## Close-out postcondition (after collapse)

- Durable set: `ticket_<id>.md` plus `screenshots/`, `validations/`, and every other cited evidence file; the working set (including `response-draft.md`) is gone; unused `downloads/` leftovers are gone. _(delegated)_
- `--close-out` exits 0; exit 2 (no record) and exit 1 are both halts. _(delegated)_
- Failure after collapse halts without deleting durable evidence to satisfy a validator. _(analysis)_

## Query retention and register admission (close-out)

- Every actual query execution and every externally supplied observed result is preserved verbatim in `ticket_<id>.md` or a cited `validations/` artifact BEFORE collapse, including query text, executor, provenance, execution status, available results and limitations. Reference-only queries remain reference material, not executions. _(analysis)_
- A reusable identification pack is persisted at the destination-chosen path and recorded as `pack:<destination-relative-pack-path>`, under the pack content contract owned by `.aicore/core/knowledge/diagnostics/diagnostic-guidance.md`. The core never defines the destination directory. _(analysis)_
- A later `structural` ticket follows a recorded `pack:` pointer first, evaluates existing current-ticket evidence against it and replays under destination-owned execution only when needed before framing a new query; the core never executes or parses the pack. The association is evidence-based and establishes neither an identical root cause nor a fix. _(analysis)_
- Register admission on a verified observable failure signature happens before collapse and never waits for the project's close-out authorization phrase (see Project extensions); collapse itself requires explicit user authorization. _(analysis)_
- An admitted row updates or joins the existing entry for the same signature; it never files a duplicate identifier, and a candidate is promoted only when at least two independent cases evidence the same confirmed causal mechanism. A repeated observable signature alone is neither a confirmed case nor a promotion trigger, and an occurrence whose cause remains undetermined does not satisfy the promotion requirement. The case pointer, the symptom class reference and the row's lifecycle match its evidence. _(analysis)_

## Loop rule

The validator enforces only the mechanical/repetitive subset (field presence, fraction/enum parse, section/label presence, unfilled tokens, kill-switch caps, cited-`P-NNN`/lifecycle consistency, pre-close readiness, and close-out file presence). Every value that must match evidence — SLA, discriminator evidence, verdict rationale, counters, naming, folder contents, and step context — is verified by the analysis pass against this checklist; a value is never invented to satisfy a check.
