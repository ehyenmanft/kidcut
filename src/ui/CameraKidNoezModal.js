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
  applyShapeClip,
  bgSwatchCss,
  BORDER_STYLES,
  CAMERA_SHAPES,
  drawFrameBorder,
  drawVirtualBackground,
  VIRTUAL_BACKGROUNDS
} from '../engine/CameraStyles.js';
import {
  drawSegmentedPerson,
  drawVideoCover,
  ensureSegmenterLoaded,
  getSegmenterError,
  isSegmenterReady,
  updatePersonMask
} from '../engine/PersonSegmenter.js';
import { showToast } from './Toast.js';

const EQ_LABELS = ['60', '250', '1K', '4K', '12K'];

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
  const col1Input = document.getElementById('ck-cam-col1');
  const col2Input = document.getElementById('ck-cam-col2');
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
              style="background: ${bgSwatchCss(bg)};">
        <span>${bg.label}</span>
      </button>
    `).join('');

    bgGrid.querySelectorAll('.ck-bg-swatch').forEach(btn => {
      btn.addEventListener('click', () => {
        selectedBg = btn.dataset.bg;
        if (useBgChk) useBgChk.checked = selectedBg !== 'none';
        bgGrid.querySelectorAll('.ck-bg-swatch').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        if (!mediaStream) drawPreviewFrame(performance.now());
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

  function drawPreviewFrame(tick = 0) {
    if (!previewCanvas) return;
    const ctx = previewCanvas.getContext('2d');
    const w = previewCanvas.width;
    const h = previewCanvas.height;
    ctx.clearRect(0, 0, w, h);

    // Keep outer stage dark/neutral so wallpaper stays ONLY INSIDE the framed area!
    if (previewWrap) previewWrap.style.background = 'repeating-conic-gradient(#1f2430 0% 25%, #141821 0% 50%) 50% / 16px 16px';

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
    const bgSpec = VIRTUAL_BACKGROUNDS.find(b => b.id === selectedBg) || VIRTUAL_BACKGROUNDS[0];
    const c1 = col1Input?.value || '#a5b4fc';
    const c2 = col2Input?.value || '#f72585';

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
        if (bgSpec.type === 'blur') {
          ctx.save();
          ctx.filter = `blur(${bgSpec.blur || 13}px)`;
          drawVideoCover(ctx, videoEl, w, h, mirror);
          ctx.restore();
        } else if (bgSpec.type !== 'transparent') {
          drawVirtualBackground(ctx, selectedBg, w, h, tick);
        }
        drawSegmentedPerson(ctx, videoEl, w, h, mirror, cssF);
      } else {
        ctx.save();
        if (filter === 'pixel') {
          const tmpW = 64, tmpH = 48;
          ctx.imageSmoothingEnabled = false;
          drawVideoCover(ctx, videoEl, tmpW, tmpH, mirror);
          ctx.drawImage(previewCanvas, 0, 0, tmpW, tmpH, 0, 0, w, h);
        } else {
          ctx.filter = cssF;
          drawVideoCover(ctx, videoEl, w, h, mirror);
        }
        ctx.restore();
      }
    } else if (bgSpec.type !== 'transparent') {
      drawVirtualBackground(ctx, selectedBg, w, h, tick);
    }
    ctx.restore();

    drawFrameBorder(ctx, border, shape, w, h, bw, radiusPct, c1, c2, tick);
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
        if (ok) {
          segStatusEl.textContent = 'IA ONNX ACTIVA · 90 marcos · 50 fondos';
          segStatusEl.style.color = 'var(--color-green)';
        } else {
          segStatusEl.textContent = `IA ONNX ERROR: ${getSegmenterError() || 'no cargo'}`;
          segStatusEl.style.color = 'var(--color-red)';
        }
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

  [shapeSel, borderSel, filterSel, mirrorChk, useBgChk, col1Input, col2Input].forEach(el => {
    if (el) el.addEventListener('change', () => { if (!mediaStream) drawPreviewFrame(performance.now()); });
    if (el && el.type === 'color') el.addEventListener('input', () => { if (!mediaStream) drawPreviewFrame(performance.now()); });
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
      Colors: [col1Input?.value || '#a5b4fc', col2Input?.value || '#f72585', '#3a0ca3']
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
        ? 'IA ONNX LISTA · 90 marcos · 50 fondos'
        : 'IA ONNX no encontrada en runtime/';
      segStatusEl.style.color = avail ? 'var(--color-green)' : 'var(--color-red)';

      const styleRes = await nativeFetch('/api/camera/style');
      const styleData = await styleRes.json();
      currentCameraStyle = styleData?.style || {
        Shape: 'circle', Border: 'solid', Filter: 'none',
        Colors: ['#a5b4fc', '#f72585', '#3a0ca3'], Background: 'none',
        Mirror: false, PosX: 0.85, PosY: 0.8, SizePercent: 40, IsWide: false,
        BorderWidth: 4, CornerRadius: 18, Angle: 0, Brightness: 100, Contrast: 100, UseBackground: false
      };

      selectedBg = currentCameraStyle.Background || 'none';
      if (useBgChk) useBgChk.checked = selectedBg !== 'none' && currentCameraStyle.UseBackground !== false;
      if (col1Input && currentCameraStyle.Colors?.[0]) col1Input.value = currentCameraStyle.Colors[0];
      if (col2Input && currentCameraStyle.Colors?.[1]) col2Input.value = currentCameraStyle.Colors[1];
      renderBackgroundSwatches();

      renderSelectOptions(shapeSel, segData.shapes || CAMERA_SHAPES, currentCameraStyle.Shape);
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
