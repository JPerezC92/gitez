# Diagnostic Guidance

## Purpose

Reusable diagnostic queries and identification packs belong in destination-owned storage rather than symptom or problem register rows. The destination chooses the storage path and layout. This document owns the pack content contract; other documents reference it rather than restate it. This document does not define an automated query verifier.

## Register interaction

`.aicore/core/knowledge/diagnostics/symptoms.md` catalogs symptom classes; `.aicore/core/knowledge/diagnostics/problems.md` records evidence-backed problem patterns. A problem row retains a durable `case:` pointer and may reference a reusable identification pack with `pack:<destination-relative-pack-path>`. Register rows contain pointers, not SQL statements or result tables. A pack holds the operations that produced the published evidence and those needed to reproduce it, under the contract in **Query pack content contract** below. For a later `structural` ticket, follow the pack first and evaluate current-ticket evidence; replay with current-ticket keys under destination-owned execution when needed, as directed by `incident-workflow`.

A symptom match does not by itself establish root cause. A new problem record requires a verified observable failure signature supported by sufficient evidence; its cause may remain undetermined, and admission establishes neither root-cause confirmation nor exact identification. A semantically equivalent pattern enriches or links to the existing record instead of filing a second one. Applying a fix requires user approval. `incident-workflow` governs formal incident identification, admission and close-out; `.aicore/core/knowledge/diagnostics/problems.md` owns the register model.

## Query pack content contract

A pack preserves the evidence-reproduction procedure for one published signature. It is not a general troubleshooting procedure for unrelated problems.

- **What it preserves.** The operations that contributed to obtaining the published evidence, and those necessary to reproduce it. The operations may be database queries, API requests, tool operations, object-storage discovery and download operations, scripts that process downloaded files, shell commands, data extraction, filtering, transformation and correlation operations, and evidence-generation operations. The set depends on the investigation, not on a particular technology.
- **Original logic.** The original operation and its processing logic are preserved. Parameterization is allowed where it preserves the original behavior, and the original operation stays identifiable.
- **Distinguished operations.** Each operation is distinguished as executed, parameterized, reconstructed or unverified when applicable. A reconstructed or unexecuted operation is never represented as previously executed or validated, and a limitation is recorded where the original operation cannot be recovered.
- **What it excludes.** Failed attempts, exploratory operations, redundant executions, intermediate versions and unrelated validations that did not contribute to the published evidence are excluded. The pack carries no interpretation of data fields or system behavior beyond the evidence it preserves.
- **Ownership.** Storage, layout, execution technologies and project-specific conventions remain destination-owned. The shared core never names a pack directory.

## Query and evidence safeguards

Follow the bounded-query and evidence rules in `agent-rules`: bound each query, include filter columns in screenshot evidence, verify the target schema and environment, and replace prior-ticket parameters with current-ticket values. Use read-only diagnostics and controlled parameter binding rather than text interpolation or dynamic SQL concatenation. Do not put customer-specific query output in reusable queries; handle raw output under destination policy and protect credentials and sensitive data. Preserve every executed query verbatim during close-out in the ticket record or a cited validations artifact.
