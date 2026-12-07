import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";

const entry = resolve(dirname(fileURLToPath(import.meta.url)), "../../scripts/validate_incident_workflow.ts");
const temporaryDirectories: string[] = [];

afterEach(() => {
	for (const directory of temporaryDirectories.splice(0)) {
		rmSync(directory, { recursive: true, force: true });
	}
});

/** Run the validator and report its exit status together with its output. */
function runValidator(args: string[]) {
	const result = spawnSync(process.execPath, [entry, ...args], { encoding: "utf8" });
	return { status: result.status as number, stdout: result.stdout as string, stderr: result.stderr as string };
}

/** Write a file, creating its directory. */
function write(path: string, content: string): void {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, content, "utf8");
}

/** The four labels every analysis step file carries. */
const STEP_LABELS = [
	"> **Owner:** Cipher 🔓 (Lead Orchestrator)",
	"> **Pre:** none",
	"> **Reads:** none",
	"> **Writes:** none",
];

/** A filled step artifact: the required sections with this step's content. */
function stepFile(body: string): string {
	return [
		...STEP_LABELS,
		"",
		"## Steps",
		"",
		body,
		"",
		"## Output",
		"",
		"done",
		"",
		"## Gate",
		"",
		"ok",
		"",
		"## Abort conditions",
		"",
		"halt",
		"",
	].join("\n");
}

/** The state header for a given phase, counters and SLA state. */
function stateHeader(options: {
	phase: string;
	slaDue: string;
	queryBudget: string;
	updated: string;
	extra?: readonly string[];
}): string {
	return [
		"---",
		`Phase: "${options.phase}"`,
		`SLA-due: "${options.slaDue}"`,
		`Updated: "${options.updated}"`,
		'Hypotheses-outstanding: "1/3"',
		`Query-budget: "${options.queryBudget}"`,
		'identification_verdict: "no_match"',
		'Same-query-reruns: "0/2"',
		...(options.extra ?? []),
		"---",
		"",
	].join("\n");
}

describe("sequential incident lifecycle", () => {
	it("carries one incident from identification through admission to simulated collapse", () => {
		const root = mkdtempSync(join(tmpdir(), "incident-lifecycle-"));
		temporaryDirectories.push(root);
		const ticket = join(root, "incidents", "2026-01-01 #42");
		const analysis = join(ticket, "analysis");
		mkdirSync(analysis, { recursive: true });
		mkdirSync(join(ticket, "screenshots", "response-1"), { recursive: true });
		mkdirSync(join(ticket, "validations"), { recursive: true });
		writeFileSync(join(ticket, "screenshots", "response-1", "01_source_entity.png"), "image");
		writeFileSync(join(ticket, "response-draft.md"), "draft");
		write(join(ticket, "validations", "evidence.txt"), "retained evidence");

		// The local registers begin empty: identification has no eligible match.
		write(join(root, "incidents", "diagnostics", "symptoms.md"), "| ID | Symptom |\n|---|---|\n");
		write(
			join(root, "incidents", "diagnostics", "problems.md"),
			[
				"| ID | Date | Team | Symptom | System | Module | Problem | Discriminators | Exclusions | Evidence | Root cause | Lifecycle | Allow_exact | Status |",
				"|---|---|---|---|---|---|---|---|---|---|---|---|---|---|",
				"",
			].join("\n"),
		);

		// The durable ticket record, carrying the original verdict.
		write(
			join(ticket, "ticket_42.md"),
			[
				"---",
				"schema: v3",
				'incident_id: "MOCK-000042"',
				'system: "billing"',
				'module: "ingest"',
				"created: null",
				"identification_verdict: no_match",
				"symptom_ids: []",
				"known_problem_ids: []",
				"derivation:",
				"  application: null",
				"  group: null",
				"  assignee: null",
				"---",
				"",
				"## Summary",
				"",
				"A customer reported a cache miss.",
				"",
				"## Analysis",
				"",
				"- **Query:** `select 1 from cache where key = ?`",
				"- **Executed by / source:** user, supplied with the result",
				"- **Result (verbatim):** 1 row, key miss",
				"",
				"## Root Cause",
				"",
				"The cache entry was missing for the order.",
				"",
				"## Conclusion",
				"",
				"- The cache miss explains the symptom.",
				"",
				"## Responses",
				"",
				"### Response 1 — 2026-01-01 · note 7",
				"",
				"The cache entry was missing; the order was re-fetched.",
				"",
				"#### Imagen1",
				"",
				"- **path:** screenshots/response-1/01_source_entity.png",
				"- **Notes:** the missing cache entry",
				"",
			].join("\n"),
		);

		// Identification, with the SLA unavailable and the query budget untouched.
		write(
			join(analysis, "state.md"),
			stateHeader({ phase: "identify", slaDue: "unavailable", queryBudget: "0/6", updated: "2026-01-01T09:00" }),
		);
		write(
			join(analysis, "01-identify.md"),
			stepFile("No class matched the shared baseline, and the local register declared no eligible incident row."),
		);
		expect(runValidator([analysis, "--step", "identify"]).status).toBe(0);

		// Investigation on user-supplied evidence: the agent executed no query, so
		// the budget stays at its starting value.
		write(
			join(analysis, "state.md"),
			stateHeader({
				phase: "investigate",
				slaDue: "unavailable",
				queryBudget: "0/6",
				updated: "2026-01-01T10:00",
			}),
		);
		write(
			join(analysis, "02-investigate.md"),
			stepFile("The user supplied the cache query and its result; the agent executed no query."),
		);
		expect(runValidator([analysis, "--step", "investigate"]).status).toBe(0);

		// Model the separately approved admission after cause confirmation. These
		// fixture writes do not establish real user authorization or semantic truth.
		const symptomPath = join(root, "incidents", "diagnostics", "symptoms.md");
		const problemPath = join(root, "incidents", "diagnostics", "problems.md");
		const symptom = "| LOCAL:S-01 | local signature |";
		const problem =
			"| P-001 | 2026-01-01 | incident | LOCAL:S-01 | billing | ingest | confirmed cause | host=cdn-a | host=cdn-b | case:incidents/2026-01-01 #42/ticket_42.md | cache miss | candidate | no | open |";
		writeFileSync(symptomPath, `${readFileSync(symptomPath, "utf8")}${symptom}\n`);
		writeFileSync(problemPath, `${readFileSync(problemPath, "utf8")}${problem}\n`);
		const durableTicket = join(ticket, "ticket_42.md");
		writeFileSync(
			durableTicket,
			`${readFileSync(durableTicket, "utf8")}\nLater diagnostic admission: LOCAL:S-01, P-001 (candidate).\n`,
		);
		expect(readFileSync(symptomPath, "utf8").split(symptom)).toHaveLength(2);
		expect(readFileSync(problemPath, "utf8").split(problem)).toHaveLength(2);
		expect(readFileSync(problemPath, "utf8")).toContain("case:incidents/2026-01-01 #42/ticket_42.md");

		// Synthesis with no derivation required, then the header advance.
		write(
			join(analysis, "state.md"),
			stateHeader({
				phase: "synthesize",
				slaDue: "unavailable",
				queryBudget: "0/6",
				updated: "2026-01-01T11:00",
			}),
		);
		write(
			join(analysis, "03-synthesize.md"),
			stepFile("No derivation needed: the confirmed cause needs no further routing for this request."),
		);
		expect(runValidator([analysis, "--step", "synthesize"]).status).toBe(0);
		expect(runValidator([analysis]).status).toBe(0);

		// Readiness before collapse.
		const preClose = runValidator([ticket, "--pre-close", "--repo-root", root]);
		expect(preClose.status, preClose.stderr).toBe(0);

		// Simulate collapse; direct fixture deletion does not prove authorization.
		rmSync(analysis, { recursive: true, force: true });
		rmSync(join(ticket, "response-draft.md"), { force: true });
		const closed = runValidator([ticket, "--close-out", "--repo-root", root]);
		expect(closed.status, closed.stderr).toBe(0);
		expect(readFileSync(join(ticket, "ticket_42.md"), "utf8")).toContain("identification_verdict: no_match");
		expect(readFileSync(durableTicket, "utf8")).toContain("Later diagnostic admission: LOCAL:S-01, P-001");
		expect(readFileSync(problemPath, "utf8")).toContain(problem);
		expect(readFileSync(join(ticket, "validations", "evidence.txt"), "utf8")).toBe("retained evidence");
		expect(readFileSync(join(ticket, "screenshots", "response-1", "01_source_entity.png"), "utf8")).toBe("image");
	});

	it("blocks a collapse whose durable record does not exist yet", () => {
		const root = mkdtempSync(join(tmpdir(), "incident-lifecycle-"));
		temporaryDirectories.push(root);
		const ticket = join(root, "incidents", "2026-01-01 #42");
		mkdirSync(join(ticket, "analysis"), { recursive: true });

		const outcome = runValidator([ticket, "--close-out", "--repo-root", root]);
		expect(outcome.status).toBe(2);
		expect(outcome.stderr).toContain("CLOSE-SKIPPED");
	});

	it("admits a reconstructed working set whose historical consumption is unknown", () => {
		const root = mkdtempSync(join(tmpdir(), "incident-lifecycle-"));
		temporaryDirectories.push(root);
		const ticket = join(root, "incidents", "2026-01-02 #43");
		const analysis = join(ticket, "analysis");
		mkdirSync(analysis, { recursive: true });
		mkdirSync(join(ticket, "screenshots", "response-1"), { recursive: true });
		mkdirSync(join(ticket, "validations"), { recursive: true });
		writeFileSync(join(ticket, "screenshots", "response-1", "01_source_entity.png"), "image");
		writeFileSync(join(ticket, "response-draft.md"), "draft");
		write(join(root, "incidents", "diagnostics", "symptoms.md"), "| ID | Symptom |\n|---|---|\n");
		write(
			join(root, "incidents", "diagnostics", "problems.md"),
			[
				"| ID | Date | Team | Symptom | System | Module | Problem | Discriminators | Exclusions | Evidence | Root cause | Lifecycle | Allow_exact | Status |",
				"|---|---|---|---|---|---|---|---|---|---|---|---|---|---|",
				"",
			].join("\n"),
		);
		write(
			join(ticket, "ticket_43.md"),
			[
				"---",
				"schema: v3",
				'incident_id: "MOCK-000043"',
				"created: null",
				"identification_verdict: no_match",
				"symptom_ids: []",
				"known_problem_ids: []",
				"derivation:",
				"  application: null",
				"  group: null",
				"  assignee: null",
				"---",
				"",
				"## Analysis",
				"",
				"- **Query:** `select 1 from cache where key = ?`",
				"- **Executed by / source:** reconstructed; the original execution happened before this working set existed",
				"- **Result (verbatim):** 1 row, key miss",
				"",
			].join("\n"),
		);

		// The recovered state records unknown historical consumption instead of a
		// guessed total, and the mechanical checks accept that representation.
		write(
			join(analysis, "state.md"),
			stateHeader({
				phase: "synthesize",
				slaDue: "not_applicable",
				queryBudget: "?/6",
				updated: "2026-01-02T10:00",
			}),
		);
		for (const name of ["01-identify.md", "02-investigate.md", "03-synthesize.md"]) {
			write(join(analysis, name), stepFile("Reconstructed from the retained evidence."));
		}

		expect(runValidator([analysis, "--step", "synthesize"]).status).toBe(0);
		const preClose = runValidator([ticket, "--pre-close", "--repo-root", root]);
		expect(preClose.status, preClose.stderr).toBe(0);
		// The unknown consumption is disclosed at readiness, so it cannot be read
		// as a zero total or as a fresh budget.
		expect(preClose.stderr).toContain(
			"UNKNOWN-CONSUMPTION: Query-budget records unknown historical consumption (?/6)",
		);
	});
});
