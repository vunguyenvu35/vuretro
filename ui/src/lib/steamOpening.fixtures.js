// STEAM-STARTING-1: the openings of Steam that the mock backend plays (`#steamopen=<case>[,leftover|,other]`, see mock.js).
// The times are the ones of the tech design, section 3; the page's own times are not here.

const cold = (...steps) => ({ state: 'stopped', steps: [[30, { stage: 'opening' }], [600, { state: 'starting' }], ...steps] });
const warm = (...steps) => ({ state: 'ready', steps: [[30, { stage: 'quiet' }], ...steps] });
const SLOW = [120_000, { stage: 'slow' }];
const window = (ms) => [ms, { end: 'window', state: 'signedOut' }];

/** `steps`: [ms after the press, what changes]; `refuse`: the call is rejected with it at `at`; `now`: the page is loaded in this stage. */
export const STEAM_OPEN_CASES = {
  cold: cold(window(10_000)),
  coldfast: cold(window(200)), // the card keeps its first second
  warmfast: warm(window(200)), // pressed in the dialog or on a failure: the sign keeps its first second
  warm500: warm(window(500)),
  warm2900: warm(window(2_900)),
  warm: warm([3_000, { stage: 'opening' }], SLOW, [300_000, { end: 'noWindow' }]),
  nowindow: cold(SLOW, [300_000, { end: 'noWindow', log: true }]),
  latewindow: cold(SLOW, [300_000, { end: 'noWindow' }], window(330_000)),
  selfpatch: cold(SLOW, [640_000, { end: 'noWindow' }]), // Steam's update window from 60 s to 400 s
  selfpatchlong: cold(SLOW, [900_000, { end: 'noWindow' }]), // and without end
  untold: cold([80_000, { end: 'unknown', state: 'signedOut' }]), // Steam's UI came up at 20 s, its window cannot be told
  quits: cold(SLOW, [300_000, { end: 'noWindow', log: true }], [320_000, { state: 'stopped' }], [340_000, { state: 'signedOut' }]),
  closed: { ...cold([2_000, { end: 'closed', state: 'stopped', notice: 'none' }]), refuse: { at: 2_000, kind: 'steamDidNotStart' } },
  closedfast: { ...cold([200, { end: 'closed', state: 'stopped', notice: 'none' }]), refuse: { at: 200, kind: 'steamDidNotStart' } },
  closedlog: { ...cold([2_000, { end: 'closed', state: 'stopped', notice: 'none', log: true }]), refuse: { at: 2_000, kind: 'steamDidNotStart' } },
  stops: cold(window(10_000), [81_000, { state: 'stopped', notice: 'none' }]), // Steam was closed at 70 s
  notsetup: { state: 'stopped', steps: [[30, { stage: 'opening' }], [100, { stage: null, state: 'notSetUp' }]], refuse: { at: 100, kind: 'notSetUp' } },
  isbusy: { state: 'stopped', steps: [[30, { stage: 'opening' }], [100, { stage: null }]], refuse: { at: 100, kind: 'busy' } },
  'at-quiet': { state: 'ready', now: { stage: 'quiet' }, steps: [] },
  'at-opening': { state: 'starting', now: { stage: 'opening' }, steps: [] },
  'at-longer': { state: 'starting', now: { stage: 'slow' }, steps: [] },
  'at-closed': { state: 'stopped', now: { end: 'closed', log: true }, steps: [] },
  'at-nowindow': { state: 'signedOut', now: { end: 'noWindow', log: true }, steps: [] },
  'at-nowindow-warmfast': { state: 'signedOut', now: { end: 'noWindow' }, steps: warm(window(200)).steps },
  'at-notice': { state: 'signedOut', now: { end: 'window', notice: 'leftover' }, steps: [] },
  'at-shown': { state: 'signedOut', now: { end: 'window', notice: 'shown' }, steps: [] },
};

/**
 * Plays one case. `set(state)` changes the mock's Steam state (null: as it is) and sends the status; `log` is the mock's log.
 * `fields()` are ADR-013's three fields. `notice` is the cause when the run starts without the fix.
 */
export function steamOpenPlayer(name, { notice = 'none', log, set }) {
  const script = STEAM_OPEN_CASES[name] ?? { steps: [] };
  let id = 1;
  let timers = [];
  let fields = { opening: null, openEnd: null, engineNotice: 'none' };
  const apply = (c, action) => {
    if ('stage' in c) fields = { ...fields, opening: c.stage && { id, action, stage: c.stage }, openEnd: null };
    if (c.end) fields = { ...fields, opening: null, openEnd: { id, result: c.end, log: c.log ? log : null, logShown: c.log ? log.replace(/^\/Users\/me\//, '~/') : null } };
    if (c.notice) fields = { ...fields, engineNotice: c.notice };
  };
  if (script.now) apply(notice !== 'none' ? { ...script.now, notice } : script.now, 'open');
  return {
    state: script.state,
    fields: () => fields,
    /** `open_steam` or `steam_uninstall_game`: a press during an opening joins it. */
    async press(action) {
      if (fields.opening) {
        if (action === 'uninstall') fields = { ...fields, opening: { ...fields.opening, action } };
        set(null);
        return;
      }
      timers.forEach(clearTimeout);
      id += 1;
      const isCold = script.state === 'stopped';
      timers = script.steps.map(([ms, c], i) =>
        setTimeout(() => {
          apply(i === 0 && isCold && notice !== 'none' ? { ...c, notice } : c, fields.opening?.action ?? action);
          set(c.state ?? null);
        }, ms),
      );
      const { at = 60, kind = null } = script.refuse ?? {};
      await new Promise((resolve) => setTimeout(resolve, at));
      if (kind) throw { kind, log: null, logShown: null };
    },
    /** Play starts Steam: the notice is due in that run too. */
    played() {
      if (notice === 'none' || fields.engineNotice !== 'none') return;
      fields = { ...fields, engineNotice: notice };
      set(null);
    },
    /** `steam_sign_shown` */
    signShown({ sign, id: of }) {
      if (sign === 'notice' && fields.engineNotice !== 'none') fields = { ...fields, engineNotice: 'shown' };
      else if (sign === 'failure' && fields.openEnd?.id === of) fields = { ...fields, openEnd: null };
      else return;
      set(null);
    },
  };
}
