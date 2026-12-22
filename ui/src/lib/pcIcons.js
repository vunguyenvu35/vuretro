// UI-PCART: which games the page asks the backend for icons. Pure.

/** The Windows games among `games`, once each, in order (the only games that have an exe icon). */
export function iconPaths(games) {
  return [...new Set(games.filter((g) => g.system === 'windows').map((g) => g.path))];
}

/**
 * The Windows games whose icon is not known yet: `have[path]` is a data URL (an icon), `null` (no usable icon, final) or absent
 * (not looked at yet). Only the absent ones are asked for, so a game without an icon is never asked again.
 */
export function iconWanted(games, have) {
  // a Steam game (`steam:<appid>`) has no .pcgame entry to read an icon from (STEAM-1, tech design 5.2)
  return games.filter((g) => g.system === 'windows' && !String(g.path).startsWith('steam:') && !(g.path in have));
}
