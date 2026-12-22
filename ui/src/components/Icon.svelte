<script>
  /**
   * The app's icon set: 20x20, 1.6 px round strokes, drawn to match each other.
   * Colour comes from `currentColor`, so an icon takes the colour of the text around it.
   */
  let { name, size = 18 } = $props();
</script>

<svg viewBox="0 0 20 20" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  {#if name === 'all'}
    <rect x="3" y="3" width="6" height="6" rx="1.7" /><rect x="11" y="3" width="6" height="6" rx="1.7" />
    <rect x="3" y="11" width="6" height="6" rx="1.7" /><rect x="11" y="11" width="6" height="6" rx="1.7" />
  {:else if name === 'recent'}
    <circle cx="10" cy="10" r="7" /><path d="M10 5.8V10l2.8 1.8" />
  {:else if name === 'favorites'}
    <path d="M10 2.9l2.1 4.4 4.8.6-3.5 3.3.9 4.8L10 13.7l-4.3 2.3.9-4.8L3.1 7.9l4.8-.6L10 2.9z" />
  {:else if name === 'neogeo'}
    <!-- arcade stick -->
    <circle cx="10" cy="5" r="2.6" /><path d="M10 7.6V11" /><rect x="3" y="11" width="14" height="6.2" rx="2.2" />
    <circle cx="7.2" cy="14.1" r=".9" fill="currentColor" stroke="none" /><circle cx="12.8" cy="14.1" r=".9" fill="currentColor" stroke="none" />
  {:else if name === 'psx'}
    <!-- triangle, circle, cross, square -->
    <path d="M10 2.6l2.3 4H7.7l2.3-4z" /><circle cx="15.3" cy="10.2" r="2.2" />
    <path d="M7.9 13.3l4.2 4.2M12.1 13.3l-4.2 4.2" /><rect x="2.8" y="8" width="4.4" height="4.4" rx=".9" />
  {:else if ['snes', 'nes', 'genesis', 'sms', 'pce', 'atari2600', 'atari7800', 'sega32x', 'arcade', 'saturn', 'n64', 'gamecube', 'ps2', 'dreamcast', 'jaguar'].includes(name)}
    <rect x="1.6" y="5.4" width="16.8" height="9.2" rx="4.6" /><path d="M5.7 7.6v4.8M3.3 10h4.8" />
    <circle cx="13.2" cy="11.4" r=".95" fill="currentColor" stroke="none" /><circle cx="15.7" cy="8.8" r=".95" fill="currentColor" stroke="none" />
  {:else if ['gba', 'gb', 'gbc', 'gg', 'lynx', 'ngp', 'wonderswan', 'virtualboy', 'nds', 'psp', '3ds'].includes(name)}
    <rect x="1.8" y="4.2" width="16.4" height="11.6" rx="2.8" /><rect x="7" y="6.6" width="6" height="5.2" rx=".9" />
    <path d="M4.4 8.8v2.8M3 10.2h2.8" /><circle cx="15.2" cy="9.1" r=".8" fill="currentColor" stroke="none" /><circle cx="16.4" cy="11.4" r=".8" fill="currentColor" stroke="none" />
  {:else if name === 'windows' || name === 'c64' || name === 'amiga' || name === 'msx'}
    <!-- desktop computer -->
    <rect x="2.6" y="3.4" width="14.8" height="10" rx="1.6" /><path d="M7.5 17h5M10 13.4V17" />
  {:else if name === 'home'}
    <!-- a screen with two small tiles (the Home screen) -->
    <rect x="2.4" y="3.6" width="15.2" height="12.8" rx="2.4" /><rect x="5" y="8.4" width="3.2" height="3.2" rx=".8" />
    <rect x="9.2" y="8.4" width="3.2" height="3.2" rx=".8" /><path d="M5 14h10" />
  {:else if name === 'cores'}
    <rect x="5.2" y="5.2" width="9.6" height="9.6" rx="1.9" /><rect x="8.3" y="8.3" width="3.4" height="3.4" rx=".6" />
    <path d="M8 2.8v2.4M12 2.8v2.4M8 14.8v2.4M12 14.8v2.4M2.8 8h2.4M2.8 12h2.4M14.8 8h2.4M14.8 12h2.4" />
  {:else if name === 'controls'}
    <path d="M5.8 6h8.4c2 0 3.2 1.6 3.6 4l.6 3.3c.2 1.5-.8 2.7-2.3 2.5-.9-.1-1.6-.7-2.1-1.5l-.8-1.2H7.1l-.8 1.2c-.5.8-1.2 1.4-2.1 1.5-1.5.2-2.5-1-2.3-2.5l.6-3.3C2.6 7.6 3.8 6 5.8 6z" />
    <path d="M6.3 8.4v3M4.8 9.9h3" /><circle cx="13.3" cy="9.2" r=".8" fill="currentColor" stroke="none" /><circle cx="15.1" cy="10.9" r=".8" fill="currentColor" stroke="none" />
  {:else if name === 'macros'}
    <path d="M11.3 2.6L4.7 11h4.5l-.9 6.4L15.3 9h-4.6l.6-6.4z" />
  {:else if name === 'settings'}
    <circle cx="7" cy="5.5" r="1.8" /><path d="M3 5.5h2.2M8.8 5.5H17" />
    <circle cx="13" cy="10" r="1.8" /><path d="M3 10h8.2M14.8 10H17" />
    <circle cx="8.5" cy="14.5" r="1.8" /><path d="M3 14.5h3.7M10.3 14.5H17" />
  {:else if name === 'search'}
    <circle cx="8.6" cy="8.6" r="5.4" /><path d="M12.6 12.6L17 17" />
  {:else if name === 'lock'}
    <rect x="4.6" y="9" width="10.8" height="7.6" rx="1.8" /><path d="M7 9V6.6a3 3 0 016 0V9" />
  {:else if name === 'stack'}
    <rect x="3" y="3.4" width="11" height="8.2" rx="1.6" /><path d="M6 14.4h11V6M8.6 17h8.4" />
  {:else if name === 'timer'}
    <circle cx="10" cy="11" r="6.4" /><path d="M10 7.8V11l2.2 1.4M8 2.8h4" />
  {:else if name === 'edit'}
    <path d="M12.5 4.3l3.2 3.2-8 8-3.9.7.7-3.9 8-8z" /><path d="M10.9 5.9l3.2 3.2" />
  {:else if name === 'file'}
    <path d="M5.2 2.8h6l3.6 3.6v10.8H5.2V2.8z" /><path d="M11.2 2.8v3.8h3.6" />
  {:else if name === 'folder'}
    <path d="M2.8 5.6A1.6 1.6 0 014.4 4h3.2l1.6 1.8h6.4a1.6 1.6 0 011.6 1.6v6.6a1.6 1.6 0 01-1.6 1.6H4.4a1.6 1.6 0 01-1.6-1.6V5.6z" />
  {:else if name === 'store'}
    <!-- a carrier bag (STEAM-1: a generic store glyph, not a store's logo) -->
    <path d="M4 6.9h12l-.9 10H4.9L4 6.9z" /><path d="M7.25 8.75v-3a2.75 2.75 0 015.5 0v3" />
  {:else if name === 'data'}
    <ellipse cx="10" cy="5" rx="6" ry="2.3" /><path d="M4 5v10c0 1.3 2.7 2.3 6 2.3s6-1 6-2.3V5M4 10c0 1.3 2.7 2.3 6 2.3s6-1 6-2.3" />
  {:else if name === 'link'}
    <path d="M8.4 11.6a3 3 0 004.2 0l2.4-2.4a3 3 0 00-4.2-4.2l-.8.8" /><path d="M11.6 8.4a3 3 0 00-4.2 0L5 10.8A3 3 0 009.2 15l.8-.8" />
  {:else}
    <circle cx="10" cy="10" r="3" fill="currentColor" stroke="none" />
  {/if}
</svg>
