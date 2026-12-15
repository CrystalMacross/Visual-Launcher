import { useEffect, useRef } from 'react';
import { EditorState } from '@codemirror/state';
import { EditorView, drawSelection, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumbers } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { bracketMatching, indentOnInput, indentUnit } from '@codemirror/language';
import { closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
import type { Sprache } from '../types';
import { einrueckung, grundErweiterungen, sprachErweiterung } from './cm';

interface Props {
  sprache: Sprache;
  value: string;
  onChange: (code: string) => void;
  /** Wird bei Strg/Cmd + Enter aufgerufen. */
  onRun?: () => void;
}

/** Bearbeitbarer Code-Editor (CodeMirror 6) mit Syntax-Hervorhebung. */
export function CodeEditor({ sprache, value, onChange, onRun }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const onChangeRef = useRef(onChange);
  const onRunRef = useRef(onRun);
  onChangeRef.current = onChange;
  onRunRef.current = onRun;

  useEffect(() => {
    const v = new EditorView({
      parent: host.current!,
      state: EditorState.create({
        doc: value,
        extensions: [
          lineNumbers(),
          highlightActiveLineGutter(),
          highlightActiveLine(),
          history(),
          drawSelection(),
          indentOnInput(),
          bracketMatching(),
          closeBrackets(),
          indentUnit.of(einrueckung(sprache)),
          keymap.of([
            {
              key: 'Mod-Enter',
              run: () => {
                onRunRef.current?.();
                return true;
              },
            },
            ...closeBracketsKeymap,
            ...defaultKeymap,
            ...historyKeymap,
            indentWithTab,
          ]),
          sprachErweiterung(sprache),
          ...grundErweiterungen,
          EditorView.contentAttributes.of({ 'aria-label': 'Code-Editor', autocapitalize: 'off', autocorrect: 'off', spellcheck: 'false' }),
          EditorView.updateListener.of((u) => {
            if (u.docChanged) onChangeRef.current(u.state.doc.toString());
          }),
        ],
      }),
    });
    view.current = v;
    return () => {
      v.destroy();
      view.current = null;
    };
    // value wird bewusst nur beim Erzeugen gelesen; spätere Änderungen von außen übernimmt der nächste Effekt.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sprache]);

  useEffect(() => {
    const v = view.current;
    if (!v) return;
    const aktuell = v.state.doc.toString();
    if (aktuell !== value) v.dispatch({ changes: { from: 0, to: aktuell.length, insert: value } });
  }, [value]);

  return <div className="editor" ref={host} data-testid="editor" />;
}
