import { describe, expect, it } from "vitest";
import { buildGitArguments, GIT_READ_CONFIG_OVERRIDES } from "#scripts/pr_review/infrastructure/git_reader.ts";

describe("the Git read invocation", () => {
	it("applies the long-path configuration before the subcommand", () => {
		expect(buildGitArguments(["show", "HEAD:docs/file.md"])).toEqual([
			"-c",
			"core.longpaths=true",
			"show",
			"HEAD:docs/file.md",
		]);
	});

	it("keeps the configuration fixed for every read", () => {
		expect(GIT_READ_CONFIG_OVERRIDES).toEqual(["-c", "core.longpaths=true"]);
	});
});
