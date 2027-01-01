import type { SheetKind } from "../types";
import { createStore } from "../utils/createStore";

export const pickerStore = createStore<{ kind: SheetKind | null }>({ kind: null });

export function openPicker(kind: SheetKind): void {
  pickerStore.set({ kind });
}

export function closePicker(): void {
  pickerStore.set({ kind: null });
}
