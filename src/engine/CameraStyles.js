/**
 * KIDCUT CAMERA STYLES ENGINE (SHARED)
 * 50 Zoom/Meet/Discord-style virtual backgrounds/wallpapers (including real room,
 * transparent cutout, and blur) + 50 customizable border & frame styles + 10 shapes.
 * Painted directly onto Canvas INSIDE the framed area behind the AI-segmented person.
 */

export const CAMERA_SHAPES = [
  'circle', 'rounded', 'square', 'hexagon', 'octagon',
  'diamond', 'star', 'heart', 'blob', 'pill'
];

export const BORDER_STYLES = [
  // Basic & Neon (14)
  'none', 'solid', 'double', 'triple', 'dashed', 'dotted',
  'neon-cyan', 'neon-magenta', 'neon-gold', 'neon-green', 'neon-purple',
  'neon-red', 'neon-blue', 'neon-orange',
  // Gradients (10)
  'gradient-sunset', 'gradient-cyber', 'gradient-aurora', 'gradient-fire',
  'gradient-ice', 'gradient-gold', 'gradient-rainbow', 'gradient-ocean',
  'gradient-forest', 'gradient-berry',
  // Artistic & Studio (26)
  'brush', 'brush-soft', 'sketch', 'comic', 'arcade-pixel', 'glass',
  'shadow-lift', 'inner-glow', 'bevel', 'vintage-frame', 'film-strip',
  'hud-corner', 'reticle', 'brackets', 'wave', 'zigzag', 'ring-split',
  'chrome', 'copper', 'rose-gold', 'hologram', 'polaroid', 'stamp',
  'scallop', 'dots-ring', 'glitch-rgb',
  // +40 New: Brush/Paint, Dots/Geo, Japanese/Oriental, Tech/Premium
  'brush-wide', 'brush-splatter', 'brush-ink', 'watercolor',
  'chalk', 'crayon', 'spray-paint', 'oil-stroke',
  'dots-gold', 'dots-neon', 'dots-dual', 'dots-big',
  'hex-frame', 'diamond-chain', 'triangle-trim', 'cross-hatch',
  'kintsugi', 'torii-red', 'seigaiha', 'bamboo',
  'washi-tape', 'ink-wash', 'origami', 'shoji', 'sakura-petal', 'zen-circle',
  'circuit-board', 'laser-grid', 'radar-sweep', 'crt-bezel',
  'vhs-frame', 'cinema-bar', 'magazine', 'marble-gold',
  'wood-carved', 'crystal-ice', 'flame-ring', 'star-dust',
  'ribbon-duo', 'aurora-pulse'
];

/** 50 virtual backgrounds / wallpapers drawn inside the framed area */
export const VIRTUAL_BACKGROUNDS = [
  { id: 'none', label: 'Real', type: 'none', c1: '#18132d', c2: '#18132d' },
  { id: 'transparent', label: 'Transparente', type: 'transparent', c1: 'transparent', c2: 'transparent' },
  { id: 'blur-soft', label: 'Blur Suave', type: 'blur', blur: 6, c1: '#334155', c2: '#1e293b' },
  { id: 'blur', label: 'Blur Medio', type: 'blur', blur: 13, c1: '#334155', c2: '#0f172a' },
  { id: 'blur-heavy', label: 'Blur Fuerte', type: 'blur', blur: 24, c1: '#1e293b', c2: '#020617' },
  { id: 'studio-dark', label: 'Estudio Pro', type: 'studio', c1: '#1e293b', c2: '#0f172a', c3: '#38bdf8' },
  { id: 'studio-warm', label: 'Estudio Cálido', type: 'studio', c1: '#3b2416', c2: '#140c07', c3: '#f59e0b' },
  { id: 'office-modern', label: 'Oficina', type: 'office', c1: '#e2e8f0', c2: '#94a3b8', c3: '#334155' },
  { id: 'office-brick', label: 'Loft Ladrillo', type: 'grid', c1: '#5c2c24', c2: '#331713', c3: '#7f3e33' },
  { id: 'office-wood', label: 'Madera', type: 'stripes', c1: '#5b3a29', c2: '#3d2518', c3: '#7a523c' },
  { id: 'library', label: 'Biblioteca', type: 'stripes', c1: '#2e1f18', c2: '#17100c', c3: '#8d5b4c' },
  { id: 'cafe', label: 'Café', type: 'bokeh', c1: '#3d2314', c2: '#1a0e08', c3: '#f4a261' },
  { id: 'penthouse', label: 'Penthouse', type: 'city', c1: '#0f172a', c2: '#334155', c3: '#fbbf24' },
  { id: 'sunset', label: 'Atardecer', type: 'sun', c1: '#1a103c', c2: '#f72585', c3: '#ffd200' },
  { id: 'sunrise', label: 'Amanecer', type: 'sun', c1: '#312e81', c2: '#fb7185', c3: '#fde68a' },
  { id: 'synthwave', label: 'Synthwave', type: 'synth', c1: '#120458', c2: '#ff007f', c3: '#ffd200' },
  { id: 'vaporwave', label: 'Vaporwave', type: 'synth', c1: '#ff71ce', c2: '#01cdfe', c3: '#b967ff' },
  { id: 'cyber-city', label: 'Cyber City', type: 'city', c1: '#0d0221', c2: '#7209b7', c3: '#00f0ff' },
  { id: 'tokyo-night', label: 'Tokyo Night', type: 'city', c1: '#0b1026', c2: '#1e1b4b', c3: '#f43f5e' },
  { id: 'neon-grid', label: 'Grid Neón', type: 'grid', c1: '#050512', c2: '#0d0b24', c3: '#00f0ff' },
  { id: 'galaxy', label: 'Galaxia', type: 'stars', c1: '#090018', c2: '#4c1d95', c3: '#ec4899' },
  { id: 'nebula', label: 'Nebulosa', type: 'bokeh', c1: '#0c0a24', c2: '#7e22ce', c3: '#38bdf8' },
  { id: 'aurora', label: 'Aurora', type: 'wave', c1: '#042f2e', c2: '#0f766e', c3: '#39ff14' },
  { id: 'milky-way', label: 'Vía Láctea', type: 'stars', c1: '#020617', c2: '#1e3a8a', c3: '#e0f2fe' },
  { id: 'planet', label: 'Planeta', type: 'sun', c1: '#020617', c2: '#1d4ed8', c3: '#93c5fd' },
  { id: 'space-station', label: 'Órbita', type: 'stars', c1: '#020617', c2: '#0f172a', c3: '#38bdf8' },
  { id: 'matrix', label: 'Matrix', type: 'matrix', c1: '#000d00', c2: '#002600', c3: '#00ff41' },
  { id: 'code-rain', label: 'Código', type: 'matrix', c1: '#020617', c2: '#064e3b', c3: '#10b981' },
  { id: 'terminal', label: 'Terminal', type: 'stripes', c1: '#021a02', c2: '#052e05', c3: '#22c55e' },
  { id: 'arcade', label: 'Arcade', type: 'grid', c1: '#1b1638', c2: '#4c1d95', c3: '#ffd200' },
  { id: 'pixel-sky', label: 'Cielo 8-Bit', type: 'wave', c1: '#2563eb', c2: '#60a5fa', c3: '#fef08a' },
  { id: 'retro-tv', label: 'TV Retro', type: 'stripes', c1: '#111827', c2: '#1f2937', c3: '#6366f1' },
  { id: 'ocean', label: 'Océano', type: 'wave', c1: '#03045e', c2: '#0077b6', c3: '#48cae4' },
  { id: 'beach', label: 'Playa', type: 'sun', c1: '#0284c7', c2: '#38bdf8', c3: '#fde047' },
  { id: 'tropical', label: 'Tropical', type: 'wave', c1: '#065f46', c2: '#10b981', c3: '#fde047' },
  { id: 'mountain', label: 'Montaña', type: 'city', c1: '#0f172a', c2: '#475569', c3: '#cbd5e1' },
  { id: 'forest', label: 'Bosque', type: 'bokeh', c1: '#052e16', c2: '#166534', c3: '#4ade80' },
  { id: 'lake', label: 'Lago', type: 'wave', c1: '#1e3a8a', c2: '#2563eb', c3: '#bfdbfe' },
  { id: 'desert', label: 'Desierto', type: 'sun', c1: '#9a3412', c2: '#f97316', c3: '#fed7aa' },
  { id: 'sakura', label: 'Sakura', type: 'bokeh', c1: '#831843', c2: '#f472b6', c3: '#fce7f3' },
  { id: 'autumn', label: 'Otoño', type: 'bokeh', c1: '#451a03', c2: '#b45309', c3: '#fbbf24' },
  { id: 'winter', label: 'Invierno', type: 'stars', c1: '#0f172a', c2: '#38bdf8', c3: '#f8fafc' },
  { id: 'rain-window', label: 'Lluvia', type: 'matrix', c1: '#0f172a', c2: '#1e293b', c3: '#94a3b8' },
  { id: 'fire', label: 'Fuego', type: 'wave', c1: '#370617', c2: '#dc2f02', c3: '#faa307' },
  { id: 'volcano', label: 'Volcán', type: 'bokeh', c1: '#1c0a0a', c2: '#991b1b', c3: '#fb923c' },
  { id: 'gold-bokeh', label: 'Bokeh Oro', type: 'bokeh', c1: '#1c1408', c2: '#713f12', c3: '#ffd200' },
  { id: 'lavender', label: 'Lavanda', type: 'wave', c1: '#581c87', c2: '#a855f7', c3: '#f3e8ff' },
  { id: 'marble-white', label: 'Mármol', type: 'studio', c1: '#f8fafc', c2: '#cbd5e1', c3: '#94a3b8' },
  { id: 'emerald', label: 'Esmeralda', type: 'bokeh', c1: '#022c22', c2: '#059669', c3: '#6ee7b7' },
  { id: 'midnight', label: 'Medianoche', type: 'stars', c1: '#020617', c2: '#172554', c3: '#60a5fa' }
];

export function bgSwatchCss(bg) {
  if (bg.type === 'transparent') {
    return 'repeating-conic-gradient(#374151 0% 25%, #1f2937 0% 50%) 50% / 10px 10px';
  }
  return `linear-gradient(135deg, ${bg.c1}, ${bg.c2}${bg.c3 ? `, ${bg.c3}` : ''})`;
}

/** Paints any of the 50 virtual wallpapers directly onto `ctx` inside the clipped frame. */
export function drawVirtualBackground(ctx, bgId, w, h, tick = 0) {
  const bg = VIRTUAL_BACKGROUNDS.find(b => b.id === bgId) || VIRTUAL_BACKGROUNDS[0];
  if (bg.type === 'transparent') return;

  const g = ctx.createLinearGradient(0, 0, w, h);
  g.addColorStop(0, bg.c1);
  g.addColorStop(1, bg.c2);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, w, h);

  const c3 = bg.c3 || '#ffffff';

  if (bg.type === 'studio') {
    const rg = ctx.createRadialGradient(w * 0.5, h * 0.38, w * 0.05, w * 0.5, h * 0.5, w * 0.65);
    rg.addColorStop(0, c3 + '55');
    rg.addColorStop(1, 'transparent');
    ctx.fillStyle = rg;
    ctx.fillRect(0, 0, w, h);
  } else if (bg.type === 'sun' || bg.type === 'synth') {
    const sg = ctx.createLinearGradient(0, 0, 0, h);
    sg.addColorStop(0, bg.c1);
    sg.addColorStop(0.55, bg.c2);
    sg.addColorStop(1, c3);
    ctx.fillStyle = sg;
    ctx.fillRect(0, 0, w, h);
    ctx.save();
    ctx.fillStyle = c3;
    ctx.beginPath();
    ctx.arc(w / 2, h * 0.54, Math.min(w, h) * 0.28, 0, Math.PI * 2);
    ctx.fill();
    if (bg.type === 'synth') {
      ctx.fillStyle = bg.c2;
      for (let i = 0; i < 6; i++) {
        ctx.fillRect(w * 0.15, h * (0.48 + i * 0.045), w * 0.7, 3 + i * 0.8);
      }
      ctx.strokeStyle = c3 + '88';
      ctx.lineWidth = 1.5;
      for (let i = 0; i < 8; i++) {
        const y = h * 0.68 + i * (h * 0.042);
        ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
      }
      for (let i = -4; i <= 4; i++) {
        ctx.beginPath(); ctx.moveTo(w / 2 + i * 14, h * 0.68); ctx.lineTo(w / 2 + i * 55, h); ctx.stroke();
      }
    }
    ctx.restore();
  } else if (bg.type === 'stars') {
    for (let i = 0; i < 55; i++) {
      const sx = ((i * 73 + 17) % 100) / 100 * w;
      const sy = ((i * 41 + 29) % 100) / 100 * h;
      const sr = (i % 3) + 0.8;
      ctx.fillStyle = i % 4 === 0 ? c3 : '#ffffffcc';
      ctx.beginPath(); ctx.arc(sx, sy, sr, 0, Math.PI * 2); ctx.fill();
    }
  } else if (bg.type === 'bokeh') {
    for (let i = 0; i < 16; i++) {
      const bx = ((i * 61 + 13) % 100) / 100 * w;
      const by = ((i * 37 + 19) % 100) / 100 * h;
      const br = 14 + (i % 5) * 9;
      ctx.fillStyle = c3 + '2e';
      ctx.beginPath(); ctx.arc(bx, by, br, 0, Math.PI * 2); ctx.fill();
    }
  } else if (bg.type === 'grid') {
    ctx.strokeStyle = c3 + '55';
    ctx.lineWidth = 1.2;
    const step = 28;
    for (let x = 0; x < w; x += step) {
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke();
    }
    for (let y = 0; y < h; y += step) {
      ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
    }
  } else if (bg.type === 'stripes') {
    ctx.fillStyle = c3 + '26';
    for (let y = 0; y < h; y += 16) ctx.fillRect(0, y, w, 6);
  } else if (bg.type === 'wave') {
    for (let k = 0; k < 3; k++) {
      ctx.fillStyle = c3 + (k === 0 ? '33' : k === 1 ? '26' : '1a');
      ctx.beginPath();
      ctx.moveTo(0, h);
      for (let x = 0; x <= w; x += 12) {
        const y = h * (0.45 + k * 0.14) + Math.sin(x * 0.03 + k + tick * 0.001) * 18;
        ctx.lineTo(x, y);
      }
      ctx.lineTo(w, h);
      ctx.closePath();
      ctx.fill();
    }
  } else if (bg.type === 'city') {
    ctx.fillStyle = c3 + '22';
    for (let i = 0; i < 14; i++) {
      const bw = w / 12;
      const bh = h * (0.25 + ((i * 29) % 45) / 100);
      const bx = i * (w / 13) - 6;
      ctx.fillStyle = '#090914cc';
      ctx.fillRect(bx, h - bh, bw, bh);
      ctx.fillStyle = c3 + 'aa';
      for (let wy = h - bh + 8; wy < h - 8; wy += 12) {
        if ((wy + i) % 3 !== 0) ctx.fillRect(bx + 5, wy, 4, 5);
        if ((wy + i) % 2 === 0) ctx.fillRect(bx + bw - 10, wy, 4, 5);
      }
    }
  } else if (bg.type === 'matrix') {
    ctx.fillStyle = c3 + '66';
    ctx.font = 'bold 12px monospace';
    for (let x = 6; x < w; x += 18) {
      const off = ((tick * 0.08 + x * 13) % h);
      for (let k = 0; k < 6; k++) {
        ctx.fillText(((x + k) % 2 === 0 ? '1' : '0'), x, (off + k * 18) % h);
      }
    }
  }
}

export function applyShapeClip(ctx, shape, w, h, radiusPct) {
  const cx = w / 2;
  const cy = h / 2;
  // Reserve safe outer margin so thick borders (up to 16px), neon glows, and angles never clip
  const r = Math.min(w, h) * 0.38;
  const rad = (radiusPct / 100) * r;
  ctx.beginPath();
  switch (shape) {
    case 'circle':
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      break;
    case 'rounded':
      ctx.roundRect(cx - r * 1.06, cy - r * 0.88, r * 2.12, r * 1.76, rad);
      break;
    case 'square':
      ctx.roundRect(cx - r, cy - r, r * 2, r * 2, Math.min(rad, 8));
      break;
    case 'pill':
      ctx.roundRect(cx - r * 1.1, cy - r * 0.68, r * 2.2, r * 1.36, r * 0.68);
      break;
    case 'diamond':
      ctx.moveTo(cx, cy - r); ctx.lineTo(cx + r, cy);
      ctx.lineTo(cx, cy + r); ctx.lineTo(cx - r, cy);
      ctx.closePath();
      break;
    case 'hexagon':
    case 'octagon': {
      const sides = shape === 'hexagon' ? 6 : 8;
      for (let i = 0; i < sides; i++) {
        const a = (i * Math.PI * 2) / sides - Math.PI / 2;
        const x = cx + Math.cos(a) * r;
        const y = cy + Math.sin(a) * r;
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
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
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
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
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.closePath();
      break;
    }
    default:
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
  }
}

export function drawFrameBorder(ctx, border, shape, w, h, bw, radiusPct, c1, c2, tick = 0) {
  if (border === 'none' || bw <= 0) return;
  const col1 = c1 || '#a5b4fc';
  const col2 = c2 || '#f72585';
  ctx.save();

  const grad = (stops) => {
    const g = ctx.createLinearGradient(0, 0, w, h);
    stops.forEach(([p, c]) => g.addColorStop(p, c));
    return g;
  };

  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  ctx.lineWidth = bw;
  ctx.strokeStyle = col1;
  ctx.shadowBlur = 0;

  // Painterly / brush / ink / watercolor borders ALWAYS trace the exact active shape perimeter (zero overflow!)
  if (
    border === 'brush' || border === 'brush-soft' || border === 'brush-wide' ||
    border === 'brush-ink' || border === 'ink-wash' || border === 'zen-circle' ||
    border === 'watercolor' || border === 'oil-stroke'
  ) {
    const isInk = border === 'brush-ink' || border === 'ink-wash' || border === 'zen-circle';
    const baseWidth = border === 'brush-wide'
      ? Math.max(8, bw * 1.6)
      : border === 'watercolor'
        ? Math.max(7, bw * 1.45)
        : Math.max(4, bw * 1.25);

    const strokePass = (dx, dy, lw, alpha, dash, stroke) => {
      ctx.save();
      ctx.translate(dx, dy);
      ctx.globalAlpha = alpha;
      applyShapeClip(ctx, shape, w, h, radiusPct);
      ctx.setLineDash(dash);
      ctx.lineWidth = lw;
      ctx.strokeStyle = stroke;
      ctx.stroke();
      ctx.restore();
    };

    const mainStroke = isInk
      ? '#111827'
      : grad([[0, col1], [0.5, border === 'watercolor' ? '#bae6fd' : '#e9d5ff'], [1, col2]]);
    const accentStroke = isInk ? '#334155' : col2;

    ctx.shadowColor = isInk ? '#000' : col1;
    ctx.shadowBlur = border === 'brush-soft' || border === 'watercolor' ? 12 : 4;

    if (border === 'zen-circle') {
      // Elegant enso-style broken brushstroke hugging the exact shape
      const perim = Math.min(w, h) * 2.55;
      strokePass(0, 0, baseWidth, 0.96, [perim * 0.88, perim * 0.14], mainStroke);
      strokePass(1, -1, Math.max(2, baseWidth * 0.45), 0.55, [perim * 0.62, perim * 0.4], accentStroke);
    } else {
      strokePass(0, 0, baseWidth, 0.95, [], mainStroke);
      strokePass(1.5, 1, Math.max(2, baseWidth * 0.45), 0.48, [18, 8], accentStroke);
      strokePass(-1, -1.5, Math.max(1.5, baseWidth * 0.3), 0.38, [10, 12], col1);
    }
    ctx.restore();
    return;
  }

  // Dots, splatter, spray, sakura & star-dust borders ALWAYS follow the exact active shape via round-cap dash passes!
  if (
    border === 'brush-splatter' || border === 'spray-paint' || border === 'star-dust' ||
    border === 'sakura-petal' || border === 'dots-gold' || border === 'dots-neon' ||
    border === 'dots-dual' || border === 'dots-big'
  ) {
    const dotPass = (offset, lw, dash, phase, col) => {
      ctx.save();
      ctx.translate(offset, -offset * 0.6);
      applyShapeClip(ctx, shape, w, h, radiusPct);
      ctx.lineCap = 'round';
      ctx.lineWidth = lw;
      ctx.strokeStyle = col;
      ctx.setLineDash(dash);
      ctx.lineDashOffset = phase;
      ctx.stroke();
      ctx.restore();
    };

    const sz = border === 'dots-big'
      ? Math.max(6, bw * 1.15)
      : border === 'spray-paint'
        ? Math.max(2.5, bw * 0.45)
        : Math.max(4, bw * 0.85);
    const gap = border === 'dots-big' ? sz * 2.2 : border === 'spray-paint' ? sz * 2.4 : sz * 2.0;

    if (border === 'dots-gold') {
      dotPass(0, sz, [0.1, gap], 0, '#ffd200');
      dotPass(0, sz * 0.72, [0.1, gap], gap / 2, '#fff3b0');
    } else if (border === 'dots-neon') {
      ctx.shadowColor = '#00f0ff'; ctx.shadowBlur = 10;
      dotPass(0, sz, [0.1, gap], 0, '#00f0ff');
      ctx.shadowColor = '#ff007f';
      dotPass(0, sz * 0.85, [0.1, gap], gap / 2, '#ff007f');
    } else if (border === 'sakura-petal') {
      dotPass(0, sz, [2, gap], 0, '#f9a8d4');
      dotPass(2, sz * 0.65, [1.5, gap * 1.3], gap / 3, '#fce7f3');
    } else if (border === 'star-dust') {
      ctx.shadowColor = '#fde047'; ctx.shadowBlur = 8;
      dotPass(0, sz * 0.8, [0.1, gap * 1.1], 0, '#fde047');
      dotPass(-1.5, sz * 0.55, [0.1, gap * 0.9], gap / 2, '#ffffff');
    } else if (border === 'spray-paint' || border === 'brush-splatter') {
      dotPass(0, sz, [0.1, gap], 0, col1);
      dotPass(3, sz * 0.7, [0.1, gap * 1.35], gap * 0.4, col2);
      dotPass(-2.5, sz * 0.55, [0.1, gap * 1.6], gap * 0.75, '#ffffffcc');
    } else {
      dotPass(0, sz, [0.1, gap], 0, col1);
      dotPass(0, sz * 0.82, [0.1, gap], gap / 2, col2);
    }
    ctx.restore();
    return;
  }

  applyShapeClip(ctx, shape, w, h, radiusPct);
  const _unusedTick = tick; void _unusedTick;

  if (border === 'dashed' || border === 'film-strip' || border === 'washi-tape' || border === 'crayon') ctx.setLineDash([12, 7]);
  else if (border === 'dotted' || border === 'dots-ring' || border === 'chalk') ctx.setLineDash([3, 7]);
  else if (border === 'ring-split' || border === 'kintsugi' || border === 'radar-sweep') ctx.setLineDash([48, 16]);
  else if (border === 'hud-corner' || border === 'brackets' || border === 'shoji' || border === 'origami') ctx.setLineDash([30, 90]);
  else if (border === 'arcade-pixel' || border === 'circuit-board') ctx.setLineDash([6, 3]);
  else if (border === 'stamp' || border === 'scallop' || border === 'seigaiha') ctx.setLineDash([8, 5]);
  else if (border === 'zigzag' || border === 'wave' || border === 'diamond-chain' || border === 'triangle-trim' || border === 'cross-hatch') ctx.setLineDash([14, 4]);

  switch (border) {
    case 'kintsugi': ctx.strokeStyle = grad([[0, '#ffd200'], [0.5, '#fef08a'], [1, '#b45309']]); ctx.shadowColor = '#ffd200'; ctx.shadowBlur = 10; break;
    case 'torii-red': ctx.strokeStyle = grad([[0, '#dc2626'], [0.5, '#991b1b'], [1, '#ef4444']]); break;
    case 'seigaiha': ctx.strokeStyle = grad([[0, '#1e3a8a'], [0.5, '#3b82f6'], [1, '#e0f2fe']]); break;
    case 'bamboo': ctx.strokeStyle = grad([[0, '#14532d'], [0.5, '#22c55e'], [1, '#bbf7d0']]); break;
    case 'washi-tape': ctx.strokeStyle = '#fde68a'; ctx.lineWidth = Math.max(6, bw * 1.4); break;
    case 'origami': ctx.strokeStyle = grad([[0, '#f8fafc'], [1, '#cbd5e1']]); break;
    case 'shoji': ctx.strokeStyle = '#78350f'; ctx.lineWidth = Math.max(5, bw * 1.3); break;
    case 'chalk': ctx.strokeStyle = '#f8fafc'; ctx.shadowColor = '#fff'; ctx.shadowBlur = 4; break;
    case 'crayon': ctx.strokeStyle = col1; break;
    case 'hex-frame': ctx.strokeStyle = grad([[0, '#00f0ff'], [1, '#39ff14']]); break;
    case 'diamond-chain': ctx.strokeStyle = grad([[0, '#e0f2fe'], [1, '#818cf8']]); break;
    case 'triangle-trim': ctx.strokeStyle = col1; break;
    case 'cross-hatch': ctx.strokeStyle = '#d1d5db'; break;
    case 'circuit-board': ctx.strokeStyle = '#10b981'; ctx.shadowColor = '#10b981'; ctx.shadowBlur = 10; break;
    case 'laser-grid': ctx.strokeStyle = '#ff007f'; ctx.shadowColor = '#ff007f'; ctx.shadowBlur = 14; break;
    case 'radar-sweep': ctx.strokeStyle = '#39ff14'; ctx.shadowColor = '#39ff14'; ctx.shadowBlur = 12; break;
    case 'crt-bezel': ctx.strokeStyle = '#374151'; ctx.lineWidth = Math.max(9, bw * 2); break;
    case 'vhs-frame': ctx.strokeStyle = grad([[0, '#ff0055'], [0.5, '#facc15'], [1, '#06b6d4']]); break;
    case 'cinema-bar': ctx.strokeStyle = '#09090b'; ctx.lineWidth = Math.max(10, bw * 2.2); break;
    case 'magazine': ctx.strokeStyle = '#ffffff'; ctx.lineWidth = Math.max(7, bw * 1.6); break;
    case 'marble-gold': ctx.strokeStyle = grad([[0, '#f8fafc'], [0.4, '#e5e7eb'], [0.6, '#ffd200'], [1, '#94a3b8']]); break;
    case 'wood-carved': ctx.strokeStyle = grad([[0, '#78350f'], [0.5, '#b45309'], [1, '#451a03']]); break;
    case 'crystal-ice': ctx.strokeStyle = grad([[0, '#e0f2fe'], [0.5, '#38bdf8'], [1, '#bae6fd']]); ctx.shadowColor = '#38bdf8'; ctx.shadowBlur = 14; break;
    case 'flame-ring': ctx.strokeStyle = grad([[0, '#fef08a'], [0.5, '#f97316'], [1, '#b91c1c']]); ctx.shadowColor = '#f97316'; ctx.shadowBlur = 16; break;
    case 'ribbon-duo': ctx.strokeStyle = grad([[0, col1], [1, col2]]); break;
    case 'aurora-pulse': ctx.strokeStyle = grad([[0, '#39ff14'], [0.5, '#00f0ff'], [1, '#a855f7']]); ctx.shadowColor = '#00f0ff'; ctx.shadowBlur = 16; break;
    case 'neon-cyan': ctx.strokeStyle = '#00f0ff'; ctx.shadowColor = '#00f0ff'; ctx.shadowBlur = 16; break;
    case 'neon-magenta': ctx.strokeStyle = '#ff007f'; ctx.shadowColor = '#ff007f'; ctx.shadowBlur = 16; break;
    case 'neon-gold': ctx.strokeStyle = '#ffd200'; ctx.shadowColor = '#ffd200'; ctx.shadowBlur = 16; break;
    case 'neon-green': ctx.strokeStyle = '#39ff14'; ctx.shadowColor = '#39ff14'; ctx.shadowBlur = 16; break;
    case 'neon-purple': ctx.strokeStyle = '#9d4edd'; ctx.shadowColor = '#9d4edd'; ctx.shadowBlur = 16; break;
    case 'neon-red': ctx.strokeStyle = '#ff2a2a'; ctx.shadowColor = '#ff2a2a'; ctx.shadowBlur = 16; break;
    case 'neon-blue': ctx.strokeStyle = '#3b82f6'; ctx.shadowColor = '#3b82f6'; ctx.shadowBlur = 16; break;
    case 'neon-orange': ctx.strokeStyle = '#fb923c'; ctx.shadowColor = '#fb923c'; ctx.shadowBlur = 16; break;
    case 'gradient-sunset': ctx.strokeStyle = grad([[0, '#f72585'], [0.5, '#7209b7'], [1, '#ffd200']]); break;
    case 'gradient-cyber': ctx.strokeStyle = grad([[0, '#00f0ff'], [1, '#ff007f']]); break;
    case 'gradient-aurora': ctx.strokeStyle = grad([[0, '#39ff14'], [0.5, '#00f0ff'], [1, '#7b2cbf']]); break;
    case 'gradient-fire': ctx.strokeStyle = grad([[0, '#faa307'], [0.5, '#dc2f02'], [1, '#6a040f']]); break;
    case 'gradient-ice': ctx.strokeStyle = grad([[0, '#caf0f8'], [1, '#0077b6']]); break;
    case 'gradient-gold': ctx.strokeStyle = grad([[0, '#fff3b0'], [0.5, '#ffd200'], [1, '#b8860b']]); break;
    case 'gradient-rainbow': ctx.strokeStyle = grad([[0, '#ff0000'], [0.25, '#ffd200'], [0.5, '#39ff14'], [0.75, '#00f0ff'], [1, '#ff007f']]); break;
    case 'gradient-ocean': ctx.strokeStyle = grad([[0, '#03045e'], [0.5, '#0077b6'], [1, '#90e0ef']]); break;
    case 'gradient-forest': ctx.strokeStyle = grad([[0, '#081c15'], [0.5, '#2d6a4f'], [1, '#95d5b2']]); break;
    case 'gradient-berry': ctx.strokeStyle = grad([[0, '#590d22'], [0.5, '#ff4d6d'], [1, '#ffb3c1']]); break;
    case 'chrome': ctx.strokeStyle = grad([[0, '#fff'], [0.5, '#94a3b8'], [1, '#1e293b']]); break;
    case 'copper': ctx.strokeStyle = grad([[0, '#fed7aa'], [0.5, '#b45309'], [1, '#451a03']]); break;
    case 'rose-gold': ctx.strokeStyle = grad([[0, '#fce7f3'], [0.5, '#e879f9'], [1, '#be185d']]); break;
    case 'hologram': ctx.strokeStyle = grad([[0, '#a5f3fc'], [0.5, '#f0abfc'], [1, '#fde68a']]); ctx.shadowColor = '#a5f3fc'; ctx.shadowBlur = 10; break;
    case 'polaroid': ctx.strokeStyle = '#f8fafc'; ctx.lineWidth = Math.max(8, bw * 1.8); break;
    case 'comic': ctx.strokeStyle = '#000'; ctx.lineWidth = bw + 2; break;
    case 'glass': ctx.strokeStyle = 'rgba(255,255,255,0.65)'; break;
    case 'shadow-lift': ctx.strokeStyle = col1; ctx.shadowColor = '#000'; ctx.shadowBlur = 18; break;
    case 'inner-glow': ctx.strokeStyle = col1; ctx.shadowColor = col1; ctx.shadowBlur = 12; break;
    case 'bevel': ctx.strokeStyle = grad([[0, '#fff'], [1, '#333']]); break;
    case 'vintage-frame': ctx.strokeStyle = '#d4a373'; break;
    case 'reticle': ctx.strokeStyle = '#39ff14'; break;
    case 'brackets': ctx.strokeStyle = col1; break;
    case 'hud-corner': ctx.strokeStyle = '#ffd200'; break;
    case 'glitch-rgb':
      ctx.strokeStyle = '#ff0055'; ctx.stroke();
      ctx.translate(2, 0); ctx.strokeStyle = '#00f0ff'; ctx.stroke();
      ctx.restore(); return;
    default: ctx.strokeStyle = grad([[0, col1], [1, col2]]);
  }
  ctx.stroke();

  if (border === 'double' || border === 'triple') {
    ctx.setLineDash([]);
    ctx.lineWidth = Math.max(1, bw * 0.4);
    ctx.strokeStyle = '#0d0a1a';
    ctx.stroke();
    if (border === 'triple') {
      ctx.lineWidth = Math.max(1, bw * 0.2);
      ctx.strokeStyle = col2;
      ctx.stroke();
    }
  }
  ctx.restore();
}
