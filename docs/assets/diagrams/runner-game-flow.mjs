// Source of runner-game-flow.svg. Run: node docs/assets/diagrams/runner-game-flow.mjs
// Content mirrors ARCHITECTURE.md section 12 "How a game runs" (steps 1-6). Style: docs/03-design/DIAGRAM-STYLE.md
// Added 2026-12-23 (DOCREF-IMAGES-1) to replace docs/assets/images/game-flow.svg (hand-made, dark, and
// stale: it said "linear resampling" and "drops oldest samples"). Checked against main at ac225cf:
// crates/runner/src/core.rs (load, save_sram, drop), audio.rs (queue drops the newest, rate adjust
// at most 0.5 %), resample.rs (Kaiser-windowed sinc), crates/play/src/session.rs (save RAM every 30 s).
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'How a game runs in vuretro-runner',
  'The runner loads the core (dlopen, checks retro_api_version, registers the callbacks, retro_init), then loads the game: the path only when the core needs a full path, otherwise the file read into memory; a missing BIOS is the usual failure here. It reads the frame size, frame rate and sample rate, then each frame reads the input, calls retro_run and receives the picture through video_cb and the sound through audio_batch_cb. Save RAM is written every 30 s and on exit; at exit the game is unloaded and the core de-initialised. The sound goes through a lock-free rtrb queue that aims at about 60 ms and drops the newest samples when full, to the cpal thread, which resamples to the device rate with a Kaiser-windowed sinc filter and nudges the rate by at most 0.5 % to hold the queue level; past about 250 ms it skips ahead. The volume follows a 5 ms ramp.');
d.heading('How a game runs: load, loop, exit, and the sound path');
const X = [40, 340, 640, 940, 1240], W = 240, H = 130, Y = 80;
const A = d.node('step', X[0], Y, W, H, ['1 Core::load'], ['dlopen the core, check', 'retro_api_version,', 'callbacks, retro_init']);
const B = d.node('step', X[1], Y, W, H, ['2 load_game'], ['path only (need_fullpath)', 'or the file in memory;', 'usual failure: no BIOS']);
const Cn = d.node('step', X[2], Y, W, H, ['3 av_info'], ['frame size, frame rate,', 'sample rate']);
const D = d.node('step', X[3], Y, W, H, ['4 Each frame'], ['input, retro_run,', 'video_cb to the window,', 'audio_batch_cb to the queue']);
const E = d.node('step', X[4], Y, W, H, ['5 Exit'], ['save RAM written (also', 'every 30 s), unload,', 'retro_deinit']);
d.connect(A, B); d.connect(B, Cn); d.connect(Cn, D); d.connect(D, E);
d.group(40, 260, 1440, 210, 'Sound path: from audio_batch_cb (step 4) to the speakers');
const P = d.node('step', 70, 310, 300, 130, ['Core samples'], ['audio_batch_cb, at the', 'core rate']);
const Q = d.node('step', 430, 310, 300, 130, ['rtrb queue'], ['lock-free, aims at ~60 ms;', 'full: the newest dropped']);
const R = d.node('step', 790, 310, 300, 130, ['cpal thread'], ['Kaiser-windowed sinc, rate', '+/- 0.5 %; past ~250 ms', 'it skips ahead']);
const S = d.node('ext', 1150, 310, 300, 130, ['Speakers'], ['at the device rate;', 'volume on a 5 ms ramp']);
d.connect(P, Q); d.connect(Q, R); d.connect(R, S);
d.finish([['step', 'Step'], ['ext', 'Device'], ['bound', 'Thread or path'], ['solid', 'Then']]);
writeFileSync(new URL('./runner-game-flow.svg', import.meta.url), d.svg());
