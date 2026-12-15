import { useEffect, useState } from 'react';
import { htmlDokument } from '../runners/htmlRunner';

/** Live-Vorschau einer HTML-Seite. Skripte sind gesperrt; Links tun in der Vorschau nichts. */
export function Vorschau({ code, testid }: { code: string; testid?: string }) {
  const [angezeigt, setAngezeigt] = useState(code);
  useEffect(() => {
    const t = setTimeout(() => setAngezeigt(code), 300);
    return () => clearTimeout(t);
  }, [code]);

  return (
    <iframe
      className="vorschau"
      title="Vorschau deiner Seite"
      data-testid={testid}
      sandbox="allow-same-origin"
      srcDoc={htmlDokument(angezeigt)}
      onLoad={(e) => {
        e.currentTarget.contentDocument?.addEventListener('click', (ev) => {
          if ((ev.target as Element | null)?.closest('a')) ev.preventDefault();
        });
      }}
    />
  );
}
