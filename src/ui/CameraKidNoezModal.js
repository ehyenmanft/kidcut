/**
 * KIDCUT CAMERA STUDIO & KIDNOEZ (5-BAND EQ)
 * Clean studio interface (NO CRT in standalone mode) opening directly on the live camera view,
 * with a collapsible Configuration drawer supporting:
 *  - On/Off AI virtual background mode (ONNX selfie_segmentation.onnx)
 *  - 24 virtual backgrounds
 *  - 34 distinct borders & frame styles
 *  - 10 shapes, 8 color filters, mirror
 *  - Studio controls: angle (-45..45°), border width (0..16px), corner radius (0..50%),
 *    brightness (50..150%), contrast (50..150%), size (30..100%), position X/Y.
 */

import { audioEngine } from '../engine/AudioEngine.js';
import { nativeFetch } from '../engine/NativeBridge.js';
import {
  drawSegmentedPerson,
  ensureSegmenterLoaded,
  isSegmenterReady,
  updatePersonMask
} from '../engine/PersonSegmenter.js';
import { showToast } from './Toast.js';

const EQ_LABELS = ['60', '250', '1K', '4K', '12K'];

export const BORDER_STYLES = [
  'none', 'solid', 'double', 'triple', 'dashed', 'dotted',
  'neon-cyan', 'neon-magenta', 'neon-gold', 'neon-green', 'neon-purple',
  'gradient-sunset', 'gradient-cyber', 'gradient-aurora', 'gradient-fire',
  'gradient-ice', 'gradient-gold', 'gradient-rainbow',
  'brush', 'sketch', 'arcade-pixel', 'comic', 'glass', 'shadow-lift',
  'inner-glow', 'bevel', 'vintage-frame', 'film-strip', 'hud-corner',
  'reticle', 'brackets', 'wave', 'zigzag', 'ring-split'
];

export const VIRTUAL_BACKGROUNDS = [
  { id: 'none', label: 'Ninguno', css: '#120d26' },
  { id: 'blur', label: 'Desenfoque', css: 'radial-gradient(circle, #394867, #14274e)' },
  { id: 'sunset', label: 'Atardecer', css: 'linear-gradient(135deg, #f72585, #7209b7, #3a0ca3)' },
  { id: 'synthwave', label: 'Synthwave', css: 'linear-gradient(180deg, #120458 0%, #ff007f 55%, #ffd200 100%)' },
  { id: 'galaxy', label: 'Galaxia', css: 'radial-gradient(circle at 30% 30%, #7b2cbf, #10002b 70%)' },
  { id: 'matrix', label: 'Matrix', css: 'linear-gradient(180deg, #001a00, #003b00 50%, #00ff41)' },
  { id: 'ocean', label: 'Océano', css: 'linear-gradient(180deg, #0077b6, #023e8a, #03045e)' },
  { id: 'forest', label: 'Bosque', css: 'linear-gradient(180deg, #2d6a4f, #1b4332, #081c15)' },
  { id: 'aurora', label: 'Aurora', css: 'linear-gradient(135deg, #0f2027, #2c5364, #39ff14)' },
  { id: 'neon-grid', label: 'Grid Neón', css: 'linear-gradient(135deg, #050512, #00f0ff 50%, #ff007f)' },
  { id: 'pixel-sky', label: 'Cielo 8-Bit', css: 'linear-gradient(180deg, #3a86ff, #8ecae6)' },
  { id: 'arcade', label: 'Arcade', css: 'linear-gradient(135deg, #ffbe0b, #fb5607, #8338ec)' },
  { id: 'cyber-city', label: 'Cyber City', css: 'linear-gradient(180deg, #1a103c, #f72585, #4cc9f0)' },
  { id: 'fire', label: 'Fuego', css: 'linear-gradient(180deg, #370617, #dc2f02, #faa307)' },
  { id: 'ice', label: 'Hielo', css: 'linear-gradient(135deg, #caf0f8, #00b4d8, #03045e)' },
  { id: 'gold', label: 'Oro Retro', css: 'linear-gradient(135deg, #432818, #bb9457, #ffd200)' },
  { id: 'noir', label: 'Noir', css: 'linear-gradient(135deg, #000000, #343a40, #adb5bd)' },
  { id: 'lavender', label: 'Lavanda', css: 'linear-gradient(135deg, #cdb4db, #a2d2ff)' },
  { id: 'retro-tv', label: 'TV Retro', css: 'repeating-linear-gradient(0deg, #1a1a2e, #1a1a2e 4px, #16213e 4px, #16213e 8px)' },
  { id: 'desert', label: 'Desierto', css: 'linear-gradient(180deg, #f4a261, #e76f51, #6d2e46)' },
  { id: 'sakura', label: 'Sakura', css: 'linear-gradient(135deg, #ffcad4, #f4acb7, #9d8189)' },
  { id: 'volcano', label: 'Volcán', css: 'radial-gradient(circle at 50% 80%, #ff4500, #2b0909 75%)' },
  { id: 'space', label: 'Espacio', css: 'radial-gradient(circle, #1f2937, #020617)' },
  { id: 'studio', label: 'Estudio', css: 'linear-gradient(135deg, #1e293b, #334155, #0f172a)' }
];

function applyShapeClip(ctx, shape, w, h, radiusPct) {
  const cx = w / 2;
  const cy = h / 2;
  const r = Math.min(w, h) * 0.42;
  const rad = (radiusPct / 100) * r;
  ctx.beginPath();
  switch (shape) {
    case 'circle':
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      break;
    case 'rounded':
      ctx.roundRect(cx - r * 1.12, cy - r * 0.88, r * 2.24, r * 1.76, rad);
      break;
    case 'square':
      ctx.roundRect(cx - r, cy - r, r * 2, r * 2, Math.min(rad, 8));
      break;
    case 'pill':
      ctx.roundRect(cx - r * 1.15, cy - r * 0.68, r * 2.3, r * 1.36, r * 0.68);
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

function cssFilterFor(filter, brightness, contrast) {
  const base = `brightness(${brightness}%) contrast(${contrast}%)`;
  switch (filter) {
    case 'bw': return `${base} grayscale(100%)`;
    case 'sepia': return `${base} sepia(100%)`;
    case 'vintage': return `${base} sepia(45%) saturate(0.9)`;
    case 'cyber': return `${base} saturate(1.6) hue-rotate(15deg)`;
    case 'warm': return `${base} sepia(25%) saturate(1.25)`;
    case 'cool': return `${base} hue-rotate(185deg) saturate(0.85)`;
    default: return base;
  }
}

function drawStudioBorder(ctx, border, shape, w, h, bw, radiusPct) {
  if (border === 'none' || bw <= 0) return;
  ctx.save();
  applyShapeClip(ctx, shape, w, h, radiusPct);

  const grad = (stops) => {
    const g = ctx.createLinearGradient(0, 0, w, h);
    stops.forEach(([pos, col]) => g.addColorStop(pos, col));
    return g;
  };

  ctx.lineWidth = bw;
  ctx.strokeStyle = '#ffd200';
  ctx.shadowBlur = 0;

  if (border === 'dashed' || border === 'film-strip') ctx.setLineDash([12, 7]);
  else if (border === 'dotted') ctx.setLineDash([3, 6]);
  else if (border === 'ring-split') ctx.setLineDash([45, 16]);
  else if (border === 'hud-corner' || border === 'brackets') ctx.setLineDash([32, 95]);
  else if (border === 'wave') ctx.setLineDash([16, 4]);
  else if (border === 'zigzag') ctx.setLineDash([8, 4]);
  else if (border === 'arcade-pixel') ctx.setLineDash([6, 2]);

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
  else if (border === 'brush') { ctx.strokeStyle = '#f72585'; ctx.lineWidth = bw + 2; }
  else if (border === 'sketch') ctx.strokeStyle = '#f0e6ff';
  else if (border === 'comic') ctx.strokeStyle = '#000000';
  else if (border === 'glass') ctx.strokeStyle = 'rgba(255,255,255,0.55)';
  else if (border === 'shadow-lift') { ctx.strokeStyle = '#222'; ctx.shadowColor = '#000'; ctx.shadowBlur = 18; }
  else if (border === 'inner-glow') { ctx.strokeStyle = 'rgba(0,240,255,0.85)'; ctx.shadowColor = '#00f0ff'; ctx.shadowBlur = 10; }
  else if (border === 'bevel') ctx.strokeStyle = grad([[0, '#ffffff'], [1, '#333333']]);
  else if (border === 'vintage-frame') ctx.strokeStyle = '#d4a373';
  else if (border === 'reticle') ctx.strokeStyle = '#39ff14';
  else if (border === 'brackets') ctx.strokeStyle = '#00f0ff';
  else if (border === 'hud-corner') ctx.strokeStyle = '#ffd200';
  ctx.stroke();

  if (border === 'double' || border === 'triple') {
    ctx.setLineDash([]);
    ctx.lineWidth = Math.max(1, bw * 0.4);
    ctx.strokeStyle = '#0d0a1a';
    ctx.stroke();
    if (border === 'triple') {
      ctx.lineWidth = Math.max(1, bw * 0.2);
      ctx.strokeStyle = '#00f0ff';
      ctx.stroke();
    }
  }
  ctx.restore();
}

export function setupCameraKidNoezModal(options = {}) {
  const isStandalone = !!options.standalone;
  const startConfigOpen = !!options.startConfigOpen;
  const modal = document.getElementById('camera-kidnoez-modal');
  if (!modal) return { open: () => {}, close: () => {} };

  const tabButtons = modal.querySelectorAll('.ck-tab-btn');
  const tabCamera = document.getElementById('ck-tab-camera');
  const tabKidnoez = document.getElementById('ck-tab-kidnoez');
  const closeBtn = document.getElementById('btn-close-ck');
  const cancelBtn = document.getElementById('btn-cancel-ck');
  const openTrigger = document.getElementById('btn-camera-kidnoez-modal');
  const toggleCfgBtn = document.getElementById('btn-ck-toggle-config');
  const cfgPanel = document.getElementById('ck-config-panel');

  // Live preview controls
  const previewWrap = document.getElementById('ck-preview-stage');
  const previewCanvas = document.getElementById('ck-live-preview');
  const toggleCamBtn = document.getElementById('btn-ck-toggle-cam');
  const useBgChk = document.getElementById('ck-use-bg');
  const bgGrid = document.getElementById('ck-bg-grid');
  const saveCamTopBtn = document.getElementById('btn-ck-save-cam-top');

  // Studio controls
  const segStatusEl = document.getElementById('ck-seg-status');
  const shapeSel = document.getElementById('ck-cam-shape');
  const borderSel = document.getElementById('ck-cam-border');
  const filterSel = document.getElementById('ck-cam-filter');
  const mirrorChk = document.getElementById('ck-cam-mirror');
  const angleRange = document.getElementById('ck-cam-angle');
  const angleVal = document.getElementById('ck-cam-angle-val');
  const bwRange = document.getElementById('ck-cam-bw');
  const bwVal = document.getElementById('ck-cam-bw-val');
  const radRange = document.getElementById('ck-cam-rad');
  const radVal = document.getElementById('ck-cam-rad-val');
  const briRange = document.getElementById('ck-cam-bri');
  const briVal = document.getElementById('ck-cam-bri-val');
  const conRange = document.getElementById('ck-cam-con');
  const conVal = document.getElementById('ck-cam-con-val');
  const sizeRange = document.getElementById('ck-cam-size');
  const sizeVal = document.getElementById('ck-cam-size-val');
  const posXRange = document.getElementById('ck-cam-posx');
  const posYRange = document.getElementById('ck-cam-posy');
  const saveCamBtn = document.getElementById('btn-ck-save-cam');

  // KidNoez controls
  const devicesEl = document.getElementById('ck-devices-list');
  const kzOnChk = document.getElementById('ck-kz-on');
  const kzAsmrChk = document.getElementById('ck-kz-asmr');
  const presetsWrap = document.getElementById('ck-kz-presets');
  const eqWrap = document.getElementById('ck-kz-eq');
  const saveKzBtn = document.getElementById('btn-ck-save-kz');

  let currentCameraStyle = null;
  let currentKzConfig = null;
  let kzPresets = [];
  let selectedBg = 'none';
  let videoEl = null;
  let mediaStream = null;
  let rafId = null;

  // In standalone mode, open directly on clean camera view with Config panel collapsed unless config=1
  if (isStandalone && cfgPanel && !startConfigOpen) {
    cfgPanel.classList.add('hidden');
  }
  if (toggleCfgBtn && cfgPanel) {
    toggleCfgBtn.addEventListener('click', () => {
      cfgPanel.classList.toggle('hidden');
      audioEngine.playBeep(520, 'triangle', 0.03);
    });
  }

  function renderBackgroundSwatches() {
    if (!bgGrid) return;
    bgGrid.innerHTML = VIRTUAL_BACKGROUNDS.map(bg => `
      <button type="button"
              class="ck-bg-swatch ${bg.id === selectedBg ? 'active' : ''}"
              data-bg="${bg.id}"
              title="${bg.label}"
              style="background: ${bg.css};">
        <span>${bg.label}</span>
      </button>
    `).join('');

    bgGrid.querySelectorAll('.ck-bg-swatch').forEach(btn => {
      btn.addEventListener('click', () => {
        selectedBg = btn.dataset.bg;
        if (useBgChk) useBgChk.checked = selectedBg !== 'none';
        if (previewWrap) {
          const found = VIRTUAL_BACKGROUNDS.find(b => b.id === selectedBg);
          previewWrap.style.background = found ? found.css : '#120d26';
        }
        bgGrid.querySelectorAll('.ck-bg-swatch').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        if (!mediaStream) drawPreviewFrame();
      });
    });
  }

  function stopLiveCamera() {
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    if (mediaStream) {
      mediaStream.getTracks().forEach(t => t.stop());
      mediaStream = null;
    }
    if (toggleCamBtn) {
      toggleCamBtn.textContent = '▶ ACTIVAR CÁMARA';
      toggleCamBtn.classList.remove('active-cam');
    }
  }

  function drawPreviewFrame() {
    if (!previewCanvas) return;
    const ctx = previewCanvas.getContext('2d');
    const w = previewCanvas.width;
    const h = previewCanvas.height;
    ctx.clearRect(0, 0, w, h);

    const shape = shapeSel.value || 'circle';
    const border = borderSel.value || 'solid';
    const filter = filterSel.value || 'none';
    const mirror = mirrorChk.checked;
    const angleDeg = parseFloat(angleRange?.value || '0');
    const bw = parseInt(bwRange?.value || '4', 10);
    const radiusPct = parseInt(radRange?.value || '18', 10);
    const brightness = parseInt(briRange?.value || '100', 10);
    const contrast = parseInt(conRange?.value || '100', 10);
    const useBg = !!(useBgChk?.checked && selectedBg !== 'none');

    ctx.save();
    ctx.translate(w / 2, h / 2);
    ctx.rotate((angleDeg * Math.PI) / 180);
    ctx.translate(-w / 2, -h / 2);

    ctx.save();
    applyShapeClip(ctx, shape, w, h, radiusPct);
    ctx.clip();

    if (videoEl && videoEl.readyState >= 2) {
      const cssF = cssFilterFor(filter, brightness, contrast);
      if (useBg && isSegmenterReady()) {
        updatePersonMask(videoEl, mirror);
        if (selectedBg === 'blur') {
          ctx.save();
          ctx.filter = 'blur(12px)';
          if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
          ctx.drawImage(videoEl, 0, 0, w, h);
          ctx.restore();
        }
        const drew = drawSegmentedPerson(ctx, videoEl, w, h, mirror, cssF);
        if (!drew) {
          ctx.save();
          ctx.filter = cssF;
          if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
          ctx.drawImage(videoEl, 0, 0, w, h);
          ctx.restore();
        }
      } else {
        ctx.save();
        if (filter === 'pixel') {
          const tmpW = 64;
          const tmpH = 48;
          ctx.imageSmoothingEnabled = false;
          ctx.filter = 'none';
          if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
          ctx.drawImage(videoEl, 0, 0, tmpW, tmpH);
          ctx.drawImage(previewCanvas, 0, 0, tmpW, tmpH, 0, 0, w, h);
        } else {
          ctx.filter = cssF;
          if (mirror) { ctx.translate(w, 0); ctx.scale(-1, 1); }
          ctx.drawImage(videoEl, 0, 0, w, h);
        }
        ctx.restore();
      }
    } else {
      ctx.fillStyle = '#18132d';
      ctx.fillRect(0, 0, w, h);
      ctx.fillStyle = '#9b8ec4';
      ctx.font = 'bold 13px "Segoe UI", sans-serif';
      ctx.textAlign = 'center';
      ctx.fillText('Pulsa "ACTIVAR CÁMARA" para iniciar', w / 2, h / 2);
    }
    ctx.restore();

    drawStudioBorder(ctx, border, shape, w, h, bw, radiusPct);
    ctx.restore();

    if (mediaStream) {
      rafId = requestAnimationFrame(drawPreviewFrame);
    }
  }

  async function startLiveCamera() {
    try {
      mediaStream = await navigator.mediaDevices.getUserMedia({ video: true, audio: false });
      if (!videoEl) {
        videoEl = document.createElement('video');
        videoEl.muted = true;
        videoEl.playsInline = true;
      }
      videoEl.srcObject = mediaStream;
      await videoEl.play();
      if (toggleCamBtn) {
        toggleCamBtn.textContent = '■ DETENER CÁMARA';
        toggleCamBtn.classList.add('active-cam');
      }
      drawPreviewFrame();
      ensureSegmenterLoaded().then((ok) => {
        if (ok) segStatusEl.textContent = 'IA ONNX ACTIVA · 24 fondos · 34 marcos';
      });
    } catch (err) {
      showToast(`No se pudo abrir la camara: ${err.message}`, 'error');
    }
  }

  if (toggleCamBtn) {
    toggleCamBtn.addEventListener('click', () => {
      if (mediaStream) stopLiveCamera();
      else startLiveCamera();
    });
  }

  const bindRangeLabel = (input, label, suffix) => {
    if (!input) return;
    input.addEventListener('input', () => {
      if (label) label.textContent = `${input.value}${suffix}`;
      if (!mediaStream) drawPreviewFrame();
    });
  };
  bindRangeLabel(angleRange, angleVal, '°');
  bindRangeLabel(bwRange, bwVal, 'px');
  bindRangeLabel(radRange, radVal, '%');
  bindRangeLabel(briRange, briVal, '%');
  bindRangeLabel(conRange, conVal, '%');
  bindRangeLabel(sizeRange, sizeVal, '%');

  [shapeSel, borderSel, filterSel, mirrorChk, useBgChk].forEach(el => {
    if (el) el.addEventListener('change', () => { if (!mediaStream) drawPreviewFrame(); });
  });

  tabButtons.forEach(btn => {
    btn.addEventListener('click', () => {
      tabButtons.forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
      const tab = btn.dataset.cktab;
      tabCamera.classList.toggle('hidden', tab !== 'camera');
      tabKidnoez.classList.toggle('hidden', tab !== 'kidnoez');
      audioEngine.playBeep(520, 'square', 0.04);
    });
  });

  function renderSelectOptions(selectEl, items, selectedValue) {
    selectEl.innerHTML = items
      .map(it => `<option value="${it}" ${it === selectedValue ? 'selected' : ''}>${it.toUpperCase()}</option>`)
      .join('');
  }

  function renderEqSliders(gains) {
    const g = Array.isArray(gains) && gains.length === 5 ? gains : [0, 0, 0, 0, 0];
    eqWrap.innerHTML = EQ_LABELS.map((label, i) => `
      <div class="eq-band">
        <span class="eq-val" id="ck-eq-val-${i}">${g[i] > 0 ? '+' : ''}${g[i]}dB</span>
        <input type="range" class="eq-slider ck-eq-slider" data-band="${i}" min="-12" max="12" step="1" value="${g[i]}" />
        <span class="eq-label">${label}</span>
      </div>
    `).join('');

    eqWrap.querySelectorAll('.ck-eq-slider').forEach(sl => {
      sl.addEventListener('input', (e) => {
        const idx = parseInt(e.target.dataset.band, 10);
        const val = parseFloat(e.target.value);
        if (!currentKzConfig) return;
        currentKzConfig.eq[idx] = val;
        const lbl = document.getElementById(`ck-eq-val-${idx}`);
        if (lbl) lbl.textContent = `${val > 0 ? '+' : ''}${val}dB`;
      });
    });
  }

  function renderPresets() {
    presetsWrap.innerHTML = kzPresets.map(p => `
      <button type="button" class="pixel-opt-btn ck-preset-btn" data-id="${p.id}">${p.label}</button>
    `).join('');
    presetsWrap.querySelectorAll('.ck-preset-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const preset = kzPresets.find(p => p.id === btn.dataset.id);
        if (!preset || !currentKzConfig) return;
        currentKzConfig.eq = [...preset.gains];
        renderEqSliders(currentKzConfig.eq);
        audioEngine.playBeep(640, 'triangle', 0.04);
      });
    });
  }

  async function saveCameraStyle() {
    const payload = {
      ...(currentCameraStyle || {}),
      Shape: shapeSel.value,
      Border: borderSel.value,
      Filter: filterSel.value,
      Background: selectedBg,
      UseBackground: !!useBgChk?.checked,
      Mirror: mirrorChk.checked,
      BorderWidth: parseInt(bwRange?.value || '4', 10),
      CornerRadius: parseInt(radRange?.value || '18', 10),
      Angle: parseFloat(angleRange?.value || '0'),
      Brightness: parseInt(briRange?.value || '100', 10),
      Contrast: parseInt(conRange?.value || '100', 10),
      SizePercent: parseInt(sizeRange.value, 10),
      PosX: parseFloat(posXRange.value),
      PosY: parseFloat(posYRange.value),
      Colors: (currentCameraStyle && currentCameraStyle.Colors) || ['#F72585', '#7209B7', '#3A0CA3']
    };
    try {
      const res = await nativeFetch('/api/camera/style', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload)
      });
      const data = await res.json();
      if (!data.success) throw new Error(data.error || 'Error guardando estilo');
      currentCameraStyle = data.style;
      showToast('Configuración Studio guardada', 'ok');
    } catch (err) {
      showToast(`Error: ${err.message}`, 'error');
    }
  }

  if (saveCamBtn) saveCamBtn.addEventListener('click', saveCameraStyle);
  if (saveCamTopBtn) saveCamTopBtn.addEventListener('click', saveCameraStyle);

  saveKzBtn.addEventListener('click', async () => {
    if (!currentKzConfig) return;
    const payload = {
      ...currentKzConfig,
      on: kzOnChk.checked,
      asmr: kzAsmrChk.checked
    };
    try {
      const res = await nativeFetch('/api/kidnoez/config', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload)
      });
      const data = await res.json();
      if (!data.success) throw new Error(data.error || 'Error guardando KidNoez');
      currentKzConfig = data.config;
      showToast('Configuracion KidNoez y EQ guardados', 'ok');
    } catch (err) {
      showToast(`Error: ${err.message}`, 'error');
    }
  });

  async function loadAll() {
    try {
      const segRes = await nativeFetch('/api/camera/segmenter');
      const segData = await segRes.json();
      const avail = segData?.segmenter?.available;
      segStatusEl.textContent = avail
        ? 'IA ONNX LISTA · 34 marcos · 24 fondos'
        : 'IA ONNX no encontrada en runtime/';
      segStatusEl.style.color = avail ? 'var(--color-green)' : 'var(--color-red)';

      const styleRes = await nativeFetch('/api/camera/style');
      const styleData = await styleRes.json();
      currentCameraStyle = styleData?.style || {
        Shape: 'circle', Border: 'solid', Filter: 'none',
        Colors: ['#F72585', '#7209B7', '#3A0CA3'], Background: 'none',
        Mirror: false, PosX: 0.85, PosY: 0.8, SizePercent: 40, IsWide: false,
        BorderWidth: 4, CornerRadius: 18, Angle: 0, Brightness: 100, Contrast: 100, UseBackground: false
      };

      selectedBg = currentCameraStyle.Background || 'none';
      if (useBgChk) useBgChk.checked = !!currentCameraStyle.UseBackground || selectedBg !== 'none';
      if (previewWrap) {
        const found = VIRTUAL_BACKGROUNDS.find(b => b.id === selectedBg);
        previewWrap.style.background = found ? found.css : '#120d26';
      }
      renderBackgroundSwatches();

      renderSelectOptions(shapeSel, segData.shapes || ['circle'], currentCameraStyle.Shape);
      renderSelectOptions(borderSel, BORDER_STYLES, currentCameraStyle.Border);
      renderSelectOptions(filterSel, segData.filters || ['none'], currentCameraStyle.Filter);
      mirrorChk.checked = !!currentCameraStyle.Mirror;
      if (angleRange) { angleRange.value = currentCameraStyle.Angle ?? 0; angleVal.textContent = `${angleRange.value}°`; }
      if (bwRange) { bwRange.value = currentCameraStyle.BorderWidth ?? 4; bwVal.textContent = `${bwRange.value}px`; }
      if (radRange) { radRange.value = currentCameraStyle.CornerRadius ?? 18; radVal.textContent = `${radRange.value}%`; }
      if (briRange) { briRange.value = currentCameraStyle.Brightness ?? 100; briVal.textContent = `${briRange.value}%`; }
      if (conRange) { conRange.value = currentCameraStyle.Contrast ?? 100; conVal.textContent = `${conRange.value}%`; }
      sizeRange.value = currentCameraStyle.SizePercent || 40;
      sizeVal.textContent = `${sizeRange.value}%`;
      posXRange.value = currentCameraStyle.PosX ?? 0.85;
      posYRange.value = currentCameraStyle.PosY ?? 0.8;
      drawPreviewFrame();
    } catch (_) {
      renderSelectOptions(borderSel, BORDER_STYLES, 'solid');
      renderBackgroundSwatches();
      drawPreviewFrame();
    }

    if (isStandalone && !mediaStream) {
      startLiveCamera();
    }

    try {
      const [cfgRes, prRes, devRes] = await Promise.all([
        nativeFetch('/api/kidnoez/config'),
        nativeFetch('/api/kidnoez/presets'),
        nativeFetch('/api/audio/devices')
      ]);
      const cfgData = await cfgRes.json();
      const prData = await prRes.json();
      const devData = await devRes.json();

      currentKzConfig = cfgData?.config || {
        on: false, asmr: false, input: '', output: '', outv: 1,
        collapsed: false, settings: false, eqpanel: true, eq: [0, 0, 0, 0, 0], x: 0, y: 0
      };
      kzPresets = prData?.presets || [];
      kzOnChk.checked = !!currentKzConfig.on;
      kzAsmrChk.checked = !!currentKzConfig.asmr;
      renderPresets();
      renderEqSliders(currentKzConfig.eq);

      const cams = (devData?.video || []).map(v => `CAM: ${v}`);
      const mics = (devData?.audio || []).map(a => `MIC: ${a}`);
      const all = [...cams, ...mics];
      devicesEl.innerHTML = all.length
        ? all.map(d => `<div class="ck-device-row">${d}</div>`).join('')
        : '<div class="ck-device-row">Sin dispositivos detectados</div>';
    } catch (_) {
      devicesEl.innerHTML = '<div class="ck-device-row">Error leyendo dispositivos/KidNoez</div>';
    }
  }

  function open() {
    modal.classList.remove('hidden');
    loadAll();
  }

  function close() {
    stopLiveCamera();
    modal.classList.add('hidden');
  }

  closeBtn.addEventListener('click', close);
  cancelBtn.addEventListener('click', close);
  if (openTrigger) openTrigger.addEventListener('click', open);

  return { open, close };
}
