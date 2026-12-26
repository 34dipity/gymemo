import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

test("the local preview serves the Worker assets on the documented port", (): void => {
	const recipes = readFileSync(new URL("../justfile", import.meta.url), "utf8");
	const preview = recipes.split("\npreview:\n")[1]?.split("\n")[0]?.trim();
	assert.equal(
		preview,
		"npm exec --offline -- wrangler dev --local --ip 127.0.0.1 --port 4173",
	);
});

test("the publication archive keeps routing outside the static Worker", (): void => {
	const raw = readFileSync(
		new URL("../wrangler.jsonc", import.meta.url),
		"utf8",
	);
	assert.doesNotThrow(() => JSON.parse(raw));
	const config: unknown = JSON.parse(raw);
	assert.ok(config && typeof config === "object");
	assert.equal("route" in config, false);
	assert.equal("routes" in config, false);
	assert.ok("workers_dev" in config && config.workers_dev === false);
	assert.ok("preview_urls" in config && config.preview_urls === false);
});

test("the shared publisher receives the tested Worker archive by ID", (): void => {
	const workflow = readFileSync(
		new URL("../../.github/workflows/website.yml", import.meta.url),
		"utf8",
	);
	const publish = workflow.split("\n  publish:\n")[1];
	assert.ok(publish);
	const job = publish.split("\n  acceptance:\n")[0];
	assert.ok(job);
	assert.match(
		job,
		/^ {4}uses: 34dipity\/worker-sites\/\.github\/workflows\/publish-attested-site\.yml@[a-f0-9]{40}$/m,
	);
	assert.ok(
		workflow.includes(
			"tar --create --file website-candidate.tar --directory website public website-sbom.cdx.json wrangler.jsonc",
		),
	);
	assert.ok(
		workflow.includes(`artifact: \${{ steps.upload.outputs.artifact-id }}`),
	);
	assert.ok(job.includes(`artifact: \${{ needs.verify.outputs.artifact }}`));
	assert.ok(job.includes("actions: read"));
	assert.ok(!job.includes("environment:"));
	assert.ok(job.includes("id-token: write"));
	assert.ok(job.includes("attestations: read"));
	assert.ok(!job.includes("secrets:"));
	assert.ok(workflow.includes("actions/attest-build-provenance@"));
	assert.ok(!workflow.includes("  push:"));
	assert.ok(!workflow.includes("secrets: inherit"));
	assert.ok(!workflow.includes("CLOUDFLARE_API_TOKEN"));
});
