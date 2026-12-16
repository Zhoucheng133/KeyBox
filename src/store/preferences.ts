export function stored(key: string): unknown {
  try { return JSON.parse(localStorage.getItem('keybox.' + key) ?? 'null'); }
  catch { return null; }
}

export function persist(key: string, value: unknown) {
  try { localStorage.setItem('keybox.' + key, JSON.stringify(value)); }
  catch { /* The current session still works when local storage is unavailable. */ }
}
