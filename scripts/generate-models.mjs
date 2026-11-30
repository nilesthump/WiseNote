import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { InputData, JSONSchemaInput, quicktype } from "quicktype-core";
import { format } from "prettier";
import { parse } from "yaml";

const root = fileURLToPath(new URL("../", import.meta.url));
const source = parse(await readFile(resolve(root, "openapi.yaml"), "utf8"));
const schemas = source.components.schemas;

async function render(language, options) {
  const input = new JSONSchemaInput(undefined);
  // Resolve all named models against one document so nested refs share their types.
  await input.addSource({
    name: "WiseNote",
    uris: ["openapi.json#/components/schemas/"],
    schema: JSON.stringify({ components: { schemas } }),
  });
  const inputData = new InputData();
  inputData.addInput(input);
  const result = await quicktype({
    inputData,
    lang: language,
    rendererOptions: options,
    leadingComments: [
      "Generated from openapi.yaml. Run pnpm models after editing the contract.",
    ],
  });
  return result.lines.join("\n");
}

const targets = new Map([
  [
    "src/models.ts",
    await format(await render("typescript", { "just-types": "true" }), {
      parser: "typescript",
    }),
  ],
  [
    "src-tauri/src/models.rs",
    execFileSync("rustfmt", ["--edition", "2024", "--emit", "stdout"], {
      input:
        "// Generated from openapi.yaml. Run pnpm models after editing the contract.\n" +
        (await render("rust", {
          visibility: "public",
          "leading-comments": "false",
        })),
      encoding: "utf8",
    }).replaceAll("\r\n", "\n"),
  ],
]);
for (const [file, text] of targets) {
  const destination = resolve(root, file);
  const expected = text.trimEnd() + "\n";
  if (process.argv.includes("--check")) {
    if (
      (await readFile(destination, "utf8")).replaceAll("\r\n", "\n") !==
      expected
    ) {
      throw new Error(`Stale generated model: ${file}. Run pnpm models.`);
    }
  } else {
    await writeFile(destination, expected, "utf8");
  }
}
