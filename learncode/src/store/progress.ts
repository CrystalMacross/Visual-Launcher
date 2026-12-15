import { useSyncExternalStore } from 'react';

interface Zustand {
  /** Lektions-ID → Zeitpunkt, an dem die Aufgabe gelöst wurde. */
  erledigt: Record<string, number>;
}

const KEY_FORTSCHRITT = 'learncode.fortschritt.v1';
const KEY_ENTWUERFE = 'learncode.entwuerfe.v1';

function lese<T>(key: string, leer: T): T {
  try {
    const roh = localStorage.getItem(key);
    return roh ? ({ ...leer, ...JSON.parse(roh) } as T) : leer;
  } catch {
    return leer;
  }
}

function schreibe(key: string, wert: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(wert));
  } catch {
    /* z. B. privater Modus – der Fortschritt gilt dann nur bis zum Neuladen */
  }
}

let zustand: Zustand = lese<Zustand>(KEY_FORTSCHRITT, { erledigt: {} });
const hoerer = new Set<() => void>();

function setze(neu: Zustand) {
  zustand = neu;
  schreibe(KEY_FORTSCHRITT, zustand);
  hoerer.forEach((f) => f());
}

export function useFortschritt(): Zustand {
  return useSyncExternalStore(
    (cb) => {
      hoerer.add(cb);
      return () => hoerer.delete(cb);
    },
    () => zustand,
  );
}

export function markiereErledigt(id: string) {
  if (zustand.erledigt[id]) return;
  setze({ erledigt: { ...zustand.erledigt, [id]: Date.now() } });
}

export function setzeFortschrittZurueck() {
  setze({ erledigt: {} });
  schreibe(KEY_ENTWUERFE, {});
}

/* Entwürfe (der Code, an dem man gerade arbeitet) werden extra gespeichert und lösen kein Neurendern aus. */
export function ladeEntwurf(id: string): string | null {
  return lese<Record<string, string>>(KEY_ENTWUERFE, {})[id] ?? null;
}

export function speichereEntwurf(id: string, code: string | null) {
  const alle = lese<Record<string, string>>(KEY_ENTWUERFE, {});
  if (code === null) delete alle[id];
  else alle[id] = code;
  schreibe(KEY_ENTWUERFE, alle);
}
