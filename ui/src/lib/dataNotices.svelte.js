// SEC-AUDIT-1.3: the one state of the data notices of this page (the rules are in dataNotices.js, tested).
import { api } from './api.js';
import { toast } from './ui.svelte.js';
import { createDataNotices, listenThenAsk, SAVED } from './dataNotices.js';

const page = createDataNotices();
let version = $state(0);

function take(notices) {
  if (page.tell(notices)) toast(SAVED);
  version += 1;
}
const changed = (fn) => (...args) => (fn(...args), void (version += 1));

/** The cards that are due, the first one first, see `createDataNotices`. */
export function dataCards(ctx) {
  void version;
  return page.cards(ctx);
}
export const startDataNotices = () => listenThenAsk(api, take);
export const dataCardDrawn = (card) => page.drawn(card);
export const dismissDataCard = changed(page.dismiss);
export const linkingFolder = changed(page.linking);
export const folderUnlinked = changed(page.unlinked);
export const restoringData = changed(page.restoring);
/** The folder is linked, or that failed: what waits now says whether the link was saved. */
export async function folderLinkAnswered() {
  await api.dataNotices().then(take, () => {});
  page.linkAnswered();
  version += 1;
}
