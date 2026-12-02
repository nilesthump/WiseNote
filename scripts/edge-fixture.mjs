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

export function testInEdge(
  name,
  check,
  { reducedMotion = false, realTime = false } = {},
) {
  test(
    name,
    {
      skip: !edge && "Microsoft Edge is unavailable",
    },
    async (t) => {
      const profile = await mkdtemp(join(tmpdir(), "wisenote-edge-"));
      const finished = Promise.withResolvers();
      const server = await createServer({
        cacheDir: join(profile, "vite"),
        logLevel: "error",
        optimizeDeps: { entries: ["index.html"] },
        server: {
          host: "127.0.0.1",
          port: 0,
          hmr: false,
          watch: { ignored: ["**/src-tauri/target/**"] },
          fs: { allow: [process.cwd(), join(profile, "vite")] },
        },
        plugins: [
          {
            name: "desktop-test-fixture",
            configureServer(server) {
              if (!realTime) return;
              // Hold the image request open so --dump-dom waits for the test.
              // BroadcastChannel and file reads can then run on the real clock.
              server.middlewares.use("/test-finished", async (req, res) => {
                if (req.method === "POST") finished.resolve();
                await finished.promise;
                res.writeHead(204).end();
              });
            },
            transformIndexHtml(html) {
              const release = realTime
                ? 'await fetch("/test-finished", {method: "POST"})'
                : "";
              if (realTime)
                html = html.replace(
                  "</body>",
                  '<img hidden alt="" src="/test-finished"></body>',
                );
              return html.replace(
                'src="/src/main.tsx"></script>',
                () => `>
                  try {
                    await (${check.toString()})(${reducedMotion});
                    document.body.dataset.result = "passed";
                  } catch (error) {
                    document.body.dataset.result = error.message;
                  } finally {
                    ${release}
                  }
                </script>`,
              );
            },
          },
        ],
      });
      t.after(async () => {
        finished.resolve();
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
          ...(realTime ? [] : ["--virtual-time-budget=6000"]),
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
