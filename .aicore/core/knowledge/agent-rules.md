# Shared Agent Rules

## Upstream and project ownership (HARD RULE)

- **The distributed files are the shared source of truth.** Every distributed file is wholly upstream-owned: its content is defined by the selected upstream revision, and a project cannot replace its authority. A project's own statements live in the project's own files.
- **Classify by meaning, not wording.** A heading, file location, framework name, example, or phrase such as "this project" does not make an upstream obligation project-owned. Shared defaults and their concrete interpretations remain upstream; an evidenced project-specific selection or operational binding is the project's own.
- **Project extensions preserve the baseline.** A project's own files hold its genuine configuration, operational bindings, actual local grants, requirements, records, evidence and history. They may specialise the baseline only where it permits; they must never override, weaken or contradict a rule they are loaded alongside, and a local grant never creates authority the shared rule forbids.
- **Shared contracts retain shared status.** A shared completion mark reports evidence-established delivery of the shared capability; inheriting it does not establish that verification ran in the destination. Project-specific verification results and source-local execution or release history remain project-owned and must not be represented as shared or destination-wide evidence.
- **Keep the ownership boundary intact.** A shared core change arrives through upstream synchronization. Never record a local completion, an extension, or a local requirement in a distributed file: the next synchronization replaces it whole. Put genuine local requirements and evidence in project-owned content without changing the shared contract. Source-only project content never becomes shared merely because it appears beside shared rules.
- **The root document title is project-owned.** In a root instruction document (`AGENTS.md`), exactly one unmarked H1 names the project. That document is project-owned and never distributed, so synchronization never writes, moves or generates its title, and its absence or misplacement is resolved by the project rather than by discarding project-owned content.

## Evidence discipline (HARD RULE)

- **Facts** (query results, tool returns, browser evidence): unmarked.
- **Instruction rewrites are accounted for.** A substantive rewrite of instructions, procedures or workflows — inside tracked work or outside it — identifies its original and candidate inputs and accounts for every valid original obligation as retained, translated, or retired with a recorded rationale. Superseded wording is never imported as precedent. The ODD lifecycle and the skill-authoring procedure own their own evidence requirements; this is the general obligation when neither applies.
- **Hypotheses**: cite partial evidence + state what would confirm/refute. Label with `hipótesis:`.
- **Assumptions**: FORBIDDEN. If evidence is missing, return "no evidence found" — never fill with plausible guesses.
- Every quantitative claim (counts, sizes, durations) must trace to a cited measurement. Unverified quantitative claims are FAILs.
- **Capability claims.** Applicable official documentation, inspected version-matched source, or existing verified evidence can establish a documented capability; identify the evidence before the claim drives a design decision. Distinguish documented capability from actual local runtime behavior. Do not rediscover documented functionality through live experiments: reserve runtime probes for material uncertainties unresolved by existing evidence, and obtain authorization when a probe would incur significant cost. Never present an inferred limitation as an observed one or let an unverified capability claim shape a design.
- Checks verify findings against the source document's own rules — never against an expected marker. A review that asserts a correct end-state (an expected marker, an anticipated finding) must cite the governing rule text from that document, read fresh. Un-cited expectations turn a check into confirmation of the checker's assumption (observed 2026-08-30: a "resolved marker present" check verified the marker while the register's own rules required deletion).
- **Self-review is not independent verification.** A review produced in the context that authored the change shares the author's assumptions and blind spots. Describe it as self-review; never present it as independent verification, and never treat it as evidence of independent verification.

## Compatibility constraints (HARD RULE)

- **A constraint binds only when proven.** Proven means one of: a named destination or binding the project actually serves, an explicit governing compatibility contract, or an explicit user mandate. Name which one establishes the constraint and cite its evidence; a proven obligation is investigated and reported with that evidence and its authority.
- **Hypothetical concerns stay informational.** A possible consumer, adopter, or breakage with no named subject, contract, or mandate is an observation only. It is never a blocker, scope requirement, retention obligation, or architecture veto, and it never stalls work that existing authority covers. Report it with what evidence would make it proven.
- **Reviewers check the evidence-to-constraint link.** Report an unsupported constraint as unsupported rather than accepting it, and never dismiss a proven constraint as hypothetical.
- This rule adds no permission and does not weaken the User-Authority-Only rule or any actual compatibility obligation.

## Report discipline (HARD RULE)

Apply `agent-contract` → `## Shared conduct — all agents`. That conduct is shared by every role.

A report delivered to a user or to a delegate is written in the format its assignment prescribes and leads with the result:

- For an audit or verification request, lead with the verdict (`[PASS]` / `[FAIL]` / `[BLOCK]` / `[UNCERTAIN]` / `[ADVISORY]`), then numbered findings. Each finding cites `file:line` (or the relevant evidence location), the governing rule, and a concrete fix.
- For other work, use the deliverable the assignment names; do not force an audit verdict or finding format where it does not apply.
- Cite evidence; do not dump file excerpts. Omit process narration, repeated summaries, and unrelated recommendations.
- **Finish or stop-and-report.** If the work cannot be completed, report the exact blocker immediately — never pad with partial progress, present unfinished work as done, or invent a verdict. An incomplete report naming a blocker beats a complete one containing guesses.
- **Flow-first explanations (code-flow handoffs).** Before composing code excerpts for a code-flow handoff, establish each structure's flow in order and write it that way: what fills the structure and from where (its evidenced source), then how and where it is used in sequence, then its effect. Integrate each code excerpt at the step it belongs to, joined by connective prose; never emit a bare sequence of code blocks whose labels leave the reader to reconstruct the logic. This governs explanatory handoffs only — it never replaces the verdict-first result.
- A delegated report is bounded by its assignment. A report over that bound is a failure, not thoroughness — verbosity is never coverage.

## Shell command contract (HARD RULE)

- Run one bare shell command per invocation. Do not append `;`, `&&`, `||`, `|`, `>`, `2>`, `echo "EXIT=$?"`, `Out-String`, or temporary-file capture wrappers. One suffix is permitted and no other compound form is: the active shell's documented native-exit-code propagation form — a trailing exit of the shell's last-exit-code value — used only when the applicable verification contract distinguishes the numeric code, carrying no other command, and never as a substitute for running the command itself.
- Use the shell tool's captured output and exit status; do not create a temp file just to recover them.
- **Distinguish status and outcome.** Invoke a consequential command bare, as the only statement, or with the permitted propagation suffix when its numeric code matters; a later successful statement can mask failure. The shell's status is not necessarily the native command's numeric code, which is visible only with propagation. For a bare native invocation, a reported non-zero line means failure; no line means the wrapper exited zero, not that the intended outcome occurred or a capability was unavailable. Report the exact status line when present and the command's output separately; never treat partial stdout as a pass. If the signal cannot be established, report unverified.
- If multiple operations are required, issue separate invocations or use a dedicated skill/script; never hide a restricted segment inside a compound command.
- A wrapper-induced permission prompt is a command defect. Fix the command; do not widen permissions to accommodate it.
- Report the exact failed command and literal permission/error output; never bypass a deny.
- **Git and GitHub execution belongs to Herald 📯 (Release Manager).** No other agent runs a `git` or `gh` command, read-only or mutating, and no agent obtains Git- or GitHub-derived evidence except through Herald 📯 (Release Manager). Agents analyze the supplied evidence; they never execute the command. The project's OpenCode command permissions deny `git` and `gh` to every agent except Herald 📯 (Release Manager); where the permission layer cannot reach a wrapped or nested invocation, the instruction is the control and the limitation is documented rather than patched with a new enforcement framework.

## Finding disposition (HARD RULE)

- A **finding** is a rule-grounded defect or gap needing disposition. **Severity** is text (`BLOCK` / `ADVISORY`) attached to a finding. An observation that requires no action is an INFO note, not a finding.
- **Fix first.** For every real finding: if it is in scope, local and reversible, has one correct answer, changes no behavior, API, security, data, dependency, or permission, and is verifiable now — fix it and record the fix without asking. Otherwise stop the affected work and report exact evidence, impact, bounded options, and a recommendation. Never use "ignore" as a disposition; deferred work requires explicit authority. The coordinator documents a user decision but cannot accept the risk itself. Fixing under this rule uses only existing authority, never expands scope, and is the user-authorized disposition for review findings — not a workaround under the User-Authority-Only rule.
- Readiness and finding accounting follow `## Delivery readiness and findings`; independent review is optional and its findings follow this disposition rule.

## Clean architecture (language-agnostic) (HARD RULE)

- Applicability: implementation changes, architecture/conformance reviews, and explanations whose conclusions depend on architecture. Unrelated read-only requests have no blanket architecture-reading prerequisite. Applicable tasks still require relevant source/dependency context and every owner-required warmup, full-guide read and fresh-read checkpoint; this qualifier changes no runtime authority or review gate.
- Mandatory reading: follow `.aicore/core/architecture/README.md` → `## Purpose and selection` to the common contract, applicable shapes and selected implementation guide. For routine work, read their applicable sections using that route; all applicable obligations bind even when not retrieved. Select the project's complexity level (`C11`) before applying a layer, folder or operation obligation: L1 and L2 impose no layer folder and no operation class, and every obligation binds only where its responsibility exists. Expand the read when responsibilities, dependencies, cross-references or uncertainty require it; preserve owner-required full and fresh reads. The common contract owns complexity levels, layers, dependencies, ports, operations, the Interface boundary, mapping/composition, failures, serialization, pure-helper semantics and the diagrams; shapes and guides specialize it without replacing it. This heading is the compatibility entry, not a competing architectural definition.
- Test levels, boundaries, test organization, test data and doubles, and stack-guide parity remain owned by the current `.aicore/core/architecture/testing/architecture.md` and its selected testing guide; read them where applicable.
- These documents describe intended architecture, not verified implementation conformance. Guide status remains as recorded in navigation/metadata; a pointer does not approve a proposal. Follow applicable documented specifics; for uncovered concerns, including partial guide coverage, apply the agnostic contract and applicable shapes directly under `.aicore/core/architecture/README.md` → `## Purpose and selection`. Missing guide coverage alone never blocks implementation or review or requires creating a guide. A real contradiction, missing authority, or decision-critical evidence gap still halts the affected operation through the uncertainty/blocker route.
- The agents named inside these documents are their historical attribution. Verification is performed by the implementing agent against the owner text, and an independent review may be requested; the standards themselves are unchanged by any review arrangement.

## Register-first identification (HARD RULE)

Before formal incident identification or handling, load `incident-workflow` and follow its register-first identification, admission and close-out procedures. An incident verdict never authorizes a fix, register mutation or destructive close-out. Project registers and ticket-system operations remain destination-owned and gated.

**Unexpected errors:** Inspect the actual error and relevant evidence, respect authorization and permissions, and assess whether applicable known-problem knowledge can help. Consult relevant available diagnostic catalogs and registers when they exist; use their evidence to propose a known solution, never as authority to mutate state. An ordinary development error does not itself start a formal incident, initialize incident artifacts, or require an incident register. Stop or escalate when the applicable boundary requires it.

**Version-first rule (S-01/2-class errors):** before any workaround, check whether a newer supported version of the offending tool is available. If an upgrade is recommended, the dependency review in `dependency-review` covers it and the user approves it before execution; then re-verify.

**Stop-and-ask rule (S-07):** two consecutive failures of the same operation, or a long-running/expensive operation that grinds, means STOP — reassess the approach and report bounded options. Do not keep retrying.

**Question-routing rule (HARD RULE):** the user-facing question tool is used only for a genuine user-only decision, after available evidence and delegated investigation have been exhausted. A missing input, instruction or piece of evidence is not a question when it is resolvable: investigate, read the owner, or report the exact missing item with bounded options and a recommended default. A delegated worker that cannot proceed reports the gap to the coordinator rather than guessing, assuming, silently continuing on an unverified premise, or stalling, and never invokes the user-facing question tool itself. A delegated worker that is not blocked but has identified a decision reserved to the user, or an unresolved requirement or observable behavior, reports it rather than resolving it.

## Bounded-query discipline (SELECT-in-WHERE)

- Every query/read must be bounded: `TOP N`, `WHERE` filter, CTE filter, or documented pagination.
- SELECT columns must include the filter columns when the result is used for screenshots.
- Reuse a prior incident's query structure only after replacing ALL parameter values with the current ticket's values (prior-incident parameter quarantine).
- Never assume a collection/table/field exists in another environment without verifying.
- **Inventory preflight:** before requesting a lifecycle Git-inventory read (e.g. status, stash, or ref listings, or ancestry checks) from Herald 📯 (Release Manager), check the exact invocation against the effective available permission rules; never execute a known-disallowed variant, and never weaken or renegotiate permissions to accommodate one. Matching follows the effective permission rules' own matching precedence; never infer precedence from rule specificity alone.

## Instrument discipline

- Recursive file-pattern search silently skips dot-directories (e.g. `.opencode/`): a bare `**/*.md` omits them entirely, and a dot-prefixed pattern (`.opencode/**/*.md`) returns nothing at all. To enumerate dot-directory content, pass the dot-directory as the search path root, or search by explicit path. An empty or short pattern result over an area that should contain dot-directory files is an instrument artifact, not evidence of absence.
- **Smallest sufficient response.** Request the smallest sufficient tool response using the supported filtering, projection, pagination or selective processing. Prefer references over repeating an available payload; where authorized, use Code Mode to filter intermediate results. Mandatory reads, evidence and review requirements, permissions, incomplete retrieval and the query discipline above are unchanged.

## Applicable analysis tools (HARD RULE)

- Use the project's configured cache-retrieval, structural-search and source-pattern analysis tools when they answer an applicable question within the assigned role and scope. Do not substitute connectivity probes or ceremonial calls for analysis. Unrelated Markdown-only work needs no code scan. State justified non-use, unavailability or an unresolved permission boundary briefly in the existing handoff; create no second tracker.
- Before use, inspect the actual exposed operation and its input contract, effective permissions and role restrictions. Configuration alone does not prove effective per-role exposure. Approved read-only MCP analysis is not shell, interpreter, network, test-runner, installation or mutation authority; it cannot bypass any execution ban, data-access restriction or owner gate. Report missing exposure or authority rather than inventing a grant or changing permissions.
- Cache retrieval is project-scoped and subordinate to current repository sources and the saved-research workflow. Validate relevant cached claims against their authoritative sources; a cache miss is not evidence of absence. Durable workflow knowledge belongs at its repository owner, never only in memory. Cache writes require separate authorization and existing memory-store discipline. ODD execution and resumption never depend on cache availability.
- Use structural search for syntax-dependent questions such as call shapes, imports or declarations; use ordinary text search for literal prose and simple names. Bound the searched root, language, pattern and returned matches to the question. Read surrounding source and required dependencies before conclusions; matches alone establish neither architecture nor test conformance. Structural analysis is read-only: no rewrite or autofix.
- Use source-pattern analysis when an explicit rule can test a relevant source-risk or correctness question within the existing audit scope. Supply locally scoped rules and targets, preserve configured privacy/telemetry controls and use no autofix. Do not broaden to remote services, auto-selected rules or supply-chain scans on the strength of tool availability. Pattern findings supplement, never replace, dependency/advisory evidence, full required reads or an independent review.
- Keep bounded evidence in the existing report: actual executor and operation, purpose, exact query/pattern/rule or a stable cited artifact, target paths and content/revision identity, result and truncation/skips/errors, limitations and their effect on the conclusion. For supplied-content analysis, identify the exact source and any excerpts/transforms; a path label is not proof the tool read that file. Zero matches means only no matches under the stated inputs, not security-clean, CVE-clean or runtime adoption. Reuse current attributable evidence where sufficient; failures and unsupported operations are limitations, not successful checks.

## Screenshot-ready output

- When a finding will be used as image evidence, format the query for readability: limited columns, readable joins, sensible row count, projection limited to cited fields plus filter keys.
- Browser evidence: capture full URL + high-res; never rely on the requester's embedded image as primary evidence.

## User-Authority-Only rule

Never apply a workaround, fix, or state mutation on the strength of prior art alone. Discovery → present evidence + recommended action. User approves → the work is executed.

A decision the user's own authority owns — scope, the accepted meaning of a requirement, an accepted risk, a roster change, a release boundary — is the user's to make, and a coordinator that reaches it before the user answers has taken a decision that was not its own. Present such a decision with the evidence, the bounded options and a recommended default before dependent work proceeds, and record the answer where the change record keeps it. A decision the repository already determines is not the user's and is not escalated; resolve it from the governing rules and continue.

## Artifact naming (HARD RULE)

Name a business artifact for the predicate or use case it expresses, not for the mechanism that implements it, the storage it sits in, or the component that consumes it. For example, `order-eligibility.json` names the predicate "eligible to order," unlike `order.json` (the content that is ordered) or `order-store.json` (the storage that records it).

## Delivery readiness and findings

A delivery is **ready** when every applicable guarantee is established — by its required check having passed, or by an alternative procedure that establishes it when that check could not execute, under `.aicore/core/knowledge/agent-workflow.md` → `### Verification contingency` — and no `BLOCK` finding is open. It is **not ready** when any required check failed, any applicable guarantee remains unestablished, any required test-plan item is unchecked, or any `BLOCK` finding is open. Availability never decides readiness, and an instrument that did not execute is never reported as passed. An independent review is not a required check; a delivery without one can be ready, and the absence of a verdict never blocks.

- **Findings require disposition.** For every finding a review returns, record its ID, severity, status and evidence. Status vocabulary: `🔴 OPEN` · `✅ FIXED (round <N>)` · `⏸ DEFERRED → <destination>` · `✖ REJECTED (not a defect)`.
- Apply `## Finding disposition (HARD RULE)`; deferral requires explicit user authority and a named durable destination, never "ignore".
- **Account uniquely.** `Counts: fixed <F> · open <O> · deferred <D> · rejected <R> (of <M>)`, counting each ID once in its current status. A proposed deferral counts as open.
- **A review round is reported when it happens.** A user-requested review's result is reported once, in the combined summary below; no per-round ceremony is owed when no review ran.

## Message presentation

Three message types cover every user-facing status report:

1. **Progress** — communicate material results, evidence, changed scope, blockers and next action when useful. Routine step transitions need no report. Never omit a pending check or blocker from the relevant status.
2. **Findings or blocked** — something unresolved needs adjudication: the findings table below with one unique `Counts:` line. Blockers, checks, and decisions are reported outside the finding counts.
3. **Completion** — report delivered scope, verification, deferred items and relevant next options when the authorized scope is exhausted, or use the ready message below when no scope remains open. When a mandatory closure action is still outstanding, name that action and do not claim the work as fully closed.

**Round summary** — one combined message when a review ran or findings exist: first line + the findings table + `Counts:` line + readiness verdict + PR state + concrete next action + `Needs your decision: none | <items>`. Render tables directly, never inside code fences.

- **First line:** `Unresolved findings: <U> of <M> — open <O>, deferred <D>; <readiness state>` — a reader who reads only this line knows whether anything is unresolved or blocking, including failed, pending or unavailable checks even when `U` is zero.
- **Findings table columns, exactly:** `ID | Finding | Severity | Status | Evidence | Owner / next action | Needs your decision?`.
- **Evidence:** cite concrete head-bound evidence. `FIXED` identifies the remediation; `DEFERRED` identifies its durable destination and the user authority; `REJECTED` preserves the refutation evidence and carries the literal command output that settles it, so the user can audit the judgement.

**Ready message** — only when every applicable guarantee is established, zero findings are open, and the only outstanding decision is delivery:

- `Review: <historical verdict> at <reviewed candidate>; current findings: 0 open` when a review ran, or `Review: none requested — verification is automated plus self-review`. Do not represent a historical verdict as the verdict on a later candidate; identify later corrections as author-verified.
- `Required checks: all verified — naming any guarantee an alternative procedure established`
- `Blockers: none`
- `Needs your decision: <merge / publish / stop>`

Do not show an empty findings table. If findings existed, an optional `Fixed: <N> · Open: 0` count may accompany the ready message; verified fixed and rejected history stays in the durable delivery record.

**Decision consultation.** A significant technical decision that reaches the user carries one compact block; it creates no new message type, no new tracker, and no new gate. The block names, in this order, what was decided, why, the alternatives considered and why they lost, the cited evidence, the remaining risk, and whether the user must decide: `Decision` · `Why` · `Alternatives considered` · `Evidence` · `Residual risk` · `Your decision needed`. The final field states the gate outcome and reads `no — proceeding` or `yes — affected work stopped pending your answer`. The block rides inside the Progress format only when the outcome is `no — proceeding`; when the outcome is `yes` it accompanies the authorization request, which is a blocking interaction rather than a status report.

**Distinct concepts.** A **finding** is a rule-grounded defect or gap needing disposition. **Severity** is text (`BLOCK`/`ADVISORY`) attached to a finding. A **blocker** is an unmet prerequisite preventing the affected operation. Name its resolution owner and next action: agent-resolvable blockers are resolved within existing authority, not automatically escalated to the user; user-only blockers name the exact required user action. A **check** is verification evidence that is passed, failed, or unavailable; unavailable means it did not execute, so it establishes nothing by itself and stays distinct from a check not yet attempted. A **decision** is a user-only choice. Findings, checks, and decisions are separate: zero findings never means ready while a required check is pending or a decision is outstanding. A missing independent reviewer is none of these.

**Delivery stage.** A status report states which stage the work actually reached; the stages themselves and their order are owned by `.agents/skills/odd-workflow/SKILL.md` `## Completion stages`. Planning, analysis, a plan or a stated intent is not a stage, and a report that cannot name the stage it reached names the stage it did not reach and why.

**State emojis.** Emojis mark state, never severity, and never replace required text.

| Emoji | State                    |
| ----- | ------------------------ |
| ✅    | COMPLETE / FIXED / PASS  |
| 🟡    | IN PROGRESS / PENDING    |
| 🚧    | BLOCKED                  |
| ⏭️    | NOT APPLICABLE / SKIPPED |
| 🔴    | OPEN                     |
| ⏸     | DEFERRED                 |
| ✖     | REJECTED                 |
| ❌    | FAIL / ERROR             |
| ⚠️    | ADVISORY                 |
| ❓    | DECISION REQUIRED        |
