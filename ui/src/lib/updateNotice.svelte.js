// The one "update available" toast (UI-31, R83-R89): a non-visual effect that asks the pure rules (updateNotice.js)
// whenever something they depend on changes, and raises the toast through the app's own toast(). It never takes the focus,
// adds no request and stores nothing: the memory is `notice` in update.svelte.js.
import { untrack } from 'svelte';
import { app } from './store.svelte.js';
import { toast, toasts, ctx, dlg } from './ui.svelte.js';
import { update, notice } from './update.svelte.js';
import { home, homeStatus } from './homeState.svelte.js';
import { overlayOpen } from './shellNav.js';
import { busy } from './playLock.js';
import { shouldAnnounce, announceText } from './updateNotice.js';

/** Start watching; returns the function that stops it (App.svelte calls it on unmount). */
export function startUpdateNotice() {
  return $effect.root(() => {
    let recheck = $state(0); // bumped by the 1500 ms timer so the effect runs again
    $effect(() => {
      void recheck;
      const r = shouldAnnounce({
        pending: notice.pending,
        announced: notice.announced,
        checkUpdates: update.auto,
        loaded: app.loaded,
        view: app.view,
        homeState: homeStatus.state,
        firstFocusAgeMs: homeStatus.firstFocusAt ? performance.now() - homeStatus.firstFocusAt : -1,
        playing: !!busy(app),
        overlayOpen: overlayOpen({ menu: ctx.open, confirm: dlg.open, dialog: !!app.dialog, wizard: !!app.pcWizard, capturing: app.capturing, view: app.view, homeSearch: home.searchOpen, homeRename: !!home.renaming }),
        otherToast: toasts.length > 0,
      });
      if (r.announce) {
        // announced is set before the toast, so the re-run this causes cannot announce twice
        untrack(() => {
          notice.announced = notice.pending;
          toast(announceText(notice.pending), 'info', 4200);
        });
      } else if (r.waitMs != null) {
        const t = setTimeout(() => (recheck += 1), r.waitMs);
        return () => clearTimeout(t);
      }
    });
  });
}
