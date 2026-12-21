/**
 * KIDCUT PROJECT AUTOSAVE & RESTORE
 * Persists lightweight timeline project snapshots (tracks metadata, ratio, theme)
 * to localStorage and offers a non-blocking restore bar when a previous session exists.
 */

import { showToast } from './Toast.js';

const STORAGE_KEY = 'kidcut_autosave_v1';

export function setupAutoSave(timelineEngine) {
  let saveTimer = null;

  const serialize = () => {
    const tracks = (timelineEngine.tracks || []).map(t => ({
      id: t.id,
      type: t.type,
      name: t.name,
      muted: !!t.muted,
      hidden: !!t.hidden,
      clips: (t.clips || []).map(c => ({
        id: c.id,
        name: c.name,
        type: c.type,
        start: c.start,
        duration: c.duration,
        color: c.color,
        text: c.text,
        textColor: c.textColor,
        strokeColor: c.strokeColor,
        fontSize: c.fontSize,
        emoji: c.emoji,
        filter: c.filter,
        filterIntensity: c.filterIntensity,
        scale: c.scale,
        x: c.x,
        y: c.y,
        opacity: c.opacity,
        speed: c.speed,
        volume: c.volume,
        eq: c.eq ? [...c.eq] : undefined
      }))
    }));
    return {
      version: 1,
      savedAt: new Date().toISOString(),
      currentTime: timelineEngine.currentTime || 0,
      tracks
    };
  };

  const getLastSaved = () => {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      return raw ? JSON.parse(raw) : null;
    } catch (_) {
      return null;
    }
  };

  const restoreSnapshot = (snap) => {
    if (!snap || !Array.isArray(snap.tracks) || !snap.tracks.length) return false;
    timelineEngine.tracks = snap.tracks.map(t => ({
      ...t,
      clips: (t.clips || []).map(c => ({ ...c }))
    }));
    timelineEngine.selectedClipId = null;
    timelineEngine.notify('trackschange');
    timelineEngine.seek(snap.currentTime || 0);
    showToast('Sesión anterior restaurada', 'ok');
    return true;
  };

  const showRestoreBanner = (snap) => {
    if (!snap || !Array.isArray(snap.tracks)) return;
    const totalClips = snap.tracks.reduce((acc, t) => acc + (t.clips ? t.clips.length : 0), 0);
    if (totalClips === 0) return;

    const existing = document.getElementById('kidcut-restore-banner');
    if (existing) existing.remove();

    const banner = document.createElement('div');
    banner.id = 'kidcut-restore-banner';
    banner.className = 'restore-banner';
    const when = snap.savedAt ? new Date(snap.savedAt).toLocaleString() : 'sesión previa';
    banner.innerHTML = `
      <span>💾 Sesión guardada (${totalClips} clips · ${when})</span>
      <button type="button" class="pixel-btn arcade-gold btn-sm" id="btn-restore-session">RESTAURAR</button>
      <button type="button" class="pixel-btn btn-secondary btn-sm" id="btn-dismiss-restore">DESCARTAR</button>
    `;
    document.body.appendChild(banner);

    banner.querySelector('#btn-restore-session').addEventListener('click', () => {
      restoreSnapshot(snap);
      banner.remove();
    });
    banner.querySelector('#btn-dismiss-restore').addEventListener('click', () => {
      try {
        localStorage.removeItem(STORAGE_KEY);
      } catch (_) {}
      banner.remove();
      showToast('Sesión descartada', 'info');
    });
  };

  const persist = () => {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(serialize()));
    } catch (_) {
      // Ignore quota errors gracefully
    }
  };

  const scheduleSave = () => {
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(persist, 800);
  };

  // Offer restore if a previous snapshot already exists BEFORE we start overwriting it
  const previous = getLastSaved();
  if (previous) {
    setTimeout(() => showRestoreBanner(previous), 600);
  }

  timelineEngine.subscribe((event) => {
    if (event === 'trackschange' || event === 'clipupdate' || event === 'ratiochange') {
      scheduleSave();
    }
  });

  window.addEventListener('beforeunload', persist);

  return {
    saveNow: persist,
    getLastSaved,
    restoreSnapshot
  };
}
