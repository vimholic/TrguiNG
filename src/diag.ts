// Startup timing log for the Korean test build, see src-tauri/src/diag.rs
const { TAURI, invoke } = await import(/* webpackChunkName: "taurishim" */"taurishim");

let count = 0;

export function diag(message: string, important = false) {
    if (!TAURI) return;
    count += 1;
    if (count > 80 && !important) return;
    const line = `[ui ${Math.round(performance.now())}ms] ${message}`;
    void Promise.resolve(invoke("diag_log", { line })).catch(() => { });
}
