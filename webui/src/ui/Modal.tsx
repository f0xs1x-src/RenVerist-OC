import { useEffect, useState } from "preact/hooks";
import { useStore } from "../hooks/useStore";
import { useI18n } from "../i18n";
import { closeModal, modalStore } from "../store/modal";

export function Modal() {
  const t = useI18n();
  const modal = useStore(modalStore);
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    if (!modal.open || !modal.confirm || !modal.readyAt) return;
    setNow(Date.now());
    const id = window.setInterval(() => setNow(Date.now()), 250);
    return () => window.clearInterval(id);
  }, [modal.open, modal.confirm, modal.readyAt]);

  const confirm = modal.confirm;
  const locked = Boolean(confirm && modal.readyAt && now < modal.readyAt);
  const remaining = modal.readyAt ? Math.max(0, Math.ceil((modal.readyAt - now) / 1000)) : 0;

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
              {modal.cancelLabel || t("modal.cancel")}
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
            {t("modal.close")}
          </button>
        )}
      </div>
    </div>
  );
}
