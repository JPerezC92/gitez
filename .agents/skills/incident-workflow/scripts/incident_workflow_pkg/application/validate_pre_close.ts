import type { Problem } from "#scripts/incident_workflow_pkg/domain/problem.ts";
import type { CloseOutSnapshot } from "#scripts/incident_workflow_pkg/domain/ports.ts";
import {
	checkSlaClock,
	checkUnknownConsumption,
	evaluatePreClose,
} from "#scripts/incident_workflow_pkg/domain/rules.ts";
import type {
	AnalysisHeader,
	ParsedRecord,
	TicketIdentification,
} from "#scripts/incident_workflow_pkg/domain/rules.ts";

export class ValidatePreClose {
	private readonly clock: () => Date;
	constructor(clock: () => Date = () => new Date()) {
		this.clock = clock;
	}
	execute(
		snapshot: CloseOutSnapshot,
		ticket: ParsedRecord<TicketIdentification> | null,
		header: ParsedRecord<AnalysisHeader> | null,
		registerRows: readonly Problem[],
	) {
		const violations = evaluatePreClose(snapshot, ticket, header, registerRows);
		const warnings: string[] = [];
		if (header !== null && !("error" in header)) {
			const sla = checkSlaClock(header.value, this.clock());
			if (sla !== undefined) warnings.push(sla);
			warnings.push(...checkUnknownConsumption(header.value));
		}
		return { violations, warnings };
	}
}
