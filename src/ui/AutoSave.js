/**
 * KIDCUT PROJECT AUTOSAVE
 * Persists lightweight timeline project snapshots (tracks metadata, ratio, theme)
 * to localStorage so edits survive refreshes or accidental closes.
 */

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

  timelineEngine.subscribe((event) => {
    if (event === 'trackschange' || event === 'clipupdate' || event === 'ratiochange') {
      scheduleSave();
    }
  });

  window.addEventListener('beforeunload', persist);

  return {
    saveNow: persist,
    getLastSaved: () => {
      try {
        const raw = localStorage.getItem(STORAGE_KEY);
        return raw ? JSON.parse(raw) : null;
      } catch (_) {
        return null;
      }
    }
  };
}
