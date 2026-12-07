# PR workflow inputs

> Input schemas for the pull-request publication workflow: the arguments each command takes, the JSON shapes the supplied files must satisfy, and the exit codes they return. The canonical PR-body presentation format stays in `.agents/skills/git-pr/references/_pr-evidence-format.md`; the publication input contract stays in `.agents/skills/git-pr/references/_pr-publication-input.md`; this file owns only the inputs and outputs of the commands.

The documented command contracts below suffice for routine use. Inspect `scripts/prepare_pr_evidence.ts` and relevant `scripts/pr_review/` production operations only when modifying the utility, diagnosing an unexpected result, or resolving a material uncertainty not covered by the contract. The one content command lives in `../git-pr/scripts/prepare_pr_review.ts`. Inputs are supplied UTF-8 files, not automatically authenticated observations. Missing provenance or inputs block the affected operation; never fabricate them or rebuild local prose from GitHub. Existing owners supply immutable inventory and exact paths using their authorized reads, or the `prepare-local` route derives them through read-only Git reads by that same authorized executor; this offline tool grants no collection or Git authority and makes no GitHub call.

This workflow never reads the publication input and never compares a generated artifact with an earlier one. The generated title comes from the receipt the content command produced, and the body comes from the generated body file. There is no prior-publication input, no receipt digest, no snapshot digest and no publication-state comparison in any command.

## Runtime dependency and destination provisioning

The standalone runtime requirements and provisioning are in `../SKILL.md` → `## Command ownership`.

## Workflow command contracts

- `prepare-local`: requires `--pr`, `--base`, `--receipt`, `--body` and `--output`. `--pr` is a positive integer PR number and `--base` the protected base ref; `--receipt` is the generation receipt beside the generated body and `--body` the generated body. The route resolves HEAD and the base ref, computes their merge base, enumerates commit messages, reads changed paths with deletions retained and reads file bodies at the resolved head. Git's own change classification decides which bodies are textual: a path Git reports as a binary change keeps its place in the inventory with an empty body and is never decoded as UTF-8, while a text body that is not valid UTF-8 still fails the read. It performs no GitHub call and fetches no persisted body.
- `prepare-snapshot`: requires `--receipt`, `--body`, `--inventory`, `--paths` and `--output`. It assembles scanner input from the receipt's generated title and the supplied body, plus the supplied immutable inventory and exact diff paths. The output is the existing scanner schema with one local title artifact, one local body artifact, the supplied commits and files. No remote prose is fetched.
- `snapshot`: lower-level compatibility path with `--input`, `--paths` and `--output`; input is already scanner-shaped. Prefer `prepare-local`, then `prepare-snapshot`, for local preparation; neither path invents collection provenance.
- `verify`: requires `--baseline`, `--current` and `--body`. Both JSON files are captures; current is the owner's authenticated persisted capture, not a head/body-only object. Every field except `body` must remain equal, including title and OPEN state, and the persisted body must equal the intended body bytes. The tool compares supplied data; it does not authenticate, fetch, publish, scan or repair.

## Content command contract

The one content command stays with the `git-pr` skill, and its arguments are unchanged by this workflow:

- `prepare_pr_review.ts --input <publication.json> --output <body.md>`: validates the JSON publication input, renders the canonical body, creates the body exclusively at `--output`, creates `<body.md>.receipt.json` beside it and prints that receipt. The same command serves both stages: an input without `review` is a creation input and an input with `review` is a review update. It takes no `--decisions`, `--baseline`, `--current`, `--previous` or digest argument, and it never compares the generated body with an earlier body, a capture or a published state.

## Generation receipt

The generation receipt is the file `<body>.receipt.json`. It carries exactly `status` (`prepared`) and `title`, and it is reserved exclusively before the body it describes. The title binds the prepared body to the publication input it came from; a receipt whose field set, status or title differs is refused with `PUBLICATION_DIVERGED`. The receipt carries no digest of the input, the body or any earlier publication, and no command compares one.

## Inventory file

The `prepare-snapshot` inventory JSON has exactly `schema` (integer `1`), `pr_number` (positive integer), `head_sha` (7–64 hex characters), `base` (nonblank string), `commit_messages` (nonempty array), and `changed_files` (nonempty array). Each commit entry has `surface: "commit-message"`, nonblank string `source`, and string `content`; each file entry has nonempty root-relative `path` without parent traversal and string `content`. `--paths` is a JSON array of unique exact diff-path strings, equal to the unique file-entry paths. Preserve deleted-file entries and owner-evidenced content; do not omit paths.

## Scanner snapshot file

The `snapshot` input is already scanner-shaped: `schema`, `pr_number`, `head_sha`, `base`, `artifacts`, `changed_files`, with exactly one `pr-title`, one `pr-body` and at least one `commit-message` artifact, each carrying `surface`, `source`, `content`.

## PR capture schema

Both capture files of `verify` — the baseline and the persisted capture — are supplied by their owner in the seven-field metadata form: `number`, `headRefOid`, `baseRefName`, `headRefName`, `state`, `title` and `body`. Supplying that form is the caller's obligation rather than a tool check: `verify` requires the two supplied captures to be objects with identical key sets and equal non-`body` values, and requires the persisted body to equal the published body bytes. Supply both captures in the same shape even when the live handoff carries more, such as `url` and `files`. The persisted capture is the owner's authenticated observation of the pull request after the publication write. The workflow skill's `verify` never redeclares that schema; it requires the persisted capture to carry exactly the intended capture's field set and values and its body to equal the published body bytes, so the persisted capture inherits the schema its owner produced.

### Writing a capture byte-exactly

The persisted body is compared byte for byte with the generated body, so the capture must be written as UTF-8 without a byte-order mark and without line-ending translation. Write it with a UTF-8 writer that behaves the same on Windows and Linux — for example `fs.writeFileSync(path, text, "utf8")` in Node, which emits UTF-8 without a BOM on both — and never capture through shell redirection or an encoding-defaulting cmdlet: PowerShell 5.1 turns `>` and `Out-File` into UTF-16LE with a BOM, and the comparison then fails for a reason that has nothing to do with the publication. After writing, confirm the file's byte length equals the byte length of the text supplied, and treat a mismatch as a capture that is not usable.

No library is required for this: a UTF-8 writer and a length check are enough, and both exist in every environment this project runs.

## Decisions file

Retired. No command accepts a decisions file, and no side file carries a decision: N/A exclusions, advisory acceptance, deferrals and authorized debt are records of the publication input, validated with it. Never reconstruct one from a retired decisions file, and never treat a decision record as proof of its own authority.

## Output creation and exit codes

All output creation is exclusive; occupied paths require explicit lifecycle disposition, never hidden overwrite or competing body names. The content command creates its body exclusively and reserves its receipt exclusively beside it; `snapshot`, `prepare-snapshot` and `prepare-local` outputs are exclusive-create; existing files produce IO failure without overwrite. Allocate distinct machine-evidence snapshot paths for actual input revisions through the coordinator; these are not extra bodies. A later stage generates its body into a fresh path and keeps the earlier artifact as history. Other commands do not write files. Exit 0 emits `status: prepared` together with the `command` that produced it — the content command prints its full receipt, the workflow commands print the status and command; exit 1 reports a business rejection, including a Git-derived one and a malformed publication JSON, which returns `INPUT_INVALID`; exit 2 reports a rejected command line (an unknown, missing or malformed argument, including a non-positive `--pr`), an unreadable or unwritable path, an undecodable JSON file supplied where a document is not the input, or a Git boundary failure — git absent from `PATH`, a failing `rev-list`/`diff`/`show`/`log` read, a timeout, or non-UTF-8 Git output. None authorizes publication or acceptance.

Validation success is structural only: retain the applicable evidence review, N/A authority, user acceptance and debt records. The publication and verification sequence and ownership are in `../SKILL.md` → `## Sequence`; correction safeguards are in `.aicore/core/knowledge/pull-request-execution.md` → `## Authorized factual prose correction`. Every separately authorized factual prose correction still requires a fresh persisted-body attribution scan and readback; never blindly overwrite or automatically retry.
