import { hasKsuExec, runShell } from "./bridge";

export async function openExternal(url: string): Promise<boolean> {
  if (!/^https?:\/\//i.test(url)) return false;
  if (hasKsuExec()) {
    const quoted = "'" + url.replace(/'/g, "'\\''") + "'";
    const result = await runShell(
      `am start -a android.intent.action.VIEW -d ${quoted} >/dev/null 2>&1`,
      5000
    );
    if (result.e === 0) return true;
  }
  try {
    const opened = window.open(url, "_blank", "noopener,noreferrer");
    if (opened) return true;
  } catch {
  }
  try {
    window.location.href = url;
    return true;
  } catch {
    return false;
  }
}
