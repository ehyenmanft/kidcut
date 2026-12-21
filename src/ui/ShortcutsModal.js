/**
 * KIDCUT KEYBOARD SHORTCUTS MODAL
 * Opened via the header `?` button or pressing `?` outside form fields.
 * Also lets `Escape` close any visible modal overlay.
 */

export function setupShortcutsModal() {
  const modal = document.getElementById('shortcuts-modal');
  const openBtn = document.getElementById('btn-shortcuts-modal');
  const closeBtn = document.getElementById('btn-close-shortcuts');
  const cancelBtn = document.getElementById('btn-cancel-shortcuts');
  if (!modal) return { open: () => {}, close: () => {} };

  const open = () => modal.classList.remove('hidden');
  const close = () => modal.classList.add('hidden');

  if (openBtn) openBtn.addEventListener('click', open);
  if (closeBtn) closeBtn.addEventListener('click', close);
  if (cancelBtn) cancelBtn.addEventListener('click', close);

  window.addEventListener('keydown', (e) => {
    const tag = (e.target && e.target.tagName) || '';
    const isTyping = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';

    if (e.key === 'Escape') {
      document.querySelectorAll('.modal-overlay:not(.hidden)').forEach(m => {
        m.classList.add('hidden');
      });
      return;
    }

    if (!isTyping && e.key === '?') {
      e.preventDefault();
      if (modal.classList.contains('hidden')) open();
      else close();
    }
  });

  return { open, close };
}
