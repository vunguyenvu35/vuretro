// BACKUP-SYSTEM-1: the one state of the cards about a backup and a restore (the rules are in backupNotices.js, tested).
import { createAfterReload } from './afterReload.js';
import { createBackupNotices } from './backupNotices.js';

const page = createBackupNotices(createAfterReload(() => sessionStorage));
let version = $state(0);
/** What a reload would lose: shown in a dialog, and the reload comes when it is closed. */
export const unkept = $state({ cards: [] });

const changed = (fn) => (...args) => {
  const answer = fn(...args);
  version += 1;
  return answer;
};
export function backupCards() {
  void version;
  return page.cards();
}
export const startBackupNotices = changed(page.start);
export const backupMade = changed(page.made);
export const restoreStopped = changed(page.stopped);
export const closeBackupCard = changed(page.close);
/** True: the page can reload; false: `unkept` has to be shown first. */
export function restoreDone(summary) {
  unkept.cards = page.restored(summary);
  return !unkept.cards.length;
}
