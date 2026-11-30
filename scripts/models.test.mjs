import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { parse } from "yaml";

test("the app info command and Windows bundle use the published contract version", async () => {
  const contract = parse(
    await readFile(new URL("../openapi.yaml", import.meta.url), "utf8"),
  );
  const manifest = JSON.parse(
    await readFile(new URL("../package.json", import.meta.url), "utf8"),
  );
  const tauri = JSON.parse(
    await readFile(
      new URL("../src-tauri/tauri.conf.json", import.meta.url),
      "utf8",
    ),
  );
  assert.equal(contract.info.version, manifest.version);
  assert.equal(tauri.version, manifest.version);
  const operation = contract.paths["/get_app_info"].get;
  assert.equal(operation.operationId, "get_app_info");
  assert.equal(
    operation.responses["200"].content["application/json"].schema.$ref,
    "#/components/schemas/AppInfo",
  );
});

test("each journal command carries a business date and single-record lookups also require the daily ID", async () => {
  const contract = parse(
    await readFile(new URL("../openapi.yaml", import.meta.url), "utf8"),
  );
  for (const [command, argument, targetsExisting] of [
    ["create_journal_entry", "request", false],
    ["list_journal_entries", "query", false],
    ["get_journal_entry", "key", true],
    ["update_journal_entry", "request", true],
    ["delete_journal_entry", "key", true],
  ]) {
    const operation = contract.paths[`/${command}`].post;
    assert.equal(operation.operationId, command);
    const body = operation.requestBody.content["application/json"].schema;
    assert.deepEqual(body.required, [argument]);
    const model = body.properties[argument].$ref.split("/").at(-1);
    const { required, properties } = contract.components.schemas[model];
    assert.ok(required.includes("entryDate"), command);
    assert.equal(properties.entryDate.type, "string");
    assert.equal(required.includes("id"), targetsExisting, command);
    if (targetsExisting) assert.equal(properties.id.type, "integer");
    assert.equal(
      operation.responses.default.$ref,
      "#/components/responses/Error",
    );
  }
});
