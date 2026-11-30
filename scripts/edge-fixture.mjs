import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";
import { createServer } from "vite";

const edge = ["ProgramFiles(x86)", "ProgramFiles"]
  .filter((key) => process.env[key])
  .map((key) => join(process.env[key], "Microsoft/Edge/Application/msedge.exe"))
  .find(existsSync);

export function testInEdge(name, check, { reducedMotion = false } = {}) {
  test(
    name,
    {
      skip: !edge && "Microsoft Edge is unavailable",
    },
    async (t) => {
      const profile = await mkdtemp(join(tmpdir(), "wisenote-edge-"));
      const server = await createServer({
        cacheDir: join(profile, "vite"),
        logLevel: "error",
        server: {
          host: "127.0.0.1",
          port: 0,
          hmr: false,
          fs: { allow: [process.cwd(), join(profile, "vite")] },
        },
        plugins: [
          {
            name: "desktop-test-fixture",
            transformIndexHtml(html) {
              return html.replace(
                'src="/src/main.tsx"></script>',
                `> (${check.toString()})(${reducedMotion}).then(()=>{ document.body.dataset.result = "passed"; }).catch(error => { document.body.dataset.result = error.message; });</script>`,
              );
            },
          },
        ],
      });
      t.after(async () => {
        await server.close();
        await rm(profile, {
          recursive: true,
          force: true,
          maxRetries: 5,
          retryDelay: 200,
        });
      });
      await server.listen();
      const url = server.resolvedUrls.local[0] + "?zone=UTC";
      const { stdout } = await promisify(execFile)(
        edge,
        [
          reducedMotion
            ? "--force-prefers-reduced-motion"
            : "--force-prefers-no-reduced-motion",
          "--headless",
          "--disable-gpu",
          "--no-first-run",
          "--window-size=1000,800",
          "--virtual-time-budget=6000",
          "--dump-dom",
          "--user-data-dir=" + join(profile, "browser"),
          url,
        ],
        { timeout: 45_000, windowsHide: true },
      );
      assert.equal(
        stdout.match(/<body[^>]*data-result="([^"]*)"/)?.[1],
        "passed",
      );
    },
  );
}
