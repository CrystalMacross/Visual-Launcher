// The bridge to the Rust side. In a plain browser (design preview) a mock answers instead.

const TAURI = window.__TAURI__;
export const inTauri = !!(TAURI && TAURI.core);
let mockModule = null;

async function mock() {
  mockModule = mockModule || (await import('./mock.js'));
  return mockModule;
}

function normalize(error) {
  if (error && typeof error === 'object' && 'code' in error) return error;
  return { code: 'internal', message: String(error && error.message ? error.message : error) };
}

export async function call(command, args = {}) {
  try {
    if (!inTauri) return await (await mock()).call(command, args);
    return await TAURI.core.invoke(command, args);
  } catch (error) {
    throw normalize(error);
  }
}

/** Listens to an event from the Rust side; returns a function that stops listening. */
export function on(event, handler) {
  if (!inTauri) {
    let off = () => {};
    mock().then((m) => { off = m.on(event, handler); });
    return () => off();
  }
  const unlisten = TAURI.event.listen(event, (e) => handler(e.payload));
  return () => unlisten.then((fn) => fn());
}

export const appWindow = {
  minimize: () => inTauri && TAURI.window.getCurrentWindow().minimize(),
  toggleMaximize: () => inTauri && TAURI.window.getCurrentWindow().toggleMaximize(),
  close: () => inTauri && TAURI.window.getCurrentWindow().close(),
};
