/**
 * KIDCUT PERSISTENT TRANSPARENT CAMERA BUBBLE (?open=bubble)
 * Renders ONLY the shaped camera frame with its border (50 customizable styles)
 * and virtual wallpaper INSIDE the frame (50 Zoom/Meet/Discord styles including transparent & blur)
 * behind the AI-segmented person.
 */

import { nativeFetch } from '../engine/NativeBridge.js';
import {
  drawSegmentedPerson,
  drawVideoCover,
  ensureSegmenterLoaded,
  isSegmenterReady,
  updatePersonMask
} from '../engine/PersonSegmenter.js';
import {
  applyShapeClip,
  drawFrameBorder,
  drawVirtualBackground,
  VIRTUAL_BACKGROUNDS
} from '../engine/CameraStyles.js';

function cssFilterFor(style) {
  const b = style.Brightness ?? 100;
  const c = style.Contrast ?? 100;
  const base = `brightness(${b}%) contrast(${c}%)`;
  switch (style.Filter) {
    case 'bw': return `${base} grayscale(100%)`;
    case 'sepia': return `${base} sepia(100%)`;
    case 'vintage': return `${base} sepia(45%) saturate(0.9)`;
    case 'cyber': return `${base} saturate(1.6) hue-rotate(15deg)`;
    case 'warm': return `${base} sepia(25%) saturate(1.25)`;
    case 'cool': return `${base} hue-rotate(185deg) saturate(0.85)`;
    default: return base;
  }
}

export async function mountCameraBubble() {
  document.body.classList.remove('crt-active');
  document.body.classList.add('camera-bubble-mode');
  document.title = 'KidCut Cámara';

  const root = document.createElement('div');
  root.className = 'bubble-root';
  root.setAttribute('data-tauri-drag-region', '');
  root.innerHTML = `
    <canvas id="bubble-canvas" class="bubble-canvas" width="320" height="320" data-tauri-drag-region></canvas>
    <div class="bubble-actions">
      <button type="button" id="bubble-cfg-btn" class="bubble-icon-btn" title="Configuración Studio">⚙</button>
      <button type="button" id="bubble-close-btn" class="bubble-icon-btn" title="Cerrar burbuja">✖</button>
    </div>
  `;
  document.body.appendChild(root);

  const canvas = document.getElementById('bubble-canvas');
  const ctx = canvas.getContext('2d');
  const cfgBtn = document.getElementById('bubble-cfg-btn');
  const closeBtn = document.getElementById('bubble-close-btn');

  let style = {
    Shape: 'circle',
    Border: 'brush',
    Filter: 'none',
    Colors: ['#a5b4fc', '#f72585', '#3a0ca3'],
    Background: 'none',
    UseBackground: false,
    Mirror: false,
    BorderWidth: 5,
    CornerRadius: 18,
    Angle: 0,
    Brightness: 100,
    Contrast: 100
  };

  const fetchStyle = async () => {
    try {
      const res = await nativeFetch('/api/camera/style');
      const data = await res.json();
      if (data && data.style) style = { ...style, ...data.style };
    } catch (_) {}
  };

  await fetchStyle();
  setInterval(fetchStyle, 1200);

  cfgBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    nativeFetch('/api/camera/open-studio', { method: 'POST' }).catch(() => {});
  });
  closeBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    nativeFetch('/api/camera/close-bubble', { method: 'POST' }).catch(() => window.close());
  });

  const videoEl = document.createElement('video');
  videoEl.muted = true;
  videoEl.playsInline = true;
  try {
    const stream = await navigator.mediaDevices.getUserMedia({ video: true, audio: false });
    videoEl.srcObject = stream;
    await videoEl.play();
    ensureSegmenterLoaded();
  } catch (err) {
    console.warn('[CameraBubble] No se pudo iniciar la cámara:', err);
  }

  const render = (tick) => {
    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    const shape = style.Shape || 'circle';
    const border = style.Border || 'none';
    const bw = style.BorderWidth ?? 4;
    const rad = style.CornerRadius ?? 18;
    const angle = style.Angle ?? 0;
    const mirror = !!style.Mirror;
    const bgId = style.Background || 'none';
    const bgSpec = VIRTUAL_BACKGROUNDS.find(b => b.id === bgId) || VIRTUAL_BACKGROUNDS[0];
    const useBg = bgId !== 'none' && style.UseBackground !== false;
    const c1 = (style.Colors && style.Colors[0]) || '#a5b4fc';
    const c2 = (style.Colors && style.Colors[1]) || '#f72585';

    ctx.save();
    ctx.translate(w / 2, h / 2);
    ctx.rotate((angle * Math.PI) / 180);
    ctx.translate(-w / 2, -h / 2);

    // Clip to frame shape; background + person are BOTH rendered inside this clip
    ctx.save();
    applyShapeClip(ctx, shape, w, h, rad);
    ctx.clip();

    if (videoEl.readyState >= 2) {
      const cssF = cssFilterFor(style);
      if (useBg && isSegmenterReady()) {
        updatePersonMask(videoEl, mirror);
        if (bgSpec.type === 'blur') {
          ctx.save();
          ctx.filter = `blur(${bgSpec.blur || 13}px)`;
          drawVideoCover(ctx, videoEl, w, h, mirror);
          ctx.restore();
        } else if (bgSpec.type !== 'transparent') {
          drawVirtualBackground(ctx, bgId, w, h, tick);
        }
        // In transparent mode, pixels outside the person remain 100% transparent!
        drawSegmentedPerson(ctx, videoEl, w, h, mirror, cssF);
      } else {
        ctx.save();
        ctx.filter = cssF;
        drawVideoCover(ctx, videoEl, w, h, mirror);
        ctx.restore();
      }
    } else if (bgSpec.type !== 'transparent') {
      drawVirtualBackground(ctx, bgId, w, h, tick);
    }
    ctx.restore();

    drawFrameBorder(ctx, border, shape, w, h, bw, rad, c1, c2, tick);
    ctx.restore();

    requestAnimationFrame(render);
  };

  requestAnimationFrame(render);
}
