import { useEffect, useSyncExternalStore } from 'react';

/** Sehr kleiner Hash-Router (#/kurs/python/py-ausgabe) – funktioniert ohne Server-Konfiguration, auch auf GitHub Pages. */
export function useRoute(): string[] {
  const hash = useSyncExternalStore(
    (cb) => {
      window.addEventListener('hashchange', cb);
      return () => window.removeEventListener('hashchange', cb);
    },
    () => window.location.hash,
    () => '',
  );
  return hash
    .replace(/^#\/?/, '')
    .split('/')
    .filter(Boolean)
    .map(decodeURIComponent);
}

/** Springt bei jedem Seitenwechsel nach oben. */
export function useScrollNachOben(key: string) {
  useEffect(() => {
    window.scrollTo(0, 0);
  }, [key]);
}

export const pfad = {
  start: () => '#/',
  kurs: (kurs: string) => `#/kurs/${kurs}`,
  lektion: (kurs: string, lektion: string) => `#/kurs/${kurs}/${lektion}`,
};
