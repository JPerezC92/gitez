---
name: op-agent-creator
description: Create or modify an OpenCode agent (primary, subagent, or dual-use all mode) by collecting mode, system prompt, and permission model; validating name, description, and frontmatter; and writing `.opencode/agents/{name}.md`. Use when the user wants to create, update, rename, or migrate a Claude Code agent to OpenCode.
license: MIT
compatibility: opencode
metadata:
  author: Philip Perez Castro
  version: 1.6.0
---

## Project extensions

### Knowledge hooks

This project's pre-flight knowledge hooks are `agent-rules` and `.aicore/core/knowledge/agent-workflow.md`; skip the workflow entry only when it is not present yet, and declare no other hook here. A destination that holds its own skill-migration reference or skills inventory binds it in its own instructions; this project declares none, and a declared-but-absent hook degrades gracefully.

### Claude Code migration

An existing Claude Code agent spec lives at `.claude/agents/{name}.md`. Migrating it maps Claude Code fields to OpenCode fields:

| Claude Code                        | OpenCode                                                                                                       |
| ---------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `name`                             | `name` (file name becomes agent name)                                                                          |
| `description`                      | `description`                                                                                                  |
| `team`                             | dropped (not an OpenCode concept)                                                                              |
| `tools: Read, Write, Edit, ...`    | `permissions` rules — e.g. `{ action: read, resource: "*", effect: allow }`                                    |
| `model: sonnet/opus/haiku/inherit` | `model: provider/model-id` (map `sonnet` → `anthropic/claude-sonnet-4-20250514`, etc.)                         |
| `color`                            | `color`                                                                                                        |
| (no mode field)                    | `mode: subagent` (this skill's migration-intent selection for child agents, not the OpenCode omission default) |

Source-harness cleanup is outside this skill's write scope: preserve `.claude/agents/{name}.md` and mark it read-only in the migration preview. Any later deletion or move is a separate owner-run operation. Preview, confirmation, execution, and prevalidation steps for this sub-flow are described in the migration workflow. The `op-agent-creator` does NOT modify `.claude/agents/*.md` (that is Cipher 🔓 (Lead Orchestrator) territory, executed as a separate agent-spec change).

### Example model identifiers

Illustrative concrete model IDs used in this project's examples: `anthropic/claude-sonnet-4-20250514`.

## Pre-flight: Autoload guidelines

Load the guidelines below into the working context when they exist in the project. **Missing files degrade gracefully** — see Step 0.4. This skill is self-contained: the essential agent-contract checklist is embedded in Step 6, so a project without the reference files can still scaffold valid agents. Read only what the work needs: a file already resident in this runtime is not read again, and `agent-workflow.md` is read only when its authority map or file-size rule applies to the spec being written.

### Step 0.1 — Identify scenario

Classify the requested operation as exactly one of:

- `create` — new agent at `.opencode/agents/<name>.md` (no prior file exists)
- `modify` — existing OpenCode agent being edited; the current `<name>.md` exists at the path
- `migrate` — copying a Claude Code agent from `.claude/agents/<name>.md` to `.opencode/agents/<name>.md`
- `rename` / `add-prefix` — net effect is create + delete; treat as `modify` of the source plus `create` of the target

### Step 0.2 — Read when present (regardless of scenario)

| File                                                           | Why                                                                                  | If absent                                                                                   |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------- |
| This project's shared-rules reference (see Project extensions) | Roster ownership table (per-agent rule boundaries); already resident in this runtime | Skip; do not invent competing shared rules                                                  |
| This project's agent-workflow entry (see Project extensions)   | Authority map; keep files small; do not copy owner rulebooks                         | Skip; do not invent a competing workflow                                                    |
| A declared destination hook (see Project extensions), if any   | Field deltas, metadata defaults, inventory and uniqueness check                      | Skip; use the embedded rules in this skill and check uniqueness against `.opencode/agents/` |

### Step 0.3 — Conditionally read

| Trigger                                   | File                                                               | Why                                                                                                      |
| ----------------------------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------- |
| Scenario = `modify`                       | `.opencode/agents/<name>.md`                                       | Surface current spec before rewriting; preserve tone/structure unless explicitly changing                |
| Scenario = `migrate`                      | The Claude Code agent's file                                       | Source of truth for the conversion; inspect its persona-bearing prose for the target runtime's manner H4 |
| Agent will have specific permission rules | another existing agent as live reference (consulted at write-time) | Permission-rule semantics reference                                                                      |

### Step 0.4 — Missing-file handling (degraded mode)

If any Step 0.2 file is absent, proceed in **degraded mode**: rely on the embedded agent-contract checks (Step 6) and the rules in this skill. Note the gap in the post-edit audit section. Do NOT stop and block on a missing reference file — this skill must be usable in any project that ships it.

## What I do

Create a new OpenCode-native agent under `.opencode/agents/{name}.md`. The agent can be a **primary agent** (main session), a **subagent** (child session through the `subagent` tool), or **all** (either primary or child session). I collect the mode, system prompt body, permission rules, and optional platform configuration (model, steps, color, hidden flag, etc.); validate against OpenCode guidelines; and write the agent markdown file. A separate, non-default sub-flow migrates Claude Code agent specs to OpenCode.

## When to use me

- User wants to create a new OpenCode agent.
- User wants to define a custom subagent for a specific task.
- User wants to add a primary agent with a custom model or toolset.
- User wants a dual-use agent that supports both primary and child sessions (`mode: all`).
- User wants to set up an agent with restricted tool access (read-only, no bash, sandboxed, etc.).
- User wants to migrate a Claude Code agent spec to OpenCode format.
- Keywords: "agent", "subagent", "primary agent", "OpenCode agent", "custom agent", "@ mention", "Task tool", "permission model", "tool access", "restricted agent", "hidden agent".

## Steps

1. Take `name` from the request; if missing, report to Cipher 🔓 (Lead Orchestrator).
2. Validate `name` immediately:
   - 1–64 characters
   - Matches `^[a-z0-9]+(-[a-z0-9]+)*$`
   - Does not start or end with `-`
   - Does not contain `--`
   - Will become the file name (no `.md` extension in the YAML `name` field)
   - Is unique in `.opencode/agents/` (project-local check; the creator cannot check global paths — the user must ensure uniqueness across all locations)
   - If a file already exists at `.opencode/agents/{name}.md`, stop and report to Cipher 🔓 (Lead Orchestrator): overwrite, pick a different name, or abort. Never invoke the user-facing `question` tool from a delegated run.
     - **A.** Overwrite the existing file
     - **B.** Pick a different name
     - **C.** Abort
3. Require an explicit authored `mode`: `primary`, `subagent`, or `all`. If mode is missing, report to Cipher 🔓 (Lead Orchestrator); select **subagent** when the request already implies child-only intent, and write that value explicitly. This is the skill's intent-based selection, not the platform default: OpenCode V2 defaults a new custom agent to `primary` when mode is omitted ([Agents / Modes](https://opencode.ai/docs/agents)).
4. Branch to the matching sub-flow (primary, subagent, or all) — see sections below.
5. **Step 5 — Consistency check.** Verify the agent's `description` frontmatter field covers every major capability declared in the body (system prompt). A **subagent** description states WHAT it does and WHEN to dispatch it. A **primary** description is a brief behavioral summary, not a skill-style `Use when …` trigger. An **all** description satisfies both: a behavioral summary plus WHAT it does and WHEN to dispatch it as a child. For example:
   - If the body says "I review pull requests" but the description says "I write docs" → mismatch.
   - If the body is restricted to read-only tools but the description says "I edit and run tests" → mismatch.
   - If a capability is missing from the description, stop and report to Cipher 🔓 (Lead Orchestrator): auto-update, let the user edit, or abort. Never invoke the user-facing `question` tool from a delegated run.
     - **A.** Auto-update the description with a recommended addition
     - **B.** Let the user edit manually
     - **C.** Abort agent creation
6. **Step 6 — Pre-validation (agent-contract subset).** Generated specs must cite `agent-rules` `## Clean architecture (language-agnostic) (HARD RULE)` and must not tell a language section to suspend it. Before writing, run these checks against the fully built agent definition. The agent runtime-spec contract (the section set defined in this skill) is authoritative; reference it for full text:

   ```
   - [ ] File is `.opencode/agents/<name>.md` — a single markdown file, not a folder
   - [ ] Frontmatter `name`, when present, matches file basename and is kebab-case; omitting it leaves the path-derived agent ID
   - [ ] `description` 1-1024 chars, no `<`, `>`; subagent WHAT + WHEN to dispatch; primary behavioral summary, not a skill trigger; all satisfies both capability-based requirements
   - [ ] No `claude-` or `anthropic-` prefix
   - [ ] No unfilled `{...}` placeholders
   - [ ] Total under 5,000 words; body under 500 lines; static blocks >30 lines extracted
   - [ ] Contract: frontmatter has `name`, `description`, and explicit `mode` (`primary` | `subagent` | `all`); all passes the relevant checks for both capabilities without expanding permissions or role authority
   - [ ] Contract: frontmatter carries no repository version metadata — neither `version` nor `local-version` is a platform field or an authored value here
   - [ ] Contract: technical framing present — H1 as the first line of the body, no persona reference line, and a governed roster spec's manner carried as a `### Working manner` H3 at the end of `## Your Role` (no `> **Rule layout:**` marker). This applies to an agent definition only: a root instruction document such as `AGENTS.md` is a different format, project-owned, with one title and no frontmatter contract
   - [ ] Contract: if the Rulebook states language-specific rules, it opens with a language-agnostic subsection before the first language section, and no language section suspends the clean-architecture contract
     - [ ] Contract: follow the runtime-spec section contract defined in this skill — do not invent a competing layout. A distributed definition is delivered whole: the destination owns no part of it. A governed roster spec carries all eight H2s — Your Role, Roster Context, Rulebook, Workflow, Tools and References, Output Format, Stop and Report, Hard Rules — and a custom non-roster spec omits `## Roster Context` explicitly and keeps the other seven; `## Hard Rules` carries that spec's hard prohibitions. The authored order belongs to the spec being written: an existing runtime is never restructured to satisfy a sequence, and no order is imposed on a new one. Persona-bearing manner lives in the runtime that owns the role — a `### Working manner` H3 inside `## Your Role`, never a separate profile file or reference line; shared conduct belongs to the root runtime. A command named in the body is a reference form, not a grant; the configured grant is the agent's effective permission rule set, wherever its rules are declared (`## Frontmatter contract (OpenCode V2)` → _Where the rules live_).
   ```

   If any check FAILS, fix safe defects or report to Cipher 🔓 (Lead Orchestrator) before the write step (Step 10). Never invoke the user-facing `question` tool from a delegated run. Mandatory portable requirements, runtime validity, and shared/core agent-contract obligations cannot be waived by a generic override. A legitimate discretionary project-local exception must be explicitly permitted by its owning rule, approved by its authorized owner, and recorded with scope and rationale; it resolves that local choice, never a mandatory-check failure or a conflict with core. If the authority or applicability is unclear, stop and report rather than treating the check as optional.
7. If issues are found, stop and report to Cipher 🔓 (Lead Orchestrator) with a short recommendation: auto-fix if safe, request a corrected value, or abort.
   - **A.** Auto-fix the issue if safe
   - **B.** Let the user provide a corrected value
   - **C.** Abort agent creation
   - Include a short recommendation for each issue.
8. Apply the chosen fix and re-run the final prevalidation. Repeat until no issues remain or the user aborts.
9. Create the directory `.opencode/agents/` if it does not exist.
10. **Step 10 — Write file.** Write to `.opencode/agents/{name}.md` only after all mandatory checks pass and any permitted discretionary local exception is resolved and recorded under Step 6. Any unresolved or mandatory failed check halts the write and is reported to Cipher 🔓 (Lead Orchestrator); an override does not authorize a noncompliant spec.
11. Re-read the file to confirm it exists, frontmatter parses, and the file name matches the `name` field.

## Argument collection form

When the initial `name` or `mode` arguments are missing, invalid, or ambiguous, report to Cipher 🔓 (Lead Orchestrator) — never invoke the user-facing `question` tool from a delegated run.

### Fields

| #   | name   | type     | description                                 | validation                                                                                              | options                                                                                                                                                                                     |
| --- | ------ | -------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | `name` | `text`   | Agent file name                             | `^[a-z0-9]+(-[a-z0-9]+)*$`, 1–64 chars                                                                  | First option = parsed value with "(Recommended)" suffix                                                                                                                                     |
| 2   | `mode` | `choice` | Main, child-only, or dual-use session agent | Explicit `primary`, `subagent`, or `all`; recommend subagent only for request-implied child-only intent | `[{ label: "primary", description: "Main session" }, { label: "subagent", description: "Child session through subagent tool" }, { label: "all", description: "Primary or child session" }]` |

### Trigger conditions

| Trigger                | Example                                                         |
| ---------------------- | --------------------------------------------------------------- |
| **Missing arg**        | Name not provided, or mode not stated                           |
| **Validation failure** | Name fails regex (e.g., uppercase, underscores, double hyphens) |

Clean parse + clean validation = **no form** — agent proceeds directly. Later missing decisions are reported to Cipher 🔓 (Lead Orchestrator), not asked via the user-facing `question` tool on a delegated run.

## Frontmatter contract (OpenCode V2)

A Markdown agent's frontmatter accepts the same fields as an `agents` configuration entry, plus an optional `name` string. V1 frontmatter is deprecated: write V2 fields only.

| Field         | Meaning                                                                                                                                                                 |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `description` | string; OpenCode shows it to the model choosing a subagent                                                                                                              |
| `mode`        | `primary`, `subagent`, or `all`                                                                                                                                         |
| `model`       | `provider/model` with an optional `#variant`, e.g. `opencode/deepseek-v4.1-flash#review`                                                                                |
| `permissions` | ordered rules array; see below                                                                                                                                          |
| `steps`       | positive integer; the model-step allowance before a forced summary                                                                                                      |
| `hidden`      | boolean visibility option for listings and the subagent catalog; never a security boundary                                                                              |
| `color`       | six-digit hex value                                                                                                                                                     |
| `disabled`    | boolean; removes the agent at that point in configuration loading                                                                                                       |
| `request`     | `headers` / `body` overlay. V2 preserves it but does not send it with model requests, so sampling settings belong on a model variant, never here                        |
| `name`        | optional string; overrides the path-derived agent ID. Omit it, or keep it equal to any `agents.<id>` key in the configuration, so both definitions merge into one agent |

The document body is the agent's `system` prompt. Do not add a `system` frontmatter field to a Markdown agent.

A file is read as one format. When its frontmatter contains any of `permissions`, `request`, `system`, or `disabled`, OpenCode reads it as V2 and ignores V1 fields in it — `tools`, `permission`, `temperature`, `top_p`, `prompt`, `disable`, `maxSteps` — logging a warning. Convert a file's frontmatter all at once instead of mixing formats.

### Where the rules live

An agent's **effective permission grant** is the merged, ordered rule set the platform evaluates — not the contents of any single file. Global `permissions` rules apply first, agent rules are appended after them rather than replacing them, and the last matching rule wins. A Markdown agent and a matching `agents.<id>` configuration entry merge into one agent (the `name` and the configuration key must agree), and their `permissions` arrays append. Rules may therefore be declared in this frontmatter, in the matching configuration entry, or both, and any of those arrangements is a valid configured grant.

The current OpenCode documentation states that agent definitions merge in configuration order and that permission rules append; it does not state an ordering between a Markdown file's rules and its matching configuration entry, both of which are agent rules. Do not assert one. This skill's own write scope — it authors agent files only — is repository policy, not a platform requirement that the grant live here.

There is no `version` field: an agent definition carries no repository version metadata.

### Permission rules

Each rule is `{ action, resource, effect }`: `action` names the tool or permission action, `resource` is the path, command, agent ID or other value matched by it, and `effect` is `allow`, `ask`, or `deny`. Both `action` and `resource` accept wildcards.

Rules are evaluated in order and **the last matching rule wins**, so a broad rule goes before its exceptions. The actions this skill writes are:

| Action                  | Covers                                              |
| ----------------------- | --------------------------------------------------- |
| `shell`                 | Shell commands                                      |
| `edit`                  | Edit, write and patch tools                         |
| `subagent`              | Child agents; the `resource` is the target agent ID |
| `read`, `glob`, `grep`  | Local discovery tools                               |
| `webfetch`, `websearch` | Web tools                                           |
| `skill`                 | Skill loading                                       |
| `external_directory`    | Paths outside the project                           |

An `*` action with an `*` resource is a valid broad rule. `read`, `edit`, and `external_directory` resources expand `~` and `$HOME`; `shell` resources remain raw command text. V2 accepts `lsp` configuration but runs no language servers and exposes no LSP tools, so no `lsp` permission action is authored.

**V2 does not ask before access outside the project.** Write `{ action: external_directory, resource: "*", effect: "ask" }` (or `deny`) whenever the agent must keep that boundary; never describe an agent as confined to its worktree while relying on the platform default.

The V1 action names differ: `bash` is now `shell`, `task` is now `subagent`, and `write`/`patch` are now `edit`. A V1 key in a V2 file is ignored with a warning, leaving the agent less restricted than its prose claims.

## Sub-flow: primary agent

Take each field from the request; report missing required fields to Cipher 🔓 (Lead Orchestrator), then build the frontmatter:

| Field         | Required? | Notes                                                                                                                                      |
| ------------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `mode`        | yes       | must be `primary`                                                                                                                          |
| `description` | yes       | 1–1024 chars; brief behavioral summary, NOT a usage trigger                                                                                |
| `model`       | optional  | `provider/model` with optional `#variant`; defaults to the globally configured model                                                       |
| `color`       | optional  | six-digit hex                                                                                                                              |
| `steps`       | optional  | positive integer; model steps before a forced summary                                                                                      |
| `disabled`    | optional  | `true` to disable the agent                                                                                                                |
| `permissions` | optional  | take rules from the request; a typical boundary covers `edit`, `shell`, `webfetch`, `websearch`, `skill`, `subagent`, `external_directory` |

> `hidden` controls visibility across modes, not security; do not reject it solely because mode is `primary`.

## Sub-flow: subagent (request-implied child-only intent)

Take each field from the request; report missing required fields to Cipher 🔓 (Lead Orchestrator), then build the frontmatter:

| Field         | Required? | Notes                                                                                           |
| ------------- | --------- | ----------------------------------------------------------------------------------------------- |
| `mode`        | yes       | must be `subagent`                                                                              |
| `description` | yes       | 1–1024 chars; WHAT it does and WHEN to dispatch it                                              |
| `model`       | optional  | defaults to the model of the invoking primary agent                                             |
| `color`       | optional  | six-digit hex                                                                                   |
| `steps`       | optional  | positive integer                                                                                |
| `disabled`    | optional  | `true` to disable the agent                                                                     |
| `hidden`      | optional  | controls visibility in normal listings, interactive discovery, and the subagent catalog         |
| `permissions` | optional  | typically more restrictive than primary; a `subagent` rule names the child agents it may launch |

## Sub-flow: all (primary or child session)

Require `mode: all` explicitly. Collect the shared fields from the primary and subagent sub-flows once; apply all relevant checks according to both capabilities. The description must summarize primary behavior and explain WHAT the agent does and WHEN to dispatch it as a child. For an omitted model, distinguish primary session model selection from child inheritance rather than assuming one context's default applies to both. `hidden` remains a visibility option across modes.

Use only the requested or evidenced permission configuration and existing role authority. Do not union permissive examples, inherit the most permissive branch, broaden grants, or add delegation rights because the agent is dual-use. Preserve applicable restrictions for both contexts; if requirements conflict or a required choice is unresolved, stop and report to Cipher 🔓 (Lead Orchestrator) before writing. Run the shared consistency and mandatory prevalidation checks once against the complete dual-use definition.

## Validation rules (centralized)

| Field         | Rule                                                                                                                                       |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `name`        | `^[a-z0-9]+(-[a-z0-9]+)*$`, 1–64 chars, no leading/trailing `-`, no `--`; absent or equal to the path-derived ID                           |
| `description` | 1–1024 chars                                                                                                                               |
| `mode`        | Explicit `primary` \| `subagent` \| `all` required by this skill; platform omission default for a new custom agent is `primary`, not `all` |
| `color`       | six-digit hex `#RRGGBB`                                                                                                                    |
| `steps`       | positive integer                                                                                                                           |
| `hidden`      | boolean, visibility option across all modes; not a permission grant                                                                        |
| `disabled`    | boolean                                                                                                                                    |
| `model`       | `provider/model` with optional `#variant`                                                                                                  |
| `request`     | `headers` / `body` overlay; preserved but not sent, so it is never where a restriction or sampling value is placed                         |
| `permissions` | ordered `{ action, resource, effect }` rules; last match wins; see `### Permission rules`                                                  |
| format        | no V1 field — `tools`, `permission`, `temperature`, `top_p`, `prompt`, `disable`, `maxSteps` — beside a V2 field                           |
| `version`     | absent; not a platform field and not repository metadata this skill writes                                                                 |

This table states which fields a written agent may carry. It is a reference, not a grant. Example command strings elsewhere in this skill are reference forms. They do not authorize installing packages, changing permission config, selecting a runner, or executing a command. The grant that is actually configured is the effective permission rule set described under `### Where the rules live` — the merged, ordered rules the platform builds from global `permissions`, a matching `agents.<id>.permissions` entry and this frontmatter — not one file. Editing `opencode.json` / `opencode.jsonc` stays outside this skill's write scope as repository policy, not as a platform limitation.

## Examples

Generated agent files follow the region-delimited section contract defined and authored here. Cite that source; do not treat another skill as a competing standard. No `> **Rule layout:**` marker is used.

A distributed agent definition is raw-bound and delivered whole: the destination owns no part of the file and a synchronization replaces it whole. Technical framing opens with an H1, followed by the section set below. This section contract governs agent definitions; a root instruction document such as `AGENTS.md` is a different, entirely project-owned format with no Core content and no frontmatter contract. `## Hard Rules` carries that spec's hard prohibitions.

A **governed roster spec** carries all eight H2s: `Your Role`, `Roster Context`, `Rulebook`, `Workflow`, `Tools and References`, `Output Format`, `Stop and Report`, `Hard Rules`. This is the single-runtime rule: persona-bearing manner lives in the same file that carries the role, as a `### Working manner` H3 at the end of `## Your Role`, carrying manner and values only — no procedure, no new obligation, no critique of other roles. An H4 is invisible to the section-set test. Conduct shared by every role belongs in the root runtime, never repeated per specialist. A governed roster spec has no separate profile file and no persona reference line.

A **custom non-roster agent** omits `## Roster Context` explicitly, and still keeps `Your Role`, `Rulebook`, `Workflow`, `Tools and References`, `Output Format`, `Stop and Report`, and `Hard Rules` as the body's sections.

Reusable review, documentation and diagnostic rules belong in the definition itself. A distributed definition carries no project part: a destination that needs different behaviour adds its own agent or its own configuration. A command named in the body is a reference form. The configured grant is the effective merged rule set described under `### Where the rules live`. Writing a reference command does not authorize installing packages, editing permission config, or running that command.

### Governed roster spec

A governed roster spec is validated against the section contract in Step 6 and the rules above. This skill ships no rendered roster example: the project's own roster specs are the authority for their layout and manner, and a new roster spec is validated against the contract, never against a copied template.

### Custom and hidden subagent examples

When creating custom or hidden subagents, read this skill's `references/custom-agent-examples.md` before rendering the agent spec. It contains the complete rendered `docs-writer` and `internal-helper` examples; validate new specs against the section contract in Step 6.

## Migration: Claude Code → OpenCode

Use this when the user has an existing Claude Code agent spec and wants an OpenCode equivalent. **This sub-flow is never auto-applied** — the user must explicitly request the migration. The Claude Code field mapping and source-read-only rule live in Project extensions.

### Steps

1. Read the existing Claude Code agent file (frontmatter + body).
2. Map its fields to OpenCode fields (see Project extensions for the concrete Claude Code mapping).
3. Keep the Claude Code agent file read-only. **Manner handling** — there is no separate persona profile to maintain: translate useful persona-bearing prose from the source into a `### Working manner` H3 at the end of the target runtime's `## Your Role`, carrying manner and values only. Never create a separate persona profile file and never add a persona reference line; if existing persona text duplicates shared conduct or resists translation, report the gap to Cipher 🔓 (Lead Orchestrator) instead of guessing.
4. Build a migration preview: list every OpenCode file to create or edit, and show the Claude Code source file as read-only/unchanged.
5. Report the preview to Cipher 🔓 (Lead Orchestrator) for confirmation. Never invoke the user-facing `question` tool from a delegated run.
6. Execute the migration: write `.opencode/agents/{name}.md` with its manner in that same runtime; never move, edit, or delete the Claude Code source file.
7. Run a final prevalidation on the new agent and any edited reference files.
8. If issues are found, stop and report to Cipher 🔓 (Lead Orchestrator) with recommendations.
9. Apply the chosen fix and re-run prevalidation. Repeat until no issues remain or the user aborts.
10. Confirm completion and list all changed paths.

## Relationship to existing skills

| Skill                           | Scope                                                                                                                      | Distinction                                                                                                                                       |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `op-skill-creator`              | Creates new OpenCode skills in `.agents/skills/{name}/SKILL.md`                                                            | Different file shape (folder + SKILL.md vs single .md), different frontmatter fields, different body semantics (skill doc vs agent system prompt) |
| `customize-opencode` (built-in) | Edits or creates opencode config in `opencode.json` / `opencode.jsonc` and files under `.opencode/`, `~/.config/opencode/` | Broader config-ecosystem view; `op-agent-creator` is the focused, interactive, validated alternative for agent creation                           |
| `op-agent-creator` (this skill) | Creates new OpenCode agents in `.opencode/agents/{name}.md` with interactive validation                                    | Focused on agents only; does not touch `opencode.jsonc` (markdown agents are auto-discovered)                                                     |

> The `op-agent-creator` does NOT modify `opencode.jsonc` (markdown agents in `.opencode/agents/` are auto-discovered, no registration needed).

## Troubleshooting

- **Pre-flight file autoload degraded:** the autoload step (Step 0) is conditional — reference files are loaded when present; if any are absent, proceed in degraded mode using the embedded agent-contract checks (Step 6) and note the gap in the post-edit audit section. Silent skip of a present-but-unread file is FORBIDDEN.
- **Agent does not show up after creation**: verify the file is at `.opencode/agents/{name}.md` (not `.opencode/agents/{name}/`), frontmatter has `description` and a valid `mode`, the file name matches the `name` convention, and `opencode.json` permissions are not set to `deny`.
- **Name rejected**: check for uppercase letters, underscores, leading/trailing hyphens, or double hyphens.
- **Description rejected**: ensure it is between 1 and 1024 characters.
- **`hidden: true` visibility confusion**: V2 hides agents from normal listings, interactive discovery, and the subagent catalog across modes. This is not a security boundary; use permissions to restrict behavior.
- **`subagent` rule not preventing user invocation**: `subagent` permissions gate which child agents an agent may launch through the `subagent` tool. A user can still select any subagent directly. This is by design.
- **Permission rule not matching**: a `shell` or `subagent` rule set is evaluated in order and the **last matching rule wins**. Put the broad `*` rule first and the specific rules after it, so a later specific rule overrides the wildcard.
- **V1 field silently ignored**: a frontmatter containing `permissions`, `request`, `system`, or `disabled` is read as V2, and its V1 fields (`tools`, `permission`, `temperature`, `top_p`, `prompt`, `disable`, `maxSteps`) are ignored with a log warning. Convert the whole frontmatter at once; do not rely on a mixed file.
- **Access outside the project never asks**: V2 allows `external_directory` by default. Add an `ask` or `deny` rule for it when the agent must keep that boundary.
- **`request` settings have no effect**: V2 preserves `request` but does not send it with model requests. Put sampling settings on a model variant and refer to it as `provider/model#variant`.
- **Prompt not taking effect**: the Markdown body is the agent's system prompt. Keep the prompt in the body and do not add a `system` frontmatter field to a Markdown agent.
- **Mode missing or ambiguous**: write an explicit `primary`, `subagent`, or `all`; request-implied child-only intent selects `subagent`, not a platform default. Otherwise report the missing decision before writing. Do not reject `hidden` based solely on mode.
- **Missing section contract**: the written file must match the runtime-spec section contract (Step 6). A body that omits a required section, or that puts reusable rules in a project-owned part, fails prevalidation. Fix the shape; do not treat a reference command in the body as permission to change grants.
