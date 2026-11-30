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
