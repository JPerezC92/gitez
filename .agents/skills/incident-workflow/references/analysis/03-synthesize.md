# Synthesize — Ticket <ID>

> **Execution model:** by default Cipher 🔓 (Lead Orchestrator) executes this step directly and is not gated on an assignment. When separate work was explicitly authorized, the step runs under that instance's assignment; a recorded assignment procedure never authorizes delegation by itself.

> **Owner:** Cipher 🔓 (Lead Orchestrator), or the explicitly assigned synthesis writer in a delegated run
> **Pre:** `02-investigate.md` exists; ≥1 hypothesis has `Confirmed: yes` or all are `inconclusive`; `Phase` is `investigate`; the investigate step's Gate is satisfied and its header advanced. In a delegated run, additionally: investigation's current outputs, gates and counter snapshot accepted, prior resource-use cessation observed, and this synthesis instance explicitly assigned.
> **Reads:** `01-identify.md`; `02-investigate.md`; `.aicore/core/knowledge/escalation-policy.md` (contract and this project's routing matrix/mappings)
> **Writes:** `03-synthesize.md` (filled); updates `state.md` (`Phase`, `Updated`)

## Execution ownership and accepted join

The default route is direct execution: Cipher 🔓 (Lead Orchestrator) reads the investigation results, states the root cause, decides whether derivation is needed, drafts the response surface and writes `03-synthesize.md` and `state.md` itself. Direct execution creates no assignment and no join to accept; Cipher keeps the single budget and records the evidence it obtained.

For a delegated run, record workflow/ticket, task/instance, accepted predecessor/input identities, exact writes/other access, allocated destinations, gates, continuation/join owner and capacity/accounting owner in existing Markdown or the dispatch. This assigned synthesis instance is sole writer of the named working files, and Cipher 🔓 (Lead Orchestrator) remains the acceptance/accounting owner. Read stable accepted investigation and supporting results with separate attribution; do not reset or independently mutate hypothesis/query/rerun counters.

When further evidence is necessary, both modes return to the investigation procedure under the same H1→H2→H3 order, evidence requirements, allowances and stop conditions. Direct execution returns directly: Cipher re-enters the investigation procedure rather than reporting to a coordinator. A delegated instance returns to its coordinator through the existing order and allowances. Neither route authorizes parallel or competing hypotheses, an additional query beyond the existing allowance, or scope expansion.

Hold outputs and dependencies stable through review; relevant changes invalidate affected evidence and joins. Return current input/output identities, actual counters, gate evidence and resource-use status for coordinator acceptance before downstream work in a delegated run. Supporting workers have no state-write grant. Inbound `downloads/` and response `screenshots/response-N/` destinations, reports, response drafts, durable records, registers and browser/auth sessions retain their own exclusive resource assignments; a step return does not transfer them implicitly.

## Steps

1. Read the `02-investigate.md` verbatim results. Identify the confirmed hypothesis (or the most-supported inconclusive if no confirmation).
2. State the root cause in ≤3 bullet lines, each labeled `Fact` (direct evidence) or `Hypothesis` (partial evidence + refutation criteria cited). When the cause is not determined within scope, state that as the labeled finding with the applicable scope limitation; never state an unevidenced cause.
3. Decide whether any derivation is needed. If none is needed, record the evidenced rationale and N/A for target, row and mappings; do not invent a route. When the current evidence establishes a verified recurrence of an existing diagnostic pattern, consider the durable case references of the identified problem and determine whether an appropriate reference incident is already undergoing further investigation before recommending another escalation. Where the correspondence and the reference status are established, consider association with that incident under the destination's existing capabilities, routing rules and authorization requirements; do not automatically associate incidents, infer an identical root cause, merge distinct problems or suppress a justified escalation. Where association is unsupported or unavailable, record the limitation and follow the existing applicable routing procedure. When recommending or executing a route, read `.aicore/core/knowledge/escalation-policy.md`, select an evidenced project routing row and cite its locator and evidence/gaps. Reference any already-identified problem without changing diagnostics' verdict. Verify required fields, target/team and tool mapping against current evidence, or justify N/A where optional. Record proposed action, tool, authorized owner and approval separately from actual execution. Required approval can remain pending for a recommendation, but execution requires the canonical evidence, mappings and approval.
4. Identify the response surface: what the visible note must convey — symptom confirmed, root cause (labeled), recommended action, derivation target. ≤15 lines total including the derivation call. When no derivation is needed, the surface conveys the confirmed cause and the recommended action without a routing call. When the cause is undetermined, the surface conveys the confirmed signature and the continuation of the investigation rather than a corrective action, and an escalation conveys neither a confirmed code or configuration defect nor a required fix.
5. Write `03-synthesize.md`: root-cause block (Fact/Hypothesis labeled), derivation decision, response surface.
6. Run completed-step validation and satisfy the applicable gates — Cipher's own verification in direct execution, the coordinator's acceptance in a delegated run — and only then update `state.md`: `Phase: synthesize`, `Updated: <now>`, and run full validation. Preserve the accepted incident counter snapshot.

> **Evidence rule:** symptom evidence alone does not establish root-cause equivalence or authorize a fix. Any supported root cause must be labeled `Fact` or `Hypothesis` under Step 2 and meet the applicable evidence bar; a fix requires user approval.

## Output

- **Artifact:** `03-synthesize.md` (filled).
- **Schema:** root-cause block (≤3 bullets, each labeled Fact/Hypothesis), evidenced no-derivation decision or named target with row/source and verified mappings, proposed action/tool/authorized owner/approval and separate actual execution status, response surface (≤15 lines). Symptom evidence alone is never represented as root-cause proof or fix authorization.
- **Derivation decision:** either `No derivation needed — <evidenced rationale>` with target, team, row and mappings recorded as justified N/A, or the named target with its row, evidence and verified mappings.
- **Handoff:** task/instance, consumed input/output identities, accepted supporting results, unchanged counter snapshot, validator/gate evidence and resource-use status. Accept all screenshot producer results and existing local files before response drafting; files for the response being drafted must exist under that response's `screenshots/response-N/` first. Before collapse, require the accepted finished producer/consumer results, prior approved register mutation, durable retention, current pre-close/semantic gates and the exact `Close out now` authorization — plus, in a delegated run, no active working-file user and observed cessation. Synthesis never authorizes deletion or fixes.

## Root cause

- **[Fact/Hypothesis]:** <root cause bullet 1>
- **[Fact/Hypothesis]:** <root cause bullet 2 — if needed>
- **[Fact/Hypothesis]:** <root cause bullet 3 — if needed>

## Derivation decision

<!-- Either state the evidenced reason no derivation is needed, or fill the routing fields. Never invent a route to satisfy this template. -->

- **Target:** <named from the escalation matrix, or N/A when no derivation is needed>
- **Target team:** <team or justified N/A>
- **Rationale:** <evidenced route or reason no derivation is needed>
- **Matrix row / source:** <selected routing row and input identity, or justified N/A>
- **Current evidence / gaps:** <ticket-specific citations satisfying the row; unresolved requirements explicitly stated>
- **Required ticket fields / verified mapping:** <field names and required values/IDs with current mapping evidence, or justified N/A>
- **Proposed action / tool / authorized owner:** <recommendation and verified ticket-system mappings, or justified N/A for an unneeded tool>
- **Approval status:** <required approval and its evidence, pending/not obtained, or justified N/A under the contract; never infer approval from routing or field selection>
- **Actual execution:** <not executed, or observed tool result and action/status evidence from the authorized executor; never the recommendation alone>

## Response surface (≤15 lines)

<what the visible note must convey — symptom, root cause labeled, action, derivation target>

## Gate

- ⬜ Root-cause bullets present and labeled Fact or Hypothesis
- ⬜ Derivation decision recorded as either an evidenced no-derivation rationale or a named target (not "TBD") with its routing evidence
- ⬜ When routing is needed, selected row/source and current evidence/gaps recorded under `.aicore/core/knowledge/escalation-policy.md`; diagnostic verdict unchanged and generic conditions require no invented problem ID
- ⬜ Required fields/values/IDs, target/team and tool mappings verified or justified N/A; proposed action/authorized owner/approval distinct from actual execution evidence; unmet requirements block the affected execution
- ⬜ Response surface ≤15 lines
- ⬜ Symptom evidence alone is not represented as root-cause proof or fix authorization; root-cause claims meet the evidence bar and fixes require user approval
- ⬜ Stable relevant investigation/supporting results accounted for; sole writer, conserved accounting and completed-step validation confirmed before the header advances
- ⬜ Files for the response being drafted exist under `screenshots/response-N/` and accepted producer outputs precede drafting; in a delegated run, downstream ownership transfers additionally require observed prior-user cessation and explicit coordinator assignment

## Abort conditions

- All `02-investigate.md` verdicts are `inconclusive` AND no partial evidence is sufficient for a labeled hypothesis → halt; Cipher 🔓 (Lead Orchestrator) escalates without a response surface.
- Halt if symptom evidence alone would be represented as root-cause proof or a user-authorized fix.
- When routing is needed, missing escalation owner/row/target, required evidence or mapping, or ambiguous routing → report the gap and block the affected execution; never guess a target or complete the named-target gate with a placeholder. Missing required approval blocks the affected action, not an otherwise evidenced recommendation. Read-first verification and required approval must precede any affected action; synthesis itself grants no execution authority.
- Stale/incomplete/still-mutating predecessors, conflicting access or, in a delegated run, unobserved prior-user cessation → report `BLOCKED` before transition, transfer or collapse; do not infer acceptance, and do not use the question tool from a delegated run.
