---
name: incident-workflow
description: Identify and handle formal incidents register-first, maintain ticket analysis, apply the escalation contract and preserve evidence through authorized close-out. Use when identifying, investigating, resuming or closing a formal incident.
license: MIT
compatibility: opencode
metadata:
  author: Philip Perez Castro
  version: 5.1.4
  dependencies: yaml@2.9.1
---

## What I do

Scaffold a per-ticket analysis working set (see **Working-set and record schema**) from the analysis template (see **Working-set and record templates**) and run **register-first identification**: normalize the ticket, match an `S-xx` symptom class, then match at most one `Team: incident` `P-NNN` from the project's problem register (see **Register paths**) and issue a verdict of `exact`, `structural`, or `no_match`. The working analysis is always scaffolded; ambiguous identification remains pending. When a verified observable failure signature is supported by sufficient evidence, prepare register admission or occurrence recording immediately — the root cause may remain undetermined; mutation requires the exact approval and destination gate in step 6, before destructive collapse. Preserve every executed query durably. At close, the working analysis and the project's response-draft file collapse to the durable ticket record plus the project's screenshots and validations directories (see **Working-set and record schema**), and the cited evidence; unused inbound `downloads/` files are deleted only with close-out authorization.

## When to use me

- Formal incident identification or handling, including a new ticket, resumption and close-out. An ordinary development error alone does not activate this workflow.
- Cipher 🔓 (Lead Orchestrator) loads this skill before incident work and performs it directly unless separate work was explicitly authorized. For an existing working set, resume from its current state and evidence; never scaffold over it.
- When records or transitions are incomplete, reconstruct them from available dated evidence and label reconstruction with its actual date, provenance and unknowns; preserve the original identification verdict, actual execution and counters. Do not repeat an evidenced completed external action or invent a historical sequence. Apply each still-required mechanical and semantic gate before advancing or collapse; missing evidence blocks the affected guarantee.
- Keywords: `incident-workflow`, the analysis working set (see **Working-set and record schema**), ticket ID when no existing working analysis is present.

## Arguments

From the user's request, extract:

- **ticket id** — the ticket number (e.g. `183700`). If not provided, ask the user.
- **`scaffold`** (optional second argument) — the user-guided mode. When present, this invocation only prepares the working set and stops (see **Mode branch — `scaffold`**). Absent, the invocation runs the standard register-first flow.

## Steps

### Coordination preflight — direct execution default and delegated handoffs

Ownership follows `agent-rules`: one active writer owns a canonical mutable resource at a time. **The default route is direct execution by Cipher 🔓 (Lead Orchestrator).** One agent reads the ticket through the project's authorized tool, identifies register-first, investigates, evaluates evidence, keeps the state and counters, verifies structurally and semantically, synthesizes, drafts and closes out. Reading a ticket, calling an MCP, running a script or loading a skill is a tool or a procedure; it is not a dispatch and creates no second context. When the work is performed directly, Cipher is the sole writer and the authoritative owner of every incident resource and of the single incident budget, and the dispatch, handoff and acceptance clauses below do not apply, because there is no second instance and no parent to report to.

When — and only when — work is actually delegated to a separate authorized instance, the coordinator owns dispatch, acceptance, capacity and authoritative incident-budget accounting. Record the workflow/ticket, task/instance, accepted predecessor results and input identities, exact permitted writes and other resource access, allocated output destination, and continuation/join owner in existing state/step Markdown or the assignment. Add neither YAML fields nor analysis files. A recorded dispatch procedure neither requires delegation nor authorizes it: the user's authorization for separate work does. Owning a working file grants no shell command: the analysis-directory validation and the ticket-record validation are run after record edits by Cipher 🔓 (Lead Orchestrator) — directly in the default route, or as the coordinator of a delegated run — and a delegated instance gains no command from owning a file.

- Keep one current authorized step instance as sole writer of `state.md`, its step artifact and recorded counters until a controlled handoff or the step's completion. In direct execution that instance is Cipher itself. Supporting evidence instances return bounded, attributed results to allocated destinations; they never write state/counters, issue identification verdicts, frame competing hypotheses or execute incident queries. Independent ready evidence work may run concurrently only against stable accepted inputs and compatible resources within declared capacity.
- **Delegated runs only:** before dispatch, reject overlapping whole-file/directory/alias access unless isolation is verified. Allocate inbound `downloads/` and response screenshot destinations as distinct paths, plus report and session-validation destinations, without overwrites; canonical fixed paths stay exclusively owned and serialized. Symptom/problem registers, durable records, response drafts, browser/auth sessions (including refresh), adapters and external capacity are separately declared resources, not implied grants. Unknown capacity or isolation blocks the affected operation.
- Preserve one incident allowance across all instances: hypotheses start at `3/3` outstanding and decrement per resolved hypothesis (cap 3); Query-budget starts at `0/6` used/limit; Same-query-reruns starts at `0/2` and stops reruns at 2. Record actual consumption once, as it happens, under the single accounting owner. No allowance cloning, resets on transfer or invented consumption. Unknown historical consumption is recorded as `?/limit` with its provenance in the state body; it blocks affected further execution until the applicable control is established, and is never replaced by a guess. Query exhaustion is used = current authorized limit; raise the denominator only with user authorization before further execution, never used > limit or `14/6`. Preserve the 75%-SLA warning.
- **Delegated runs only:** at handoff, return task/instance, consumed input and output identities, actual results/counter values, gate evidence and current resource-use state. Cipher 🔓 (Lead Orchestrator) accepts all relevant finished results, observes cessation of the previous user's resource use and explicitly assigns the successor before ownership transfers. A timestamp, stop request, timeout or completed return alone is not cessation evidence. In that run the next hypothesis proceeds only after Cipher 🔓 (Lead Orchestrator) accepts the return and explicitly dispatches it. Role identity is not independence.
- H1→H2→H3 order, evidence requirements, hypothesis and query allowances, counters and stop conditions hold in both modes. In direct execution Cipher evaluates the current hypothesis against the evidence and proceeds to the next permitted hypothesis directly: there is no return, no acceptance step and no dispatch.
- Establish early which permitted capabilities this destination has for reading a ticket, mutating its diagnostic registers, validating records and collapsing the working set. A capability that exists and is permitted is used; a capability that does not exist is discovered before it becomes a late-stage blocker, not at the step that needs it. A destination's own permission configuration decides what is permitted; an absent capability never becomes one by assumption.
- Hold reviewed outputs and dependencies stable; changed scope/inputs invalidate affected assignments/verdicts. Failed, incomplete, stale or still-mutating work cannot unblock a transition. **In a delegated run**, a required edit checkpoint returns `AWAITING_REVIEW` rather than completion, and only the assigning coordinator accepts the existing owner gate and redispatches continuation. Direct execution has no such checkpoint and no parent: Cipher satisfies the prerequisite, records the evidence and advances, and never dispatches another agent merely to accept a hypothesis, validate an edit or approve a phase transition. Missing inputs/resources return `BLOCKED` with exact evidence/need and bounded options; a delegated worker never expands scope or invokes the user-facing question tool, while direct execution may use it for a genuine user-only decision as `agent-contract` → `## Conventions` states.

### 1. Read the ticket

Delegate all ticket data extraction to the project's ticket-read tool. Do not read the ticket system directly here.

Required outputs:

- System (business area)
- Module
- Country/region + campaign/period (if applicable)
- Symptom summary (1–2 sentences)
- SLA deadline and authoritative start and calculation basis when available; otherwise record unavailable or not applicable without guessing.
- The ticket's other authoritative metadata the record needs, such as its creation date and author, when the ticket system exposes them. A field the ticket system does not expose is recorded as unknown with its limitation noted; it is never filled with another date, a remembered value or an inferred one.

Hold these values for later sections.

### 1b. Mode branch — `scaffold` (user-guided)

If this invocation carried the `scaffold` argument (see **Arguments**), run only this bounded sequence and stop:

1. Perform step 1 (read the ticket) for context only. Do not match a register.
2. Before any creation or write, check for an existing working set: if present, stop and report it without overwriting. Check mandatory ticket context; report genuinely required missing values, never guess. An unavailable SLA alone does not block unless an applicable obligation requires it. Then perform only step 3.1–3.3 (create the ticket folder, inbound downloads directory, screenshots directory, validations directory, ticket record, response-draft file, and the analysis working set) using only evidenced values. Populate the ticket identity, record metadata and symptom summary, and the identify-step `Pre` with this ticket's evidenced context before validation. Skip step 3.4: matching, discriminator/exclusion evaluation and the identification result remain explicitly not performed, with the verdict pending and step gates unchecked.
3. Initialize the state header with `identification_verdict: pending` and unchanged counters (`Hypotheses-outstanding 3/3`, `Query-budget 0/6`, `Same-query-reruns 0/2`).
4. Run step 4 (scaffold validation) and the complete post-write self-verification loop, including semantic comparison with the supplied context; structural exit 0 alone is not sufficient. Report the created set and the actual verification result.
5. **STOP.** Do not run step 2 identification, do not record a verdict, do not frame hypotheses, or execute queries. Hand control back to the user; the normal invocation continues the standard flow.

**Refuse to overwrite:** if the ticket folder already holds a working set, stop and report the existing set instead of replacing it.

### 2. Identify — register-first (`S-xx` → incident `P-NNN`)

For a new ticket, first initialize the registers and create the working set under steps 3.0–3.3; never overwrite an existing set. Populate the ticket identity, record metadata, symptom summary and identify-step `Pre` from the evidenced ticket context. Immediately perform step 4's scaffold validation and the post-write self-verification loop before identification; a failed validation or unresolved semantic violation stops identification. Keep the identify gate unchecked and verdict pending. For an existing working set, resume from its current state and evidence without re-scaffolding. Then run the order below without skipping or reordering, and do not consult any other source for a verdict. Record a resolved identification under step 3.4; when it is ambiguous, retain the pending working set and stop as directed below.

1. **Normalize the ticket** — derive system, module, country, campaign, and the raw symptom/error text from step 1.
2. **Match `S-xx`** — match the ticket's error signature against the shared baseline catalog and this project's own catalog (see **Register paths**). A class matches only when every **Required signal** is present and no **Exclusion** is present. Record the matching identifier (or "no class match"). One class is primary; note any secondary classes.
3. **Filter incident `P-NNN`** — read the project's problem register (see **Register paths**) and select only rows where `Team: incident`, `Symptom` references the matched identifier, `System` and `Module` align with the ticket, and `Lifecycle` is matchable (`candidate`, `active`, or `mitigated`; `resolved` and `retired` are never matched).
4. **Evaluate discriminators and exclusions** — for each candidate row, every `Discriminators` `field=value` must be evaluated against the current ticket, and any `Exclusions` condition present disqualifies the row.
5. **Branch on eligible matches** — if more than one remains, follow the pending ambiguity stop below before issuing any verdict. On resumption, repeat the matching and discriminator checks against current evidence; do not advance until the ambiguity is resolved.
6. **Issue the verdict** — only for zero or one eligible match, choose `exact`, `structural`, or `no_match` under the rules below, then write it to the identification-verdict header field in the analysis state file (see **Working-set and record schema**).

**Verdict rules (HARD):**

| Verdict      | Condition                                                                                                                                            |
| ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `exact`      | Exactly one `active` incident `P-NNN` with `Allow_exact: yes` remains, and **every** discriminator is already evidenced in the current ticket.       |
| `structural` | Exactly one `candidate`, `active`, or `mitigated` incident `P-NNN` remains; its hypothesis still requires current-ticket validation.                 |
| `no_match`   | No eligible incident `P-NNN` remains. **An empty problem register (see Register paths) always yields `no_match` — never halt on an empty register.** |
| `pending`    | Unresolved identification: initial scaffold value, retained while an ambiguity blocks this step.                                                     |

- If more than one incident `P-NNN` remains eligible after every filter, do NOT choose or issue `no_match`. Keep `identification_verdict: pending`, record the candidates and evidence in the existing identify-step artifact, stop before the identify gate or investigation, and present the ambiguity for adjudication. Resume identification against current evidence after it is resolved; no new state or file is created for the ambiguity.
- **Verdict-source restriction (HARD RULE):** only `S-xx` → incident `P-NNN` can produce `exact` or `structural`. Resolved-ticket archives, patterns registers, KBA/RCA catalogs, and knowledge search are evidence/backfill sources only — they MUST NOT issue, upgrade, or echo an identification verdict. They may be consulted only after a `no_match`, and only as labeled investigation evidence.
- A row does not need to exist for `no_match`; an empty register is the canonical `no_match` case.

### 3. Scaffold the working analysis (always)

For a new ticket always scaffold the working set, including when identification remains pending; never overwrite an existing set. The `exact`, `structural`, and `no_match` paths all use the same working files.

0. **Initialize the project's diagnostic registers** (see **Register paths**) before identification consumes them, only when creation is authorized. When a needed register is missing and creation is not authorized, stop and report; missing is not an empty register. The initialization operation is `scripts/init_local_registers.ts <repo-root>`, which composes `InitializeLocalRegisters`: when `incidents/diagnostics/symptoms.md` or `incidents/diagnostics/problems.md` is absent it creates it from the matching local template (see **Working-set and record templates**) as an empty register, and when one exists it keeps it byte-for-byte and validates it instead. A malformed or incompatible existing register is reported (exit 1) and never repaired. Ordinary reads never run this operation, so they never create or modify a register, and synchronization never writes these paths.
1. If the ticket folder does not exist, create it first: ticket folder + the inbound `downloads/` directory + the project's screenshots directory + the project's validations directory + ticket record (from the ticket record template — see **Working-set and record templates**) + the project's response-draft file (from the response-draft template — see **Working-set and record templates**).
2. Copy the analysis template from the analysis template directory (see **Working-set and record templates**) into the ticket folder's analysis subfolder as the project's analysis working set (see **Working-set and record schema**).
3. Initialize the analysis state-file header (see **Working-set and record schema**): `Phase` (`identify`), `SLA-due` (the confirmed deadline, `unavailable`, or `not_applicable`), `Updated` (current timestamp), `Hypotheses-outstanding` (`3/3`), `Query-budget` (`0/6`, used/limit, default limit 6), `identification_verdict` (`pending`), `Same-query-reruns` (`0/2`). Record an authoritative `SLA-start` and an `elapsed` `SLA-basis` only when both are evidenced and applicable; elapsed percentage monitoring also needs offset-bearing start and deadline timestamps. Otherwise the confirmed deadline remains comparable but its consumption is not measured. **Query-budget (HARD):** exhausted means used equals the current limit; halt-and-ask at that point unless the user already raised the denominator. Raise the denominator first (`14/14`); never write used greater than limit; never write `14/6`.
4. Record the identification result in the identify-step artifact (see **Working-set and record templates**): system, module, matched `S-xx`, matched incident `P-NNN` (if any), discriminator/exclusion evaluation, verdict, and rationale.

**Screenshot naming convention:** files placed in the project's screenshots directory must follow the project's screenshot naming convention (see **Screenshot naming convention**). Forbidden initial names: `image1.png`, `screenshot.png`, or any name without the project's required prefix (see **Screenshot naming convention**). A response draft MUST reference final filenames; renaming at close-out is a process violation. Downloaded incident-image content is stored only under inbound `downloads/`, never in the screenshots tree.

**Pre-stage rule:** files for the response being drafted (query images and browser captures) MUST exist on disk under that response's screenshot destination (see **Screenshot naming convention**) BEFORE the response draft is written.

**Image location rule:** every used image records its local `path:` as a ticket-folder-relative file (the project's screenshot path spelling; see **Screenshot naming convention**) and, when the ticket system returned one, its remote `url:` (ticket-system location). Never record a remote `url:` that does not exist, never fabricate a local `path:`, never spell the local path repo-relative (see **Screenshot naming convention**), and never point a response `path:` at `downloads/`.

### 4. Validate

Immediately after scaffolding, run the incident-workflow validator script (see **Validator script**) with the ticket folder's analysis directory and `--scaffold`. Exit 0 → proceed. Non-zero exit → read the error output, fix the offending field, re-run. Do NOT continue until the validator passes.

> Evidence discipline applies: if the validator reports a field value violation, fix the value to match actual evidence — never invent a value to satisfy the validator.

**Per-step validator invocation (HARD RULE):** before advancing the completed step `NAME` (`identify`, `investigate`, `synthesize`), run the validator script (see **Validator script**) with `<analysis-dir> --step NAME`. Abort if exit ≠ 0. Do NOT advance the `Phase:` field until the validator exits clean. After the header advances, reserve default full validation — the validator script with `<analysis-dir>` — for checking every completed step through the `Phase:` header.

Validator success is not semantic coordination proof. Header advancement also requires acceptance of every relevant producer/consumer result and applicable gate, and writer ownership transfers only through the preflight handoff. In direct execution Cipher's own acceptance of the completed-step validator and the applicable gates satisfies this, and no ownership transfer occurs.

### 5. Continue with the owning writer

After the analysis scaffolds and validates:

1. If the verdict is `exact` or `structural`: record the matched `P-NNN` and verdict, then proceed to the investigate step.
2. If the verdict is `no_match`: record that the register yielded no match and start the investigate step from fresh hypotheses.

**HARD RULE — investigate-step ownership:** the investigate step is executed under `references/analysis/02-investigate.md` by its writer, who records its outcome in `state.md`. By default that writer is Cipher 🔓 (Lead Orchestrator) executing directly; an assignment exists only when separate work was explicitly authorized, and in that case the coordinator owns the assignment and accepts the result. This skill never dispatches agents on its own, and the step's name does not authorize delegation.

### 6. Register admission and occurrence recording (verified signature; non-destructive)

Discover the destination's permitted register mutation and validation capabilities during preflight, before admission becomes a late blocker. Preparation starts as soon as a verified observable failure signature is supported by sufficient evidence — the root cause may remain undetermined — and it does not wait for the close-out authorization (see **Working-set and record schema**). The coordinator prepares an evidence-backed register draft and presents it for exact user approval (`approved` or `aprobado`). Only after approval, apply exactly the approved mutation with a capability permitted by destination governance; an existing permitted editor suffices. Independently of the mutation, run the applicable diagnostic mechanical checks and verify evidence, identifiers, semantic equivalence, lifecycle and case pointers semantically. Recheck identifiers and semantic equivalence in the registers immediately before applying the approved mutation; if the proposed mutation has materially changed, obtain the applicable approval again instead of reusing a stale one. If authority, a permitted capability or a guarantee is missing, stop the affected operation and report it; for a defective prescribed procedure or instrument follow `.aicore/core/knowledge/agent-workflow.md` → Verification contingency, never bypassing permission or approval. This step is the only place a diagnostic register is mutated; the investigate step records evidence and never mutates a register. Complete the approved register mutation before destructive collapse:

1. Create the missing class in the project's own symptom catalog (see **Register paths**) using the `LOCAL:S-xx` namespace when no baseline or project class represents the confirmed failure signature. Confirm semantic equivalence against the baseline and project catalogs first, and reuse an equivalent class instead of creating a second one. Author its **Required signals** so they are satisfiable from the ticket context available at initial identification, as the shared baseline catalog's matching rules require (see **Register paths**).
2. Admit a novel signature as a `candidate` `P-NNN` row in the project's problem register (see **Register paths**) when no existing row represents the confirmed failure signature. A semantically equivalent row is reused or updated instead of a second row being filed; distinct problems that merely share a symptom class stay separate rows, and a legitimate update keeps the existing identifier.
3. Record a verified occurrence of the confirmed failure signature by appending the durable `case:` pointer for the current case to the existing `P-NNN` row's Evidence. Occurrence recording does not require root-cause confirmation and establishes neither root-cause equivalence, nor lifecycle promotion, nor exact identification, nor fix authorization.
4. Promote a `candidate` to `active` only when at least two independent cases evidence the same confirmed causal mechanism. A repeated observable signature alone is not a confirmed case, and an occurrence whose cause remains undetermined does not satisfy the promotion requirement. Promotion leaves `Allow_exact` set deliberately.

Register growth requires the durable case pointer. When the proof path is a reusable identification pack, persist it at the destination-chosen path and record `pack:<destination-relative-pack-path>` in the row's Evidence; the pack content contract is owned by `.aicore/core/knowledge/diagnostics/diagnostic-guidance.md`. A later `structural` ticket follows a recorded `pack:` pointer first, resolving it and evaluating existing current-ticket evidence against that correlation; replay with current-ticket keys under destination-owned execution only when needed, before framing a new query. The core never executes or parses the pack. The `case:` pointer is recorded first, the destination chooses the pack layout, the core never names the directory, and the register row never receives SQL statements or result tables. This is symptom/problem register admission, not a patterns-catalog check.

This step is not destructive and never gates on file deletion.

### 7. Close-out (two-stage: readiness gate, then authorized collapse)

When register admission or occurrence recording is applicable under step 6, apply the approved mutation before collapse and include admission in the close-out actions. This step only confirms the earlier mutation — it never re-admits and never re-records an occurrence. If applicable admission lacks required approval or a permitted mutation capability, halt before collapse. The durable set is the durable ticket record plus the project's screenshots and validations directories (see **Working-set and record schema**), and every other cited evidence file; unused inbound `downloads/` files are not durable. At close, run this order without skipping or reordering:

1. Complete posted-response synchronization: the responses section (see **Working-set and record schema**) of the durable ticket record mirrors the latest response **posted by us — our own notes only** — identified from the ticket tool's author evidence and note id; never the draft and never a third-party or requester note. An edit to a selected note updates its matching response block rather than appending a duplicate. Missing authorship is reported, never inferred. When a response was already published before this run, mirror the published note and do not publish another.
2. Record the executed derivation in the durable ticket record before validation: set the record's `derivation` object (`application`, `group`, `assignee`) to the values actually selected and confirmed for this case, taken from the actual tool response and the accepted synthesis decision — never an intended, planned, or drafted value. When no derivation was executed, leave all three values `null`. A recorded value that contradicts the tool response is corrected to the tool response, which is authoritative over the plan.
3. Run the validator script (see **Validator script**) with `<ticket-folder> --pre-close`. This mode is read-only and requires: exactly one durable ticket record; the complete project analysis working set (state + step files; see **Working-set and record schema** — nothing missing, nothing unexpected); the project's response-draft file; the project's screenshots and validations directories (non-image evidence artifacts live under the ticket's session `validations/` directory, never the ticket root); a completed `synthesize` phase; every machine-addressable `path:` citation in the ticket record spelled ticket-folder-relative (the project's screenshot path spelling; see **Screenshot naming convention**) and resolving to an existing file inside the ticket folder (a response `path:` never points at `downloads/`); and valid identification/register consistency. Abort on any non-zero exit.
4. Semantic confirmation — the validator never claims this ground: confirm the earlier register admission or occurrence recording completed (the case pointer, plus an identification-pack pointer when applicable); every actual query execution and externally supplied observed result is preserved verbatim in the durable ticket record or a cited validations artifact, including query text, executor, provenance, execution status, available results and limitations even when results are unavailable, incomplete or unsuccessful; reference-only queries remain reference material, not executions (see the retention rule in the investigate template — **Working-set and record templates**); every non-local-path evidence citation (prose/backtick references) resolves to real evidence; every artifact under the session `validations/` directory is accounted for as either durably cited in `ticket_<id>.md` or intentionally uncited with an evidenced reason (no evidence is deleted to satisfy readiness); and record content/completeness gates pass. Require accepted finished producer/consumer results (investigation, synthesis, screenshots, drafting, posted-response synchronization, retention and register admission or occurrence recording as applicable). In a delegated run that acceptance is the coordinator's and observed cessation of every active user's access to the working files is additionally required; in direct execution Cipher is the only writer, so no cessation evidence is owed. Allocate the collapse writer explicitly; directory deletion conflicts with descendant access. Any relevant change invalidates readiness and requires current validation/acceptance again.
5. Obtain the exact close-out authorization phrase (see **Working-set and record schema**).
6. Remove the analysis working-set state file, every analysis step file, and the project's response-draft file (see **Working-set and record schema**), and delete unused files in `downloads/`. Do not delete `screenshots/`, `validations/`, cited files, or the durable ticket record.
7. Run the validator script (see **Validator script**) with `<ticket-folder> --close-out` and require exit 0. If it fails after collapse, halt without deleting anything further: the durable ticket record, the screenshots and validations directories, and every cited durable evidence file are never deleted to satisfy a validator.

## Post-write self-verification loop

Run immediately after scaffolding, before each step-header advance, and after every advance. Iterate until a full pass finds zero violations:

1. **Re-read** the written set: the analysis working-set state file, each written analysis step file (see **Working-set and record schema**), and the ticket folder structure.
2. **Mechanical pass** — immediately after scaffolding, run the validator script (see **Validator script**) with `<analysis-dir> --scaffold`; it verifies the header plus the copied step structure while later template bodies remain intentional. Before advancing completed step `NAME`, run the validator script (see **Validator script**) with `<analysis-dir> --step NAME`; a completed step must contain no unfilled tokens. After the header advances, reserve default full validation — the validator script with `<analysis-dir>` — for all completed steps through the header. Fix anything it reports.
3. **Analysis pass** — read `references/_consistency-checklist.md` in full, then re-read each file against it: at scaffold time, verify the identify-step artifact's `Pre` has this ticket's context while later template bodies intentionally remain unfilled; after completion, verify no completed step has unfilled tokens. In every mode, verify header values match evidence (`SLA-due`, the identification-verdict field vs the register match, kill-switch counters reflect actual consumption, and any unknown value left honestly unknown), the evidence attribution matches who executed each query, folder structure complete (the inbound `downloads/` directory, the project's screenshots directory, validations directory, ticket record, and response-draft file; see **Working-set and record schema**), and the project's screenshot naming convention. Never invent a value to satisfy a check — stop and ask.
4. **Repeat** until a clean pass, then report the pass count.
5. **Cap (S-07):** after 3 iterations, or the same violation persisting twice unchanged, stop-and-ask instead of looping.

The validator script is a helper, not the authority — it catches repetitive mechanical drift; semantic correctness is the analysis pass.

## Examples

**Example 1 — new casuistic, no register match**

- User says: `#191700`
- Ticket: system X, module Y, region Z, period P; error matches `S-02`
- Register: no incident `P-NNN` for `S-02` + system X + module Y (register empty)
- Verdict: `identification_verdict: no_match`
- Result: analysis working set scaffolded (see **Working-set and record schema**); validator exits 0; the investigate step proceeds to frame hypotheses.
- Once a verified observable failure signature is supported by sufficient evidence: the register draft is prepared without waiting for close-out authorization, and the root cause may still be undetermined. After exact `approved` / `aprobado`, the approved mutation is applied with a capability the destination permits. Collapse still waits for close-out authorization.

**Example 2 — structural match**

- User says: `#191800`
- Ticket: system W, module V, region U, period T; error matches `S-03`
- Register: one `candidate` incident `P-NNN` on `Symptom` + `System` + `Module`; discriminators partially evidenced
- Verdict: `identification_verdict: structural` — cited source: the project's problem register (see **Register paths**) (P-NNN)
- Result: analysis working set scaffolded (see **Working-set and record schema**); Cipher 🔓 (Lead Orchestrator), as the step's writer, validates the inherited hypothesis against the current ticket.

**Example 3 — exact match**

- User says: `#191900`
- Register: exactly one `active` incident `P-NNN` with `Allow_exact: yes`; every discriminator already evidenced in the ticket
- Verdict: `identification_verdict: exact` — cited source: the project's problem register (see **Register paths**) (P-NNN)
- Result: analysis working set scaffolded (see **Working-set and record schema**); Cipher 🔓 (Lead Orchestrator) routes the recorded fix path through the normal approval flow.

**Example 4 — non-production coordination walkthrough (not execution proof)**

- In a delegated run, after an accepted `no_match`, two supporting evidence instances read distinct frozen documents and return separately attributed reports; neither writes working state, frames hypotheses or executes queries. The single investigate owner accepts no evidence until coordinator review and executes only the coordinator-chosen hypothesis; on rejection it returns without auto-pivoting to H2 or H3. Direct execution has no instances: Cipher reads the same documents itself, records the attributed evidence and proceeds, and no instance or handoff is created.
- Given Query-budget `2/6`, one executed query yields `3/6`; a transfer preserves `3/6`, hypothesis outstanding and rerun values unchanged. A second state writer is rejected, not given another six slots.
- A finished investigator return with a still-active browser session does not permit session transfer; missing cessation evidence blocks that access. A stale producer report or active working-file consumer blocks collapse despite a clean validator and must be resolved before `Close out now`.

## Troubleshooting

**Ownership, freshness or capacity unknown:**

- Cause: conflicting ownership or overlapping resource access, stale reviewed input, an active prior user or undeclared external capacity; the recent-update warning is not a lock.
- Fix: halt the affected operation and return `BLOCKED` with the observed resource use, inputs and bounded options. **Direct execution:** Cipher 🔓 (Lead Orchestrator) reports or resolves the actual resource, ownership, freshness or capacity conflict, verifies that access is safe and authorized, and resumes directly once the legitimate prerequisite is satisfied. **Delegated run:** return `BLOCKED` to Cipher 🔓 (Lead Orchestrator) and resume only on an explicit compatible assignment with accepted current evidence and observed prior-user cessation. Never infer permission from ten minutes elapsing.

**Analysis template missing:**

- Cause: the analysis template directory (see **Working-set and record templates**) does not exist in this skill.
- Fix: report the missing template and apply the existing Verification contingency owner before deciding whether an already-permitted alternative establishes the same guarantees; never modify or shadow distributed content.

**Validator exits non-zero:**

- Cause: missing or malformed header field in the analysis state file (see **Working-set and record schema**), or a malformed step file.
- Fix: read the exact error line; edit only the offending field; re-run the validator.

**Empty problem register:**

- Cause: no incident `P-NNN` rows are registered yet.
- Fix: none — this is the valid `no_match` case. Scaffold the working analysis and proceed without halting.

**Ticket system auth error on read:**

- Cause: tool token expired.
- Fix: the ticket-read tool triggers the auth-refresh routine internally. If still failing after refresh, halt and report to Cipher 🔓 (Lead Orchestrator).

**Knowledge search unavailable:**

- Cause: the knowledge-search tool is not reachable.
- Fix: do not block — knowledge search is a backfill source, never a verdict source. Skip it and proceed with the register-first identification.

**A prescribed procedure, template, contract or tool is defective or unavailable:**

- Cause: a distributed instruction, script or capability this skill relies on cannot establish the guarantee it exists for.
- Fix: apply `.aicore/core/knowledge/agent-workflow.md` → `### Verification contingency`. Establish the defect and the guarantee it serves, then use an already-permitted alternative that establishes that guarantee to the same standard. A substantive mandatory requirement, an independently enforced permission, a security control or an approval gate is not a defective means and is never bypassed; stop only the affected operation when its guarantee or authority is still missing, and report the defect to its owner without waiting for its correction.

## Working-set and record templates

Incident-workflow templates and references:

- Analysis template directory: `references/analysis/` (`state.md`, `01-identify.md`, `02-investigate.md`, `03-synthesize.md`)
- Ticket record template: `references/ticket-template.md`
- Response-draft template: `references/response-draft-template.md`
- Local register templates: `references/local-symptoms-template.md`, `references/local-problems-template.md`
- Consistency checklist: `references/_consistency-checklist.md`

For synthesis only, explicitly read the external dependency `.aicore/core/knowledge/escalation-policy.md`: it owns the escalation contract and sole five-column matrix template; this project's routing rows and field/value/ID, team and tool mappings belong in the project's own routing document. Follow that owner when filling `references/analysis/03-synthesize.md`; do not copy its matrix into this skill or use escalation to issue an identification verdict. A route recommendation is not execution authorization. If the owner, applicable row, target, required mapping or evidence is missing or ambiguous, report the gap and block the affected execution rather than guess; required approval may remain pending while recommending an evidenced route.

## Working-set and record schema

- Per-ticket analysis working set: the `analysis/` subfolder containing `state.md`, `01-identify.md`, `02-investigate.md`, `03-synthesize.md`.
- Ticket folder artifacts: inbound `downloads/` (downloaded incident-image content; a response `path:` never points here), `screenshots/`, `validations/`, the ephemeral `response-draft.md`, and the durable `ticket_<id>.md` record.
- Ticket-record response section: `## Responses`.
- Close-out authorization phrase: `Close out now`.
