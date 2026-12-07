---
name: instruction-conflict-review
description: Reviews a project's instruction statements against the instruction files its editor actually loads — every file declared in the OpenCode `instructions` array, or a Cursor project's always-applied rules — and reports every statement that restates, weakens or contradicts a loaded rule, plus every declared instruction file that is missing. Reports only; it edits nothing, blocks nothing and never invokes synchronization. Use when AGENTS.md is created or its rules change, after a synchronization that updated a loaded instruction file, or before publishing a change that edits project instructions.
license: MIT
compatibility: opencode
metadata:
  author: Philip Perez Castro
  version: 1.1.0
---

## What I do

Compare the project's own instruction statements with the rules its editor loads alongside them, and report every statement that restates, weakens or contradicts a loaded rule. The loaded rule prevails; the project copy is reported for its owner to remove or rewrite. This skill reports only: it edits no file, blocks no run and never invokes synchronization.

## Inputs

- The project's `AGENTS.md` at the repository root.
- Every file declared in the `instructions` array of each OpenCode configuration document discovered for the project: the project root `opencode.json(c)` and `.opencode/opencode.json(c)`.
- For a project whose instructions arrive through a native editor rule file instead — for example a Cursor `alwaysApply` rule — the rule files actually present there.

Missing-input handling:

- `AGENTS.md` absent: report the absence and stop. Do not review a substituted file.
- No configuration declares any instruction entry: review `AGENTS.md` alone and say so in the result.
- A declared instruction file missing: it is a finding of its own, because the runtime skips a missing instruction file silently and the loaded set is therefore incomplete.
- A path that cannot be read: report it as unverified. Never assume its content.

## What counts as a finding

A project statement is a finding when it **states an obligation** — a must, a must-not, a procedure or a prohibition about how work is done — on a subject a loaded rule already regulates. The finding stands whether the project text repeats the loaded rule, tightens it, loosens it or paraphrases it.

Not a finding:

- a local fact or parameter: a path, system, branch name, approver, ticket field, schedule or channel;
- a pointer to a loaded rule that does not restate it.

Precedence is not negotiated at runtime: the loaded rule applies. The project copy is reported, and removing it is the project owner's edit.

## Procedure

1. Resolve the loaded instruction set from the editor configuration. Record each path and whether it exists.
2. Extract each loaded rule as one statement, with the file and the section that carries it.
3. Extract each project statement from `AGENTS.md`.
4. Match by subject. For every match, classify it:
   - `duplicate` — the same obligation, however worded;
   - `weakened` — the project text permits what the loaded rule forbids, or forbids what it requires;
   - `contradicted` — the two obligations cannot both be met;
   - `not-a-finding` — a local fact or a pointer.
5. Report. Make no edit.

## Output

Return either `No conflict found in the reviewed scope`, naming every reviewed path, or one line per finding carrying:

- the project statement, quoted;
- the loaded rule and the file that carries it;
- the class;
- the required action: the loaded rule applies, and the project removes or rewrites its copy as an extension under a subject the loaded set does not regulate.

Report a declared-but-missing instruction file as its own finding.

## Limits

- This is a review performed by the context that owns the project instructions. It is self-review, never independent verification, and no absence of findings is a compliance guarantee: a loaded rule restated in different vocabulary can escape detection.
- It reports only. It does not edit, block a run or invoke synchronization, and a finding is never evidence that a file was changed.
- It reads only the declared instruction set and `AGENTS.md`. Rules living in skills, workflow documents or other project files are outside its scope, and the result says so.

## When to use me

- `AGENTS.md` is created, or its rules change.
- A synchronization updated a file the editor configuration loads.
- A change that edits project instructions is about to be published.

Invoke through the `skill` tool with id `instruction-conflict-review`.
