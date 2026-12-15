// BASE-RETRY (screen spec docs/03-design/BASE-RETRY/screen-spec.md): what the page says when the
// Windows components of a game could not be added, and when it reads the backend for it.

/** The reason lines of the notice, by UI key (S7, S8, S9, S12). */
export const REASON_TEXT = {
  'tool-download': 'A helper tool could not be downloaded. Check your connection.',
  'tool-checksum': 'The helper tool we downloaded failed its safety check, so it was not used.',
  timeout: 'A Windows component took too long and was stopped.',
  component: 'A Windows component could not be added.',
};
export const NOTICE_TITLE = 'Some Windows components were not added'; // S6
export const NOTICE_HOWTO = 'The game starts without them. To try again, use "Retry Windows components" in the game\'s menu.'; // S10
export const FOOTNOTE = 'The first time can take a few minutes.'; // S3
export const FOOTNOTE_AGAIN = 'Trying the Windows components again. This can take a few minutes.'; // S4
export const RETRY_LABEL = 'Retry Windows components'; // S1
export const AGAIN_LINE = 'Trying the Windows components again';
export const NOTICE_MS = 12000;

const BUSY = 'already being set up';
const KEY = { 'tool-refused': 'tool-checksum', 'tool-download': 'tool-download', timeout: 'timeout', verb: 'component' };
// a tool problem explains the others
const PRIORITY = ['tool-refused', 'tool-download', 'timeout', 'verb'];

/** The one reason key for the causes the backend lists; unknown, empty or missing is `component`. */
export function reasonKey(causes) {
  const list = Array.isArray(causes) ? causes : [];
  const first = PRIORITY.find((c) => list.includes(c));
  return KEY[first] ?? 'component';
}

/** Whether a raw `pc-preparing` line is the one that says a failed step is run again. */
export function isAgainLine(line) {
  return typeof line === 'string' && line.trim() === AGAIN_LINE;
}

/** The toast text for a refused retry (S2 for the busy answer, else the error as it is). */
export function retryRefusedText(error) {
  const e = String(error);
  return e.includes(BUSY) ? 'Close the game first, then try again.' : e;
}

/**
 * After a setup ended: read the backend only when its card was shown and it ran a base step
 * (`pc-prepared` had `baseStep: true`), so a later launch that ran none shows nothing (VW-BR-30).
 * Gives `{ failed, reason }`, or `null` when nothing was read or the read failed.
 */
export async function noticeAfterSetup({ payload, cardShown, path, readStatus }) {
  if (!cardShown || !path || payload?.baseStep !== true) return null;
  try {
    const status = await readStatus(path);
    const failed = Array.isArray(status?.failed) ? status.failed : [];
    return failed.length ? { failed: true, reason: reasonKey(failed.map((f) => f.cause)) } : { failed: false, reason: null };
  } catch {
    return null;
  }
}
