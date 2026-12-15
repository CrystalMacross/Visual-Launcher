import { assetUrl } from './assets';

/** Macht aus den Zeilen des Lernenden ein vollständiges HTML-Dokument für die Vorschau. */
export function htmlDokument(code: string): string {
  if (/<html[\s>]/i.test(code)) return code;
  return (
    `<!doctype html><html lang="de"><head><meta charset="utf-8">` +
    `<meta name="viewport" content="width=device-width,initial-scale=1">` +
    `<base href="${assetUrl('')}">` +
    `<style>body{font-family:system-ui,-apple-system,"Segoe UI",sans-serif;margin:14px;line-height:1.5}</style>` +
    `</head><body>${code}</body></html>`
  );
}

/** Rendert den Code in einem unsichtbaren iframe und gibt das Dokument an `fn` weiter (zum Prüfen). */
export async function mitHtmlDokument<T>(code: string, fn: (doc: Document) => T | Promise<T>): Promise<T> {
  const iframe = document.createElement('iframe');
  // Ohne allow-scripts: Skripte des Lernenden laufen nicht; allow-same-origin erlaubt uns das Auslesen.
  iframe.setAttribute('sandbox', 'allow-same-origin');
  iframe.setAttribute('aria-hidden', 'true');
  iframe.style.cssText = 'position:fixed;left:-10000px;top:0;width:800px;height:600px;border:0;opacity:0;pointer-events:none';
  document.body.appendChild(iframe);
  try {
    await new Promise<void>((resolve) => {
      const t = setTimeout(resolve, 3000);
      iframe.onload = () => {
        clearTimeout(t);
        resolve();
      };
      iframe.srcdoc = htmlDokument(code);
    });
    const doc = iframe.contentDocument;
    if (!doc) throw new Error('Die HTML-Vorschau ist nicht verfügbar.');
    return await fn(doc);
  } finally {
    iframe.remove();
  }
}
