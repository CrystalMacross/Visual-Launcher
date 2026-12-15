import { useEffect, useRef } from 'react';
import { EditorState, RangeSetBuilder, StateEffect, StateField } from '@codemirror/state';
import { Decoration, EditorView, lineNumbers, type DecorationSet } from '@codemirror/view';
import type { Sprache } from '../types';
import { grundErweiterungen, sprachErweiterung } from './cm';

export interface Marke {
  n: number;
  von: number;
  bis: number;
}

interface Props {
  sprache: Sprache;
  code: string;
  marken?: Marke[];
  aktiv?: number | null;
  onWaehle?: (n: number) => void;
  testid?: string;
}

const setzeMarken = StateEffect.define<{ marken: Marke[]; aktiv: number | null }>();

/** Zeilen-Dekorationen: jede Erklärung bekommt einen farbigen Balken und am Anfang eine Nummer. */
const markenFeld = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(deko, tr) {
    for (const e of tr.effects) {
      if (!e.is(setzeMarken)) continue;
      const { marken, aktiv } = e.value;
      const proZeile = new Map<number, { n: number; start: boolean }>();
      for (const m of marken) for (let z = m.von; z <= m.bis; z++) proZeile.set(z, { n: m.n, start: z === m.von });
      const b = new RangeSetBuilder<Decoration>();
      for (let z = 1; z <= tr.state.doc.lines; z++) {
        const info = proZeile.get(z);
        if (!info) continue;
        const klassen = ['cm-expl', info.n === aktiv ? 'cm-expl-aktiv' : '', info.start ? 'cm-expl-start' : ''].filter(Boolean).join(' ');
        b.add(tr.state.doc.line(z).from, tr.state.doc.line(z).from, Decoration.line({ class: klassen, attributes: info.start ? { 'data-n': String(info.n) } : {} }));
      }
      return b.finish();
    }
    return deko;
  },
  provide: (f) => EditorView.decorations.from(f),
});

/** Schreibgeschützte Code-Anzeige mit anklickbaren Erklärungs-Markierungen. */
export function CodeView({ sprache, code, marken = [], aktiv = null, onWaehle, testid }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const markenRef = useRef(marken);
  const onWaehleRef = useRef(onWaehle);
  markenRef.current = marken;
  onWaehleRef.current = onWaehle;

  useEffect(() => {
    const v = new EditorView({
      parent: host.current!,
      state: EditorState.create({
        doc: code,
        extensions: [
          lineNumbers(),
          markenFeld,
          sprachErweiterung(sprache),
          ...grundErweiterungen,
          EditorState.readOnly.of(true),
          EditorView.editable.of(false),
        ],
      }),
    });
    view.current = v;
    const klick = (e: MouseEvent) => {
      const pos = v.posAtCoords({ x: e.clientX, y: e.clientY });
      if (pos == null) return;
      const zeile = v.state.doc.lineAt(pos).number;
      const treffer = markenRef.current.find((m) => zeile >= m.von && zeile <= m.bis);
      if (treffer) onWaehleRef.current?.(treffer.n);
    };
    v.dom.addEventListener('click', klick);
    return () => {
      v.dom.removeEventListener('click', klick);
      v.destroy();
      view.current = null;
    };
  }, [code, sprache]);

  useEffect(() => {
    view.current?.dispatch({ effects: setzeMarken.of({ marken, aktiv }) });
  }, [marken, aktiv, code, sprache]);

  return <div className="codeview" ref={host} data-testid={testid} />;
}
