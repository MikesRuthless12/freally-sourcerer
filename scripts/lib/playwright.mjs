import { createRequire } from 'node:module';
import { join } from 'node:path';

/**
 * Playwright's own CLI in the web UI at `uiDir`, to run under this node with
 * its arguments as an array, and no shell between. The app leg ran it as one
 * `cmd.exe` line (`shell: true`, each argument in JSON quotes), so an argument
 * holding `"` or `%VAR%` broke out of its quoting (Gemini's review, S-41).
 * `pnpm exec` cannot do without the shell: `pnpm` is a `.cmd` file, which Node
 * starts only through one.
 */
export function playwrightCli(uiDir) {
  return createRequire(join(uiDir, 'package.json')).resolve('@playwright/test/cli');
}
