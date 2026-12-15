import { Fragment } from 'react';

/** Zeigt Text mit `code` und **fett** an (mehr Formatierung brauchen die Lektionen nicht). */
export function Rich({ text }: { text: string }) {
  const teile = text.split(/(`[^`]+`|\*\*[^*]+\*\*)/g);
  return (
    <>
      {teile.map((t, i) =>
        t.startsWith('`') && t.endsWith('`') && t.length > 2 ? (
          <code key={i}>{t.slice(1, -1)}</code>
        ) : t.startsWith('**') && t.endsWith('**') && t.length > 4 ? (
          <strong key={i}>{t.slice(2, -2)}</strong>
        ) : (
          <Fragment key={i}>{t}</Fragment>
        ),
      )}
    </>
  );
}
