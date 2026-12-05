/**
 * The indexer starts in the background once the agreement is accepted, and a
 * command asked before it is up fails with the shell's `daemon::NOT_READY`
 * ("daemon not initialized"; `src-tauri/src/daemon.rs`, whose boot says the
 * page retries). Found 2026-12-05 by the app leg: the first-run wizard's
 * folder was sent 13 s too early on a busy machine, and lost. A change the
 * person made waits for the indexer here; any other error is theirs at once.
 */
export const NOT_READY = "daemon not initialized";

const notReady = (error: unknown) => String(error).includes(NOT_READY);

export async function untilIndexerStarts<T>(
  ask: () => Promise<T>,
  { every = 250, upTo = 60_000 }: { every?: number; upTo?: number } = {},
): Promise<T> {
  const deadline = Date.now() + upTo;
  for (;;) {
    try {
      return await ask();
    } catch (error) {
      if (!notReady(error) || Date.now() >= deadline) throw error;
      await new Promise((resolve) => setTimeout(resolve, every));
    }
  }
}
