// The calls behind the archive path of the Windows-game wizard (WIZ-ARCHIVE, tech-design 11g and 11h): look
// inside a file, unpack it, answer the question, leave. The states and the words are in pcarchive.js; the page
// is PcWizard.svelte. No UI in here, so the order of the calls can be tested.
import { archiveInstall, cancelAction, heldJob } from './pcarchive.js';

// The discards that still run. They outlive a closed wizard: the free space of a new unpack is measured only
// when the old files are gone, else "Not enough free space" could be said wrongly.
let discards = Promise.resolve();

function discard(api, job) {
  discards = Promise.allSettled([discards, api.discardPcArchive(job)]);
}

/** `state` reads the state of the archive now, `dispatch` changes it; `placed(install, plan)` takes a result
 *  over into the wizard; `confirmStop()` asks "Stop unpacking?" and resolves to the answer. */
export function archiveFlow({ api, state, dispatch, placed, confirmStop }) {
  // "Stop unpacking?" while it is open. An unpack that ends behind it waits for the answer, so nothing changes
  // there, and "Stop and delete" still finds an unpack to stop: what came is then discarded as after any cancel.
  let box = null;

  /** The reply to `seq` is in: when it is a result, the wizard takes it over. */
  function handOver(seq) {
    const install = state().seq === seq ? archiveInstall(state()) : null;
    if (install) placed(install, state().plan);
  }

  /** Look inside the archive, unpack it, and keep what it holds (REQ-WIZA-10..13). Every reply is checked
   *  against the pick it answers: a file chosen since, or a cancel, makes it stale. */
  async function take(file) {
    dispatch({ type: 'pick', file });
    const { seq } = state();
    const at = (phase) => state().seq === seq && state().phase === phase;
    try {
      await discards;
      if (!at('listing')) return;
      const plan = await api.inspectPcArchive(file);
      dispatch({ type: 'planned', plan, seq });
      if (!at('unpacking')) return;
      const outcome = await api.unpackPcArchive(file, plan.name);
      await box;
      dispatch({ type: 'outcome', outcome, seq });
      if (heldJob(state()) !== outcome.job) discard(api, outcome.job); // stopped or left meanwhile
      handOver(seq);
    } catch (e) {
      await box;
      dispatch({ type: 'failed', issue: e, seq });
    }
  }

  /** Stop the work on the archive; a big unpack asks first. */
  async function cancel() {
    const action = cancelAction(state());
    if (box || action === 'none') return; // B in the box reaches the wizard too
    if (action !== 'confirm') return stop();
    const { seq } = state();
    box = confirmStop().then((yes) => {
      box = null;
      if (yes && state().seq === seq && state().phase === 'unpacking') stop();
    });
    await box;
  }

  function stop() {
    const unpacking = state().phase === 'unpacking';
    dispatch({ type: 'cancel' });
    if (unpacking) api.cancelPcArchive().catch(() => {});
  }

  /** Answer the open question with the chosen row; "None of these" removes the unpacked files. */
  async function answer() {
    const { phase, resolving, seq, outcome, choice } = state();
    if (phase !== 'asking' || resolving) return;
    dispatch({ type: 'answer' });
    if (state().phase === 'declined') return discard(api, state().orphan);
    try {
      const found = await api.resolvePcArchive(outcome.job, choice);
      dispatch({ type: 'outcome', outcome: found, seq });
      handOver(seq);
    } catch (e) {
      dispatch({ type: 'failed', issue: e, seq });
    }
  }

  /** The archive will not be installed: remove its unpacked files, once. Nobody waits for it but the next file. */
  function release() {
    const job = heldJob(state());
    dispatch({ type: 'reset' });
    if (job) discard(api, job);
  }

  return { take, cancel, answer, release };
}
