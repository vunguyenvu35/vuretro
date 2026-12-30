// One fixture for every state of the archive path of the wizard (WIZ-ARCHIVE step 5a). Shared by the
// tests and by the mock backend, in the shapes of the 4a contract (crates/core/src/pcprofile.rs).
const GB = 1_000_000_000;
const MB = 1_000_000;

export const PLAN_BIG = {
  file: '/Downloads/Sample Arena Tournament.zip',
  format: 'zip',
  name: 'Sample Arena Tournament',
  entries: 18773,
  unpacked_bytes: 17.6 * GB,
  size_assumed: false,
  long_wait: true,
  moved_staging: false,
  space: { needed: 18 * GB, free: 80 * GB, volume: 'Macintosh HD', warn_after_unpack: null },
  first_guess: 'usable',
};
export const PLAN_SMALL = { ...PLAN_BIG, file: '/Downloads/Small Game.7z', format: '7z', name: 'Small Game', entries: 120, unpacked_bytes: 100 * MB, long_wait: false, space: { needed: 150 * MB, free: 80 * GB, volume: 'Macintosh HD', warn_after_unpack: null } };
export const PLAN_RAR = { ...PLAN_BIG, file: '/Downloads/Big.rar', format: 'rar' };
export const PLAN_TIGHT = { ...PLAN_BIG, file: '/Downloads/Installer Pack.zip', name: 'Installer Pack', space: { needed: 18 * GB, free: 28 * GB, volume: 'Macintosh HD', warn_after_unpack: { unpacked: 17.6 * GB, free_after: 10.4 * GB } } };
// REQ-WIZA-32: the page names the figure with the margin (`space.needed`), so the two differ here
export const PLAN_ASSUMED = { ...PLAN_BIG, size_assumed: true, unpacked_bytes: 8.6 * GB, space: { ...PLAN_BIG.space, needed: 9 * GB } };
export const PLAN_MOVED = { ...PLAN_BIG, moved_staging: true };

const info = { file: 'Setup.exe', name: 'Installer Pack', kind: 'inno', silent: true, size: 12 * MB, preinstalled: false };
export const OUT_GAME = { kind: 'game', job: 'a1b2c3d4e5f60718', root_rel: '', program_rel: 'SampleArena.exe', name: 'Sample Arena Tournament' };
export const OUT_INSTALLER = { kind: 'installer', job: 'a1b2c3d4e5f60718', rel: 'Installer Pack/Setup.exe', info };
export const OUT_DISC = { kind: 'disc', job: 'a1b2c3d4e5f60718', rel: 'game.iso', info: { ...info, file: 'game.iso', kind: 'unknown', silent: false } };
export const OUT_ASK = {
  kind: 'ask',
  job: 'a1b2c3d4e5f60718',
  choices: [
    { rel: 'Installer Pack/Setup.exe', size: 1.2 * GB, what: 'installer', preselected: true },
    { rel: 'Game/SampleArena.exe', size: 48 * MB, what: 'program', preselected: false },
    { rel: 'Game/Editor.exe', size: 12 * MB, what: 'program', preselected: false },
  ],
};

// five rows, the most there are, with long names
const DEEP = 'Sample Arena Tournament Complete Edition/Program Files/Sample Arena Tournament';
export const OUT_ASK_MANY = {
  ...OUT_ASK,
  choices: [
    { rel: 'Sample Arena Tournament Complete Edition/Setup Sample Arena Tournament.exe', size: 1.2 * GB, what: 'installer', preselected: true },
    { rel: `${DEEP}/Binaries/Win64/SampleArenaTournament-Win64-Shipping.exe`, size: 48 * MB, what: 'program', preselected: false },
    { rel: `${DEEP}/Launcher.exe`, size: 340_000, what: 'program', preselected: false },
    { rel: `${DEEP}/Tools/Level Editor/SampleArenaLevelEditor.exe`, size: 12 * MB, what: 'program', preselected: false },
    { rel: 'Sample Arena Tournament Complete Edition/Bonus Disc.iso', size: 4.7 * GB, what: 'disc', preselected: false },
  ],
};

export const PROGRESS_HALF = { job: null, phase: 'unpacking', files_done: 7204, files_total: 18773, bytes_done: 6.1 * GB, bytes_total: 17.6 * GB };
export const PROGRESS_NO_BYTES = { job: null, phase: 'unpacking', files_done: 12, files_total: 0, bytes_done: 0, bytes_total: null };

/** Every `ArchiveIssue` the page can get, with the title and body the screen spec says. */
export const ISSUES = [
  [{ kind: 'not_readable', format: 'zip' }, 'This file cannot be read as a zip archive', 'It may be damaged or not finished downloading. Nothing was changed.'],
  [{ kind: 'protected', format: '7z' }, 'This 7z archive is protected with a password', 'vuretro cannot unpack it yet. Nothing was changed.'],
  [{ kind: 'split' }, 'This archive is in several parts', 'Join them first (not supported yet). Nothing was changed.'],
  [{ kind: 'nested' }, 'This archive holds another archive', 'Unpack the inner one first (not supported yet). Nothing was changed.'],
  [{ kind: 'no_windows_program', console_hint: false }, 'No Windows program was found inside this archive', 'There is no .exe or .msi in it, so there is nothing to add.'],
  [{ kind: 'no_windows_program', console_hint: true }, 'No Windows program was found inside this archive', 'It looks like a console game: add it with Add games in the library.'],
  [{ kind: 'not_enough_space', needed: 17.6 * GB, free: 4.04 * GB, volume: 'Macintosh HD' }, 'Not enough free space', 'About 17.6 GB are needed, 4.0 GB are free on Macintosh HD. Free up some space and choose the file again.'],
  [{ kind: 'too_many_entries', count: 600000 }, 'This archive holds too many files', 'It has more than 500,000 files, which vuretro does not unpack. Nothing was changed.'],
  [{ kind: 'unsupported_format', format: 'rar' }, 'rar archives are not supported in this version of vuretro', 'The file itself is fine. Unpack it with another program and choose the game\u2019s installer. Nothing was changed.'],
  [{ kind: 'no_game_program', only_helpers: true }, 'The archive unpacked, but it holds no game program: only setup helpers', 'Nothing was added and the unpacked files were deleted.'],
  [{ kind: 'no_game_program', only_helpers: false }, 'The archive unpacked, but it holds no game program', 'Nothing was added and the unpacked files were deleted.'],
  [{ kind: 'unsupported_disc', ext: '.bin and .cue' }, 'This archive holds a disc image (.bin and .cue)', 'Only .iso disc images can be added for now. Convert it to an .iso and choose that file. Nothing was changed.'],
  [{ kind: 'larger_than_declared' }, 'The archive is larger than it says', 'It holds more data than its list shows, so unpacking was stopped and the partial files were deleted.'],
  [{ kind: 'disk_full' }, 'The disk is full', 'Unpacking stopped and the partial files were deleted. Free up some space and choose the file again.'],
  [{ kind: 'unsafe_name', name: '../evil.exe' }, 'This archive has file names that are not safe', 'Some files would be written outside the game\u2019s folder, so nothing was unpacked. First one: \u201c../evil.exe\u201d. Use it only if you trust where it came from.'],
  [{ kind: 'name_collision', name: 'A.TXT' }, 'The archive has two files that differ only in letter case', 'This disk cannot keep both, so nothing was added.'],
  [{ kind: 'corrupt', detail: 'crc' }, 'This file cannot be read as a zip archive', 'It may be damaged or not finished downloading. Nothing was changed.'],
  [{ kind: 'cannot_move' }, 'The unpacked files could not be moved into the library', 'Nothing was added and the unpacked files were deleted. Free up some space or check the disk, then choose the file again.'],
  [{ kind: 'io', detail: 'No space left on device (os error 28)' }, 'A disk problem stopped the work', 'Nothing was added and the partial files were deleted. Check the disk, then choose the file again.'],
  [{ kind: 'name_in_use', name: 'Foo' }, 'A game named \u201cFoo\u201d is there already', 'Nothing was changed. Rename or remove that game in the library, then choose the file again.'],
  [{ kind: 'from_the_future' }, 'This archive could not be added', 'Nothing was added. Choose the file again, or try another one.'],
  [{ kind: 'busy' }, 'Another install is still running', 'Wait for it to finish, then choose the file again.'],
];
