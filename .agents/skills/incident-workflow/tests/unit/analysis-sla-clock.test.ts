import { describe, expect, it } from "vitest";

import { ValidateAnalysis } from "#scripts/incident_workflow_pkg/application/validate_analysis.ts";
import { makeHeader, makeStepContents } from "#tests/support/incident-validator-fixtures.ts";

describe("SLA clock window", () => {
	const now = new Date("2026-01-01T18:00:00Z");
	const run = (overrides: Parameters<typeof makeHeader>[0]) =>
		new ValidateAnalysis(() => now).execute(makeHeader(overrides), makeStepContents(), "/fixture/analysis")
			.warnings;
	const active = {
		SLA_due: "2026-01-02T00:00Z",
		SLA_start: "2026-01-01T00:00Z",
		SLA_basis: "elapsed",
	};

	it("uses a stable authoritative start instead of mutable update time", () => {
		const first = run({ ...active, Updated: "2026-01-01T01:00" });
		const second = run({ ...active, Updated: "2026-01-01T17:00" });
		expect(first.filter((s) => s.startsWith("SLA-"))).toEqual(second.filter((s) => s.startsWith("SLA-")));
		expect(run({ ...active, SLA_due: "2026-01-01T23:00Z" })).toContain(
			"SLA-WARN: 5.0 hours remaining (22% of window left)",
		);
	});

	it("reports overdue independently of an update after the deadline", () => {
		expect(run({ ...active, SLA_due: "2026-01-01T17:00Z", Updated: "2026-01-01T17:30" })).toContain(
			"SLA-OVERDUE: confirmed deadline has passed",
		);
	});

	it("does not claim an elapsed percentage from local timestamps", () => {
		const warnings = new ValidateAnalysis(() => new Date(2026, 10, 1, 7, 0, 0, 0)).execute(
			makeHeader({
				SLA_due: "2026-11-01T12:00",
				SLA_start: "2026-10-31T12:00",
				SLA_basis: "elapsed",
			}),
			makeStepContents(),
			"/fixture/analysis",
		).warnings;
		expect(warnings).toContain(
			"SLA-UNAVAILABLE: percentage monitoring lacks an authoritative start and supported basis",
		);
	});

	it("accepts a local start that carries seconds instead of calling it invalid", () => {
		const warnings = run({
			...active,
			SLA_start: "2026-01-01T00:00:30",
			Updated: "2026-01-01T01:00",
		});
		expect(warnings).not.toContain("SLA-INVALID: start is invalid");
	});

	it("reports an overdue deadline even if its start is invalid", () => {
		for (const start of ["malformed", "2026-01-01T00:00", "2026-01-03T00:00Z"]) {
			expect(run({ ...active, SLA_due: "2026-01-01T17:00Z", SLA_start: start })).toContain(
				"SLA-OVERDUE: confirmed deadline has passed",
			);
		}
	});

	it("does not suppress malformed deadlines containing an angle bracket", () => {
		expect(run({ SLA_due: "bad<deadline" })).toContain(
			"SLA-INVALID: deadline must be a timestamp, unavailable, or not_applicable",
		);
	});

	it("keeps every SLA state out of the violation set", () => {
		const runner = new ValidateAnalysis(() => now);
		for (const slaDue of ["unavailable", "not_applicable", "nonsense", "2026-01-01T12:00"]) {
			const result = runner.execute(makeHeader({ SLA_due: slaDue }), makeStepContents(), "/fixture/analysis");
			expect(result.violations, slaDue).toEqual([]);
		}
	});

	it("distinguishes unavailable, inapplicable, invalid and unsupported monitoring", () => {
		expect(run({ SLA_due: "unavailable" })).toContain("SLA-UNAVAILABLE: no authoritative deadline is available");
		expect(run({ SLA_due: "not_applicable" }).filter((warning) => warning.startsWith("SLA-"))).toEqual([]);
		expect(run({ SLA_due: "nonsense" })).toContain(
			"SLA-INVALID: deadline must be a timestamp, unavailable, or not_applicable",
		);
		expect(run({ ...active, SLA_basis: "business-hours" })).toContain(
			"SLA-UNAVAILABLE: percentage monitoring lacks an authoritative start and supported basis",
		);
		expect(run({ ...active, SLA_start: "2026-01-01T00:00" })).toContain(
			"SLA-INVALID: start and deadline must share one time basis",
		);
		expect(run({ ...active, SLA_start: "2026-01-03T00:00Z" })).toContain(
			"SLA-INVALID: start must precede deadline",
		);
	});
});
