// What the page has to say after it reloads itself (BACKUP-SYSTEM-1, tech-design 4; also for SEC-AUDIT-1.1). The storage of the
// page holds codes and data, never a sentence, and ends with the app. A notice leaves it when the person closes it.

export const KEY = 'vuretro.afterReload';

const listOf = (v, field) => Array.isArray(v) && v.length > 0 && v.every((x) => typeof x?.[field] === 'string');
/** Every code, in the order in which they are shown, with what it must hold. */
const CODES = {
  notRestored: (n) => listOf(n.leftOut, 'why'),
  kept: (n) => listOf(n.kept, 'kept'),
  backup: (n) => listOf(n.leftOut, 'place'),
};
const ORDER = Object.keys(CODES);
const known = (n) => ORDER.includes(n?.code) && CODES[n.code](n);
export const inOrder = (notices) => [...notices].sort((a, b) => ORDER.indexOf(a.code) - ORDER.indexOf(b.code));

/** `storage()` gives the storage of the page; it may throw. */
export function createAfterReload(storage) {
  function pending() {
    try {
      const list = JSON.parse(storage().getItem(KEY));
      return Array.isArray(list) ? inOrder(list.filter(known)) : [];
    } catch {
      return [];
    }
  }
  /** Replaces the whole list. False: the storage refused, so a reload would lose it. */
  function leave(notices) {
    try {
      storage().removeItem(KEY);
      if (notices.length) storage().setItem(KEY, JSON.stringify(notices));
      return true;
    } catch {
      return false;
    }
  }
  /** The person closed the notice of `code`. */
  const done = (code) => leave(pending().filter((n) => n.code !== code));
  return { leave, pending, done };
}
