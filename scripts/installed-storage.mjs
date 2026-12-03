import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { DatabaseSync } from "node:sqlite";

const [operation, path, day, cipherHash] = process.argv.slice(2);
const db = new DatabaseSync(path, { readOnly: operation !== "seed" });
try {
  if (operation === "seed") {
    db.prepare(
      "INSERT INTO schedule(name, starts_at, ends_at, description, counts_as_output) VALUES (?, 1, 2, '', 1)",
    ).run("26.12.0 schedule");
    db.prepare(
      "INSERT INTO report(kind, period_start, html, generated_at, revision, country, zone, cutoff, covered_dates) VALUES ('day', ?, '<p>26.12.0 report</p>', ?, 3, 'CN', 'Asia/Shanghai', ?, ?)",
    ).run(day, day, day, JSON.stringify([day]));
  } else {
    const profiles = db
      .prepare("SELECT base_url, model, api_key_dpapi, selected FROM api_key")
      .all();
    assert.equal(profiles.length, 1);
    assert.equal(profiles[0].base_url, "https://example.test/v1");
    assert.equal(profiles[0].model, "ship-fixture");
    assert.equal(
      createHash("sha256")
        .update(Buffer.from(profiles[0].api_key_dpapi, "base64"))
        .digest("hex"),
      cipherHash.toLowerCase(),
    );
    assert.equal(profiles[0].selected, 1);
    assert.equal(
      db.prepare("SELECT name FROM schedule WHERE id = 1").get().name,
      "26.12.0 schedule",
    );
    const report = db
      .prepare("SELECT revision,html FROM report WHERE period_start = ?")
      .get(day);
    assert.equal(report.revision, 3);
    assert.equal(report.html, "<p>26.12.0 report</p>");
    const entries = db
      .prepare(
        "SELECT id,title FROM journal_entry WHERE entry_date = ? ORDER BY id",
      )
      .all(day)
      .map(({ id, title }) => [id, title]);
    const expected = [[1, "SHIP journal"]];
    if (operation === "target") expected.push([2, "Migrated journal"]);
    assert.deepEqual(entries, expected);
    console.log(
      day,
      path,
      JSON.stringify(entries),
      "report revision",
      report.revision,
    );
  }
} finally {
  db.close();
}
