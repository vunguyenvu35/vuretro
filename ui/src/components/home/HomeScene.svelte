<script>
  /**
   * The generated Home background, variant A of the Designer (screen-spec 4.1): the logo mark, oversized and cropped, over
   * an aurora of two tints, with a vignette. Static art made of flat shapes and gradients: no filter, no backdrop-filter,
   * no canvas, no animation, no raster file, no request.
   * Origin (R66): the two arms and the block are the path data of docs/assets/brand/logo-mark.svg (the project's own logo,
   * same licence), drawn here at 1.5x and 15 % opacity; derived from the logo, nothing else is copied.
   * `color` is the system colour (or null for the default magenta and amber); the arms and the aurora take it (D15 A).
   */
  let { color = null } = $props();
  const t1 = $derived(color ?? '#FF4F8B');
  const t2 = $derived(color ? `color-mix(in srgb, ${color} 45%, #F4F1FF)` : '#FFB93B');
</script>

<div class="scene" data-variant="A" style="--t1: {t1}; --t2: {t2}" aria-hidden="true">
  <div class="aurora"></div>
  <svg viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" focusable="false">
    <defs>
      <clipPath id="hs-t"><rect x="0" y="0" width="1024" height="512" /></clipPath>
      <clipPath id="hs-b"><rect x="0" y="512" width="1024" height="512" /></clipPath>
      <radialGradient id="hs-mist"><stop offset="0" stop-color="#F4F1FF" stop-opacity=".10" /><stop offset="1" stop-color="#F4F1FF" stop-opacity="0" /></radialGradient>
    </defs>
    <circle cx="1230" cy="480" r="560" fill="url(#hs-mist)" />
    <g transform="translate(1230 480) scale(1.5) translate(-512 -512)" opacity=".15">
      <g transform="translate(60 0)">
        <g fill="none" stroke-width="92" stroke-linecap="round" stroke-linejoin="round">
          <polyline points="292,252 602,512 292,772" stroke={t1} clip-path="url(#hs-t)" />
          <polyline points="292,252 602,512 292,772" stroke={t2} clip-path="url(#hs-b)" />
        </g>
        <rect x="282" y="466" width="150" height="92" rx="20" fill="#F4F1FF" />
      </g>
    </g>
  </svg>
  <div class="vignette"></div>
</div>

<style>
  .scene { position: absolute; inset: 0; overflow: hidden; background: linear-gradient(180deg, #1B1530, #0B0916); }
  .aurora {
    position: absolute; inset: 0;
    background:
      radial-gradient(circle at 74% 56%, color-mix(in srgb, var(--t1) 52%, transparent), transparent 70%),
      radial-gradient(circle at 18% 40%, color-mix(in srgb, var(--t2) 34%, transparent), transparent 72%),
      radial-gradient(circle at 52% 104%, color-mix(in srgb, var(--t1) 26%, transparent), transparent 70%);
  }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .vignette { position: absolute; inset: 0; background: radial-gradient(120% 100% at 50% 52%, transparent 52%, rgba(5, 4, 12, .60) 100%); }
</style>
