/**
 * KIDCUT CAMERA STYLE & KIDNOEZ (5-BAND EQ) MODAL
 * Live webcam preview with 10 shapes, 6 borders, 8 filters, mirror,
 * and 24 virtual backgrounds, synced directly with the Rust backend:
 *  - GET/POST /api/camera/style
 *  - GET /api/camera/segmenter
 *  - GET /api/audio/devices
 *  - GET/POST /api/kidnoez/config
 *  - GET /api/kidnoez/presets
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

function applyShapeClip(ctx, shape, w, h) {
  const cx = w / 2;
  const cy = h / 2;
  const r = Math.min(w, h) * 0.44;
  ctx.beginPath();
  switch (shape) {
    case 'circle':
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      break;
    case 'rounded':
      ctx.roundRect(cx - r, cy - r * 0.85, r * 2, r * 1.7, 24);
      break;
    case 'square':
      ctx.rect(cx - r, cy - r, r * 2, r * 2);
      break;
    case 'pill':
      ctx.roundRect(cx - r, cy - r * 0.65, r * 2, r * 1.3, r * 0.65);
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
        const rad = i % 2 === 0 ? r : r * 0.48;
        const a = (i * Math.PI) / 5 - Math.PI / 2;
        const x = cx + Math.cos(a) * rad;
        const y = cy + Math.sin(a) * rad;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
      break;
    }
    case 'heart': {
      const s = r * 0.92;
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

function cssFilterFor(filter) {
  switch (filter) {
    case 'bw': return 'grayscale(100%)';
    case 'sepia': return 'sepia(100%)';
    case 'vintage': return 'sepia(45%) contrast(1.1) brightness(0.92)';
    case 'cyber': return 'contrast(1.25) saturate(1.6) hue-rotate(15deg)';
    case 'warm': return 'sepia(25%) saturate(1.25) brightness(1.05)';
    case 'cool': return 'hue-rotate(185deg) saturate(0.85) brightness(1.05)';
    default: return 'none';
  }
}

export function setupCameraKidNoezModal() {
  const modal = document.getElementById('camera-kidnoez-modal');
  if (!modal) return { open: () => {}, close: () => {} };

  const tabButtons = modal.querySelectorAll('.ck-tab-btn');
  const tabCamera = document.getElementById('ck-tab-camera');
  const tabKidnoez = document.getElementById('ck-tab-kidnoez');
  const closeBtn = document.getElementById('btn-close-ck');
  const cancelBtn = document.getElementById('btn-cancel-ck');
  const openTrigger = document.getElementById('btn-camera-kidnoez-modal');

  // Live preview controls
  const previewWrap = document.getElementById('ck-preview-stage');
  const previewCanvas = document.getElementById('ck-live-preview');
  const toggleCamBtn = document.getElementById('btn-ck-toggle-cam');
  const bgGrid = document.getElementById('ck-bg-grid');

  // Camera controls
  const segStatusEl = document.getElementById('ck-seg-status');
  const shapeSel = document.getElementById('ck-cam-shape');
  const borderSel = document.getElementById('ck-cam-border');
  const filterSel = document.getElementById('ck-cam-filter');
  const mirrorChk = document.getElementById('ck-cam-mirror');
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
        if (previewWrap) {
          const found = VIRTUAL_BACKGROUNDS.find(b => b.id === selectedBg);
          previewWrap.style.background = found ? found.css : '#120d26';
        }
        bgGrid.querySelectorAll('.ck-bg-swatch').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        audioEngine.playBeep(560, 'triangle', 0.03);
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
      toggleCamBtn.textContent = '▶ ACTIVAR VISTA PREVIA';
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

    ctx.save();
    applyShapeClip(ctx, shape, w, h);
    ctx.clip();

    if (videoEl && videoEl.readyState >= 2) {
      const useAiBg = selectedBg !== 'none' && isSegmenterReady();
      if (useAiBg) {
        updatePersonMask(videoEl, mirror);
        // Paint blurred real room behind the person when 'blur' is selected; otherwise transparent so CSS stage gradient shows through
        if (selectedBg === 'blur') {
          ctx.save();
          ctx.filter = 'blur(12px)';
          if (mirror) {
            ctx.translate(w, 0);
            ctx.scale(-1, 1);
          }
          ctx.drawImage(videoEl, 0, 0, w, h);
          ctx.restore();
        }
        const drew = drawSegmentedPerson(ctx, videoEl, w, h, mirror, filter === 'pixel' ? 'none' : cssFilterFor(filter));
        if (!drew) {
          ctx.save();
          ctx.filter = cssFilterFor(filter);
          if (mirror) {
            ctx.translate(w, 0);
            ctx.scale(-1, 1);
          }
          ctx.drawImage(videoEl, 0, 0, w, h);
          ctx.restore();
        }
      } else {
        ctx.save();
        if (filter === 'pixel') {
          const tmpW = 48;
          const tmpH = 36;
          ctx.imageSmoothingEnabled = false;
          ctx.filter = 'none';
          if (mirror) {
            ctx.translate(w, 0);
            ctx.scale(-1, 1);
          }
          ctx.drawImage(videoEl, 0, 0, tmpW, tmpH);
          ctx.drawImage(previewCanvas, 0, 0, tmpW, tmpH, 0, 0, w, h);
        } else {
          ctx.filter = cssFilterFor(filter);
          if (mirror) {
            ctx.translate(w, 0);
            ctx.scale(-1, 1);
          }
          ctx.drawImage(videoEl, 0, 0, w, h);
        }
        ctx.restore();
      }
    } else {
      ctx.fillStyle = '#1b1638';
      ctx.fillRect(0, 0, w, h);
      ctx.fillStyle = '#9b8ec4';
      ctx.font = 'bold 12px "Segoe UI", sans-serif';
      ctx.textAlign = 'center';
      ctx.fillText('Pulsa "ACTIVAR VISTA PREVIA"', w / 2, h / 2 - 4);
      ctx.fillText('para ver tu camara en vivo', w / 2, h / 2 + 14);
    }
    ctx.restore();

    // Draw border overlay
    if (border !== 'none') {
      ctx.save();
      applyShapeClip(ctx, shape, w, h);
      ctx.lineWidth = border === 'double' ? 6 : border === 'brush' ? 5 : 3;
      if (border === 'dashed') ctx.setLineDash([10, 6]);
      if (border === 'neon') {
        ctx.strokeStyle = '#00f0ff';
        ctx.shadowColor = '#00f0ff';
        ctx.shadowBlur = 12;
      } else if (border === 'brush') {
        ctx.strokeStyle = '#f72585';
      } else {
        ctx.strokeStyle = '#ffd200';
      }
      ctx.stroke();
      if (border === 'double') {
        ctx.lineWidth = 2;
        ctx.strokeStyle = '#0d0a1a';
        ctx.stroke();
      }
      ctx.restore();
    }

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
        toggleCamBtn.textContent = '■ DETENER VISTA PREVIA';
        toggleCamBtn.classList.add('active-cam');
      }
      drawPreviewFrame();
      showToast('Vista previa activa — cargando IA de fondo...', 'info');
      ensureSegmenterLoaded().then((ok) => {
        if (ok) showToast('IA de segmentacion ONNX lista (fondos en vivo)', 'ok');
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

  [shapeSel, borderSel, filterSel, mirrorChk].forEach(el => {
    el.addEventListener('change', () => {
      if (!mediaStream) drawPreviewFrame();
    });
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

  sizeRange.addEventListener('input', () => {
    sizeVal.textContent = `${sizeRange.value}%`;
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

  async function loadAll() {
    try {
      const segRes = await nativeFetch('/api/camera/segmenter');
      const segData = await segRes.json();
      const avail = segData?.segmenter?.available;
      segStatusEl.textContent = avail
        ? 'IA ONNX LISTA (selfie_segmentation.onnx) · 24 fondos virtuales'
        : 'IA ONNX NO ENCONTRADA EN runtime/';
      segStatusEl.style.color = avail ? 'var(--color-green)' : 'var(--color-red)';

      const styleRes = await nativeFetch('/api/camera/style');
      const styleData = await styleRes.json();
      currentCameraStyle = styleData?.style || {
        Shape: 'circle', Border: 'solid', Filter: 'none',
        Colors: ['#F72585', '#7209B7', '#3A0CA3'], Background: 'none',
        Mirror: false, PosX: 0.85, PosY: 0.8, SizePercent: 40, IsWide: false
      };

      selectedBg = currentCameraStyle.Background || 'none';
      if (previewWrap) {
        const found = VIRTUAL_BACKGROUNDS.find(b => b.id === selectedBg);
        previewWrap.style.background = found ? found.css : '#120d26';
      }
      renderBackgroundSwatches();

      renderSelectOptions(shapeSel, segData.shapes || ['circle'], currentCameraStyle.Shape);
      renderSelectOptions(borderSel, segData.borders || ['solid'], currentCameraStyle.Border);
      renderSelectOptions(filterSel, segData.filters || ['none'], currentCameraStyle.Filter);
      mirrorChk.checked = !!currentCameraStyle.Mirror;
      sizeRange.value = currentCameraStyle.SizePercent || 40;
      sizeVal.textContent = `${sizeRange.value}%`;
      posXRange.value = currentCameraStyle.PosX ?? 0.85;
      posYRange.value = currentCameraStyle.PosY ?? 0.8;
      drawPreviewFrame();
    } catch (_) {
      segStatusEl.textContent = 'Backend nativo no disponible';
      segStatusEl.style.color = 'var(--color-red)';
      renderBackgroundSwatches();
      drawPreviewFrame();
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

  saveCamBtn.addEventListener('click', async () => {
    if (!currentCameraStyle) return;
    const payload = {
      ...currentCameraStyle,
      Shape: shapeSel.value,
      Border: borderSel.value,
      Filter: filterSel.value,
      Background: selectedBg,
      Mirror: mirrorChk.checked,
      SizePercent: parseInt(sizeRange.value, 10),
      PosX: parseFloat(posXRange.value),
      PosY: parseFloat(posYRange.value)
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
      audioEngine.playPowerup();
      showToast(`Estilo y fondo "${selectedBg}" guardados`, 'ok');
    } catch (err) {
      showToast(`Error: ${err.message}`, 'error');
    }
  });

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
      audioEngine.playPowerup();
      showToast('Configuracion KidNoez y EQ guardados', 'ok');
    } catch (err) {
      showToast(`Error: ${err.message}`, 'error');
    }
  });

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
