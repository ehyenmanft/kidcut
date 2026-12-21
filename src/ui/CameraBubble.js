/**
 * KIDCUT PERSISTENT TRANSPARENT CAMERA BUBBLE (?open=bubble)
 * Renders ONLY the shaped camera preview with its border/frame and optional AI virtual background
 * on a transparent background (no header, no chrome). On hover shows tiny gear (⚙) to open
 * the full Camera Studio configuration window.
 */

import { nativeFetch } from '../engine/NativeBridge.js';
import {
  drawSegmentedPerson,
  ensureSegmenterLoaded,
  isSegmenterReady,
  updatePersonMask
} from '../engine/PersonSegmenter.js';
import { VIRTUAL_BACKGROUNDS } from './CameraKidNoezModal.js';

function applyBubbleShape(ctx, shape, w, h, radiusPct) {
  const cx = w / 2;
  const cy = h / 2;
  const r = Math.min(w, h) * 0.41;
  const rad = (radiusPct / 100) * r;
  ctx.beginPath();
  switch (shape) {
    case 'circle':
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      break;
    case 'rounded':
      ctx.roundRect(cx - r * 1.04, cy - r * 0.9, r * 2.08, r * 1.8, rad);
      break;
    case 'square':
      ctx.roundRect(cx - r, cy - r, r * 2, r * 2, Math.min(rad, 8));
      break;
    case 'pill':
      ctx.roundRect(cx - r * 1.08, cy - r * 0.68, r * 2.16, r * 1.36, r * 0.68);
      break;
    case 'diamond':
      ctx.moveTo(cx, cy - r);
      ctx.lineTo(cx + r, cy);
      ctx.lineTo(cx, cy + r);
      ctx.lineTo(cx - r, cy);
      ctx.closePath();
      break;
    case 'hexagon':
    case 'octagon': {
      const sides = shape === 'hexagon' ? 6 : 8;
      for (let i = 0; i < sides; i++) {
        const a = (i * Math.PI * 2) / sides - Math.PI / 2;
        const x = cx + Math.cos(a) * r;
        const y = cy + Math.sin(a) * r;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
      break;
    }
    case 'star': {
      for (let i = 0; i < 10; i++) {
        const rr = i % 2 === 0 ? r : r * 0.48;
        const a = (i * Math.PI) / 5 - Math.PI / 2;
        const x = cx + Math.cos(a) * rr;
        const y = cy + Math.sin(a) * rr;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
      break;
    }
    case 'heart': {
      const s = r * 0.94;
      ctx.moveTo(cx, cy + s * 0.78);
      ctx.bezierCurveTo(cx - s * 1.2, cy + s * 0.05, cx - s * 1.05, cy - s * 0.9, cx, cy - s * 0.25);
      ctx.bezierCurveTo(cx + s * 1.05, cy - s * 0.9, cx + s * 1.2, cy + s * 0.05, cx, cy + s * 0.78);
      ctx.closePath();
      break;
    }
    case 'blob': {
      for (let i = 0; i <= 36; i++) {
        const a = (i / 36) * Math.PI * 2;
        const mod = 1 + 0.12 * Math.sin(a * 3) + 0.07 * Math.cos(a * 5);
        const x = cx + Math.cos(a) * r * 0.9 * mod;
        const y = cy + Math.sin(a) * r * 0.9 * mod;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
      break;
    }
    default:
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
  }
}

function drawBrushBorder(ctx, border, shape, w, h, bw, radiusPct, tick) {
  if (border === 'none' || bw <= 0) return;
  ctx.save();
  applyBubbleShape(ctx, shape, w, h, radiusPct);
  const grad = (stops) => {
    const g = ctx.createLinearGradient(0, 0, w, h);
    stops.forEach(([p, c]) => g.addColorStop(p, c));
    return g;
  };
  ctx.lineWidth = bw;
  ctx.strokeStyle = '#c4b5fd';
  ctx.shadowBlur = 0;

  if (border === 'dashed' || border === 'film-strip') ctx.setLineDash([12, 7]);
  else if (border === 'dotted') ctx.setLineDash([3, 6]);
  else if (border === 'ring-split') ctx.setLineDash([45, 16]);
  else if (border === 'hud-corner' || border === 'brackets') ctx.setLineDash([32, 95]);
  else if (border === 'arcade-pixel') ctx.setLineDash([6, 2]);

  if (border === 'brush') {
    // Organic painterly ring like the reference screenshot
    const cx = w / 2;
    const cy = h / 2;
    const r = Math.min(w, h) * 0.42;
    ctx.beginPath();
    for (let i = 0; i <= 48; i++) {
      const a = (i / 48) * Math.PI * 2;
      const wobble = 1 + 0.045 * Math.sin(a * 5 + tick * 0.002) + 0.03 * Math.cos(a * 9);
      const x = cx + Math.cos(a) * r * wobble;
      const y = cy + Math.sin(a) * r * wobble;
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.closePath();
    ctx.lineWidth = Math.max(8, bw * 2.2);
    ctx.strokeStyle = grad([[0, '#e9d5ff'], [0.5, '#a5b4fc'], [1, '#c4b5fd']]);
    ctx.shadowColor = '#a5b4fc';
    ctx.shadowBlur = 8;
    ctx.stroke();
    ctx.restore();
    return;
  }

  if (border === 'neon-cyan') { ctx.strokeStyle = '#00f0ff'; ctx.shadowColor = '#00f0ff'; ctx.shadowBlur = 16; }
  else if (border === 'neon-magenta') { ctx.strokeStyle = '#ff007f'; ctx.shadowColor = '#ff007f'; ctx.shadowBlur = 16; }
  else if (border === 'neon-gold') { ctx.strokeStyle = '#ffd200'; ctx.shadowColor = '#ffd200'; ctx.shadowBlur = 16; }
  else if (border === 'neon-green') { ctx.strokeStyle = '#39ff14'; ctx.shadowColor = '#39ff14'; ctx.shadowBlur = 16; }
  else if (border === 'neon-purple') { ctx.strokeStyle = '#9d4edd'; ctx.shadowColor = '#9d4edd'; ctx.shadowBlur = 16; }
  else if (border === 'gradient-sunset') ctx.strokeStyle = grad([[0, '#f72585'], [0.5, '#7209b7'], [1, '#ffd200']]);
  else if (border === 'gradient-cyber') ctx.strokeStyle = grad([[0, '#00f0ff'], [1, '#ff007f']]);
  else if (border === 'gradient-aurora') ctx.strokeStyle = grad([[0, '#39ff14'], [0.5, '#00f0ff'], [1, '#7b2cbf']]);
  else if (border === 'gradient-fire') ctx.strokeStyle = grad([[0, '#faa307'], [0.5, '#dc2f02'], [1, '#6a040f']]);
  else if (border === 'gradient-ice') ctx.strokeStyle = grad([[0, '#caf0f8'], [1, '#0077b6']]);
  else if (border === 'gradient-gold') ctx.strokeStyle = grad([[0, '#fff3b0'], [0.5, '#ffd200'], [1, '#b8860b']]);
  else if (border === 'gradient-rainbow') ctx.strokeStyle = grad([[0, '#ff0000'], [0.25, '#ffd200'], [0.5, '#39ff14'], [0.75, '#00f0ff'], [1, '#ff007f']]);
  else if (border === 'sketch') ctx.strokeStyle = '#f0e6ff';
  else if (border === 'comic') ctx.strokeStyle = '#000';
  else if (border === 'glass') ctx.strokeStyle = 'rgba(255,255,255,0.6)';
  else if (border === 'bevel') ctx.strokeStyle = grad([[0, '#fff'], [1, '#333']]);
  else if (border === 'vintage-frame') ctx.strokeStyle = '#d4a373';
  else if (border === 'reticle') ctx.strokeStyle = '#39ff14';
  else if (border === 'brackets') ctx.strokeStyle = '#00f0ff';
  else if (border === 'hud-corner') ctx.strokeStyle = '#ffd200';
  else ctx.strokeStyle = '#ffd200';

  ctx.stroke();
  if (border === 'double' || border === 'triple') {
    ctx.setLineDash([]);
    ctx.lineWidth = Math.max(1, bw * 0.4);
    ctx.strokeStyle = '#0d0a1a';
    ctx.stroke();
  }
  ctx.restore();
}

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
    Background: 'sunset',
    UseBackground: true,
    Mirror: false,
    BorderWidth: 6,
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
  setInterval(fetchStyle, 1500);

  cfgBtn.addEventListener('click', () => {
    window.open('/?open=camera&config=1', 'kidcut-cam-studio', 'width=780,height=680');
  });
  closeBtn.addEventListener('click', () => {
    window.close();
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

  // Paint virtual background CSS gradient onto canvas directly (keeps outer window truly transparent!)
  function fillBackground(w, h, bgId) {
    const bg = VIRTUAL_BACKGROUNDS.find(b => b.id === bgId);
    if (!bg || bgId === 'none') {
      ctx.fillStyle = '#18132d';
      ctx.fillRect(0, 0, w, h);
      return;
    }
    const g = ctx.createLinearGradient(0, 0, 0, h);
    if (bgId === 'sunset' || bgId === 'synthwave') {
      g.addColorStop(0, '#1a103c');
      g.addColorStop(0.5, '#f72585');
      g.addColorStop(1, '#ffd200');
    } else if (bgId === 'galaxy' || bgId === 'space') {
      g.addColorStop(0, '#10002b');
      g.addColorStop(1, '#5a189a');
    } else if (bgId === 'matrix' || bgId === 'forest') {
      g.addColorStop(0, '#081c15');
      g.addColorStop(1, '#00c853');
    } else if (bgId === 'ocean' || bgId === 'ice') {
      g.addColorStop(0, '#023e8a');
      g.addColorStop(1, '#48cae4');
    } else if (bgId === 'fire' || bgId === 'volcano') {
      g.addColorStop(0, '#370617');
      g.addColorStop(1, '#ff5400');
    } else {
      g.addColorStop(0, '#1b1638');
      g.addColorStop(1, '#7209b7');
    }
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  }

  const render = (tick) => {
    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    const shape = style.Shape || 'circle';
    const border = style.Border || 'brush';
    const bw = style.BorderWidth ?? 6;
    const rad = style.CornerRadius ?? 18;
    const angle = style.Angle ?? 0;
    const mirror = !!style.Mirror;
    const useBg = !!style.UseBackground && style.Background !== 'none';

    ctx.save();
    ctx.translate(w / 2, h / 2);
    ctx.rotate((angle * Math.PI) / 180);
    ctx.translate(-w / 2, -h / 2);

    ctx.save();
    applyBubbleShape(ctx, shape, w, h, rad);
    ctx.clip();

    if (videoEl.readyState >= 2) {
      const cssF = cssFilterFor(style);
      if (useBg && isSegmenterReady()) {
        updatePersonMask(videoEl, mirror);
        if (style.Background === 'blur') {
          ctx.save();
          ctx.filter = 'blur(12px)';
          if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
          ctx.drawImage(videoEl, 0, 0, w, h);
          ctx.restore();
        } else {
          fillBackground(w, h, style.Background);
        }
        if (!drawSegmentedPerson(ctx, videoEl, w, h, mirror, cssF)) {
          ctx.save();
          ctx.filter = cssF;
          if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
          ctx.drawImage(videoEl, 0, 0, w, h);
          ctx.restore();
        }
      } else {
        ctx.save();
        ctx.filter = cssF;
        if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
        ctx.drawImage(videoEl, 0, 0, w, h);
        ctx.restore();
      }
    } else {
      fillBackground(w, h, style.Background);
    }
    ctx.restore();

    drawBrushBorder(ctx, border, shape, w, h, bw, rad, tick);
    ctx.restore();

    requestAnimationFrame(render);
  };

  requestAnimationFrame(render);
}
