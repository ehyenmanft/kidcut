/**
 * KIDCUT LIVE PERSON SEGMENTER (ONNX Runtime Web - WASM)
 * Runs the bundled MediaPipe Selfie Segmentation model (`/models/selfie_segmentation.onnx`)
 * locally with offline WASM files (`/ort/`). Zero CDN, zero server round-trips.
 */

import * as ort from 'onnxruntime-web/wasm';

const MODEL_SIZE = 256;

let session = null;
let loadPromise = null;
let lastError = null;
let isInferring = false;
let lastMaskCanvas = null;

let inputCanvas = null;
let inputCtx = null;
let maskCanvas = null;
let maskCtx = null;
let personCanvas = null;
let personCtx = null;

function ensureCanvases(w, h) {
  if (!inputCanvas) {
    inputCanvas = document.createElement('canvas');
    inputCanvas.width = MODEL_SIZE;
    inputCanvas.height = MODEL_SIZE;
    inputCtx = inputCanvas.getContext('2d', { willReadFrequently: true });
  }
  if (!maskCanvas) {
    maskCanvas = document.createElement('canvas');
    maskCanvas.width = MODEL_SIZE;
    maskCanvas.height = MODEL_SIZE;
    maskCtx = maskCanvas.getContext('2d');
  }
  if (!personCanvas || personCanvas.width !== w || personCanvas.height !== h) {
    personCanvas = document.createElement('canvas');
    personCanvas.width = w;
    personCanvas.height = h;
    personCtx = personCanvas.getContext('2d');
  }
}

export function getSegmenterError() {
  return lastError;
}

export async function ensureSegmenterLoaded() {
  if (session) return true;
  if (loadPromise) return loadPromise;

  loadPromise = (async () => {
    try {
      const origin = window.location.origin;
      ort.env.wasm.wasmPaths = `${origin}/ort/`;
      ort.env.wasm.numThreads = 1;
      ort.env.wasm.proxy = false;
      ort.env.wasm.simd = true;

      session = await ort.InferenceSession.create(`${origin}/models/selfie_segmentation.onnx`, {
        executionProviders: ['wasm'],
        graphOptimizationLevel: 'all'
      });
      lastError = null;
      return true;
    } catch (err) {
      lastError = err?.message || String(err);
      console.error('[PersonSegmenter] Failed to load ONNX model:', err);
      loadPromise = null;
      return false;
    }
  })();

  return loadPromise;
}

export function isSegmenterReady() {
  return !!session;
}

/**
 * Draws a video frame into a destination rect using CSS `object-fit: cover` center-crop
 * so 16:9 / 4:3 webcams are never squashed inside square or circular bubbles.
 */
export function drawVideoCover(ctx, videoEl, dstW, dstH, mirror) {
  const vw = videoEl.videoWidth || dstW;
  const vh = videoEl.videoHeight || dstH;
  const srcAspect = vw / vh;
  const dstAspect = dstW / dstH;
  let sx = 0, sy = 0, sw = vw, sh = vh;
  if (srcAspect > dstAspect) {
    sw = vh * dstAspect;
    sx = (vw - sw) / 2;
  } else {
    sh = vw / dstAspect;
    sy = (vh - sh) / 2;
  }
  ctx.save();
  if (mirror) {
    ctx.translate(dstW, 0);
    ctx.scale(-1, 1);
  }
  ctx.drawImage(videoEl, sx, sy, sw, sh, 0, 0, dstW, dstH);
  ctx.restore();
}

/**
 * Triggers an async segmentation pass on the current video frame (non-blocking).
 * Keeps updating `lastMaskCanvas` as fast as the CPU completes inference.
 */
export function updatePersonMask(videoEl, mirror) {
  if (!session || isInferring || !videoEl || videoEl.readyState < 2) return;
  isInferring = true;

  ensureCanvases(MODEL_SIZE, MODEL_SIZE);
  inputCtx.clearRect(0, 0, MODEL_SIZE, MODEL_SIZE);
  drawVideoCover(inputCtx, videoEl, MODEL_SIZE, MODEL_SIZE, mirror);

  const imgData = inputCtx.getImageData(0, 0, MODEL_SIZE, MODEL_SIZE).data;
  const plane = MODEL_SIZE * MODEL_SIZE;
  const tensorData = new Float32Array(3 * plane);
  for (let i = 0; i < plane; i++) {
    const o = i * 4;
    tensorData[i] = imgData[o] / 255.0;                // R
    tensorData[plane + i] = imgData[o + 1] / 255.0;    // G
    tensorData[2 * plane + i] = imgData[o + 2] / 255.0; // B
  }

  const inputName = session.inputNames[0] || 'pixel_values';
  const tensor = new ort.Tensor('float32', tensorData, [1, 3, MODEL_SIZE, MODEL_SIZE]);
  session
    .run({ [inputName]: tensor })
    .then((outputs) => {
      const outName = session.outputNames[0] || Object.keys(outputs)[0];
      const out = outputs[outName].data;
      const maskImg = maskCtx.createImageData(MODEL_SIZE, MODEL_SIZE);
      for (let i = 0; i < plane; i++) {
        // Soft threshold for clean hair & shoulder cutout
        const p = out[i];
        const alpha = p <= 0.32 ? 0 : p >= 0.62 ? 255 : Math.round(((p - 0.32) / 0.3) * 255);
        const o = i * 4;
        maskImg.data[o] = 255;
        maskImg.data[o + 1] = 255;
        maskImg.data[o + 2] = 255;
        maskImg.data[o + 3] = alpha;
      }
      maskCtx.putImageData(maskImg, 0, 0);
      lastMaskCanvas = maskCanvas;
    })
    .catch((err) => {
      lastError = err?.message || String(err);
    })
    .finally(() => {
      isInferring = false;
    });
}

/**
 * Draws the segmented person foreground onto `targetCtx` using the latest mask.
 * Returns true if a mask was applied, false otherwise.
 */
export function drawSegmentedPerson(targetCtx, videoEl, w, h, mirror, cssFilter) {
  if (!lastMaskCanvas) return false;
  ensureCanvases(w, h);

  personCtx.save();
  personCtx.clearRect(0, 0, w, h);
  personCtx.globalCompositeOperation = 'source-over';
  personCtx.filter = cssFilter || 'none';
  drawVideoCover(personCtx, videoEl, w, h, mirror);
  personCtx.restore();

  personCtx.save();
  personCtx.globalCompositeOperation = 'destination-in';
  personCtx.drawImage(lastMaskCanvas, 0, 0, w, h);
  personCtx.restore();

  targetCtx.drawImage(personCanvas, 0, 0, w, h);
  return true;
}
