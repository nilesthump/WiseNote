import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { test } from "node:test";
import ts from "typescript";
import { english, setLanguage, t } from "../src/i18n.ts";
import template from "../docs/language-packs/template.json" with { type: "json" };
import french from "../docs/language-packs/fr.json" with { type: "json" };

function placeholders(message) {
  return (message.match(/\{\w+\}/g) ?? []).sort();
}

test("the contributor template covers the merged dictionaries and preserves named placeholders", () => {
  assert.deepEqual(
    Object.keys(template.messages).sort(),
    Object.keys(english).sort(),
  );
  for (const [key, value] of Object.entries(template.messages)) {
    assert.ok(value.trim(), key);
    assert.deepEqual(placeholders(value), placeholders(key), key);
    assert.deepEqual(placeholders(english[key]), placeholders(key), key);
  }
});

test("literal UI keys and all period-specific report actions appear in the template", () => {
  const root = new URL("../src/", import.meta.url);
  function checkKey(key) {
    assert.ok(
      Object.hasOwn(template.messages, key),
      `Missing template key: ${key}`,
    );
  }
  function checkArgument(node, values) {
    if (ts.isStringLiteralLike(node)) {
      checkKey(node.text);
      if (
        !values ||
        (ts.isObjectLiteralExpression(values) &&
          values.properties.every(
            (property) => property.name && ts.isIdentifier(property.name),
          ))
      ) {
        const names =
          values?.properties.map((property) => `{${property.name.text}}`) ?? [];
        assert.deepEqual(
          new Set(names),
          new Set(placeholders(node.text)),
          node.text,
        );
      }
    }
    if (ts.isConditionalExpression(node)) {
      checkArgument(node.whenTrue, values);
      checkArgument(node.whenFalse, values);
    }
  }
  function visit(node) {
    if (
      ts.isCallExpression(node) &&
      ts.isIdentifier(node.expression) &&
      node.expression.text === "t"
    ) {
      checkArgument(node.arguments[0], node.arguments[1]);
    }
    ts.forEachChild(node, visit);
  }
  for (const file of globSync("**/*.{ts,tsx}", { cwd: root })) {
    const source = readFileSync(
      new URL(file.replaceAll("\\", "/"), root),
      "utf8",
    );
    visit(ts.createSourceFile(file, source, ts.ScriptTarget.Latest));
  }
  for (const report of ["日报", "周报", "月报"]) {
    checkKey(`查看${report}`);
    checkKey(`生成${report}`);
  }
});

test("the guide's French example switches the language label and falls back on omitted keys", () => {
  const guide = readFileSync(
    new URL("../docs/language-packs/README.md", import.meta.url),
    "utf8",
  );
  const snippet = guide.match(/```json\r?\n([\s\S]+?)\r?\n```/)[1];
  assert.deepEqual(JSON.parse(snippet), french);
  assert.deepEqual(french, {
    locale: "fr",
    name: "Français",
    messages: { 界面语言: "Langue" },
  });
  setLanguage(french.locale, french.messages);
  assert.equal(t("界面语言"), "Langue");
  assert.equal(t("常规"), "常规");
});
