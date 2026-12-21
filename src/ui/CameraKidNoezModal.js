/**
 * KIDCUT CAMERA STYLE & KIDNOEZ (5-BAND EQ) MODAL
 * Connects directly to the Rust backend:
 *  - GET/POST /api/camera/style
 *  - GET /api/camera/segmenter
 *  - GET /api/audio/devices
 *  - GET/POST /api/kidnoez/config
 *  - GET /api/kidnoez/presets
 */

import { audioEngine } from '../engine/AudioEngine.js';
import { nativeFetch } from '../engine/NativeBridge.js';
import { showToast } from './Toast.js';

const EQ_LABELS = ['60', '250', '1K', '4K', '12K'];

export function setupCameraKidNoezModal() {
  const modal = document.getElementById('camera-kidnoez-modal');
  if (!modal) return { open: () => {}, close: () => {} };

  const tabButtons = modal.querySelectorAll('.ck-tab-btn');
  const tabCamera = document.getElementById('ck-tab-camera');
  const tabKidnoez = document.getElementById('ck-tab-kidnoez');
  const closeBtn = document.getElementById('btn-close-ck');
  const cancelBtn = document.getElementById('btn-cancel-ck');
  const openTrigger = document.getElementById('btn-camera-kidnoez-modal');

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
    // 1. Camera segmenter + style
    try {
      const segRes = await nativeFetch('/api/camera/segmenter');
      const segData = await segRes.json();
      const avail = segData?.segmenter?.available;
      segStatusEl.textContent = avail
        ? 'IA ONNX LISTA (selfie_segmentation.onnx)'
        : 'IA ONNX NO ENCONTRADA EN runtime/';
      segStatusEl.style.color = avail ? 'var(--color-green)' : 'var(--color-red)';

      const styleRes = await nativeFetch('/api/camera/style');
      const styleData = await styleRes.json();
      currentCameraStyle = styleData?.style || {
        Shape: 'circle', Border: 'solid', Filter: 'none',
        Colors: ['#F72585', '#7209B7', '#3A0CA3'], Background: 'none',
        Mirror: false, PosX: 0.85, PosY: 0.8, SizePercent: 40, IsWide: false
      };

      renderSelectOptions(shapeSel, segData.shapes || ['circle'], currentCameraStyle.Shape);
      renderSelectOptions(borderSel, segData.borders || ['solid'], currentCameraStyle.Border);
      renderSelectOptions(filterSel, segData.filters || ['none'], currentCameraStyle.Filter);
      mirrorChk.checked = !!currentCameraStyle.Mirror;
      sizeRange.value = currentCameraStyle.SizePercent || 40;
      sizeVal.textContent = `${sizeRange.value}%`;
      posXRange.value = currentCameraStyle.PosX ?? 0.85;
      posYRange.value = currentCameraStyle.PosY ?? 0.8;
    } catch (_) {
      segStatusEl.textContent = 'Backend nativo no disponible';
      segStatusEl.style.color = 'var(--color-red)';
    }

    // 2. KidNoez config + presets + devices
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
      showToast('Estilo de camara guardado', 'ok');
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
    modal.classList.add('hidden');
  }

  closeBtn.addEventListener('click', close);
  cancelBtn.addEventListener('click', close);
  if (openTrigger) openTrigger.addEventListener('click', open);

  return { open, close };
}
