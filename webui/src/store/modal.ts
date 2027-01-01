import { t } from "../i18n";
import { createStore } from "../utils/createStore";

export interface ModalAction {
  label: string;
  onClick: () => void;
}

export interface ModalOptions {
  confirm?: ModalAction;
  cancelLabel?: string;
  countdown?: number;
}

interface ModalState {
  open: boolean;
  title: string;
  body: string;
  confirm: ModalAction | null;
  cancelLabel: string;
  countdown: number;
  readyAt: number;
}

export const modalStore = createStore<ModalState>({
  open: false,
  title: "Title",
  body: "Body",
  confirm: null,
  cancelLabel: "",
  countdown: 0,
  readyAt: 0,
});

export function openModal(title: string, body: string, options?: ModalOptions): void {
  const countdown = options?.countdown ?? 0;
  modalStore.set({
    open: true,
    title,
    body,
    confirm: options?.confirm ?? null,
    cancelLabel: options?.cancelLabel ?? t("modal.cancel"),
    countdown,
    readyAt: countdown > 0 ? Date.now() + countdown * 1000 : 0,
  });
}

export function closeModal(): void {
  modalStore.set({ open: false, confirm: null, cancelLabel: "", countdown: 0, readyAt: 0 });
}
