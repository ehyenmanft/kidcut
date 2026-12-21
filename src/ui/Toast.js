/**
 * KIDCUT RETRO TOAST NOTIFICATIONS
 * Lightweight non-blocking feedback replacing alert() dialogs.
 */

let container = null;

function ensureContainer() {
  if (container && document.body.contains(container)) return container;
  container = document.createElement('div');
  container.id = 'kidcut-toast-container';
  container.className = 'toast-container';
  document.body.appendChild(container);
  return container;
}

export function showToast(message, type = 'info', durationMs = 3200) {
  const host = ensureContainer();
  const el = document.createElement('div');
  el.className = `kidcut-toast toast-${type}`;
  el.textContent = message;
  host.appendChild(el);

  requestAnimationFrame(() => el.classList.add('show'));

  setTimeout(() => {
    el.classList.remove('show');
    setTimeout(() => el.remove(), 220);
  }, durationMs);
}
