import { useEffect, useState } from "preact/hooks";
import { useStore } from "../hooks/useStore";
import { closeModal, modalStore } from "../store/modal";

export function Modal() {
  const modal = useStore(modalStore);
  const [remaining, setRemaining] = useState(0);

  useEffect(() => {
    if (!modal.open || !modal.countdown) {
      setRemaining(0);
      return;
    }
    setRemaining(modal.countdown);
    const id = window.setInterval(() => {
      setRemaining((value) => {
        if (value <= 1) {
          window.clearInterval(id);
          return 0;
        }
        return value - 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [modal.open, modal.countdown, modal.title, modal.body]);

  const confirm = modal.confirm;
  const locked = remaining > 0;

  const onConfirm = () => {
    if (locked || !confirm) return;
    const action = confirm.onClick;
    closeModal();
    action();
  };

  return (
    <div
      class={"modal-bg" + (modal.open ? " open" : "")}
      id="modalBg"
      onClick={(e) => {
        if (e.target === e.currentTarget) closeModal();
      }}
    >
      <div class="modal">
        <h3 id="modalTitle">{modal.title}</h3>
        <p id="modalBody">{modal.body}</p>
        {confirm ? (
          <div class="modal-actions">
            <button type="button" class="btn ghost" id="modalCancel" onClick={closeModal}>
              Cancel
            </button>
            <button
              type="button"
              class="btn primary"
              id="modalConfirm"
              disabled={locked}
              onClick={onConfirm}
            >
              {confirm.label}{locked ? ` (${remaining}s)` : ""}
            </button>
          </div>
        ) : (
          <button type="button" class="btn primary" id="modalClose" onClick={closeModal}>
            Close
          </button>
        )}
      </div>
    </div>
  );
}
