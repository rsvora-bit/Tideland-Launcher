import { useEffect } from 'react';

interface ConfirmModalProps {
  open: boolean;
  title: string;
  description: string;
  confirmLabel?: string;
  danger?: boolean;
  busy?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmModal({
  open,
  title,
  description,
  confirmLabel = 'Potvrdit',
  danger = false,
  busy = false,
  onConfirm,
  onCancel,
}: ConfirmModalProps) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !busy) {
        onCancel();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, busy, onCancel]);

  if (!open) return null;

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-modal-title"
      onClick={() => {
        if (!busy) onCancel();
      }}
    >
      <div className="modal-panel" onClick={(e) => e.stopPropagation()}>
        <h2 id="confirm-modal-title" className="modal-title">
          {title}
        </h2>
        <p className="modal-text">{description}</p>
        <div className="modal-actions">
          <button type="button" className="btn" disabled={busy} onClick={onCancel}>
            Zrušit
          </button>
          <button
            type="button"
            className={`btn ${danger ? 'btn-danger' : 'btn-sea'}`}
            disabled={busy}
            onClick={onConfirm}
          >
            {busy ? 'Provádím…' : confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
