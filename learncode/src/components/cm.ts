import { python } from '@codemirror/lang-python';
import { javascript } from '@codemirror/lang-javascript';
import { html } from '@codemirror/lang-html';
import { rust } from '@codemirror/lang-rust';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { tags as t } from '@lezer/highlight';
import { EditorView } from '@codemirror/view';
import type { Extension } from '@codemirror/state';
import type { Sprache } from '../types';

export function sprachErweiterung(sprache: Sprache): Extension {
  switch (sprache) {
    case 'python':
      return python();
    case 'javascript':
      return javascript();
    case 'html':
      return html();
    case 'rust':
      return rust();
  }
}

export function einrueckung(sprache: Sprache): string {
  return sprache === 'javascript' || sprache === 'html' ? '  ' : '    ';
}

/* Alle Farben kommen aus CSS-Variablen (styles.css) – so funktionieren Hell- und Dunkelmodus ohne Neuaufbau. */
const farben = HighlightStyle.define([
  { tag: [t.keyword, t.controlKeyword, t.definitionKeyword, t.moduleKeyword, t.operatorKeyword, t.self], color: 'var(--syn-keyword)' },
  { tag: [t.string, t.special(t.string), t.regexp, t.character, t.attributeValue], color: 'var(--syn-string)' },
  { tag: [t.number, t.bool, t.null, t.atom, t.integer, t.float], color: 'var(--syn-number)' },
  { tag: [t.comment, t.lineComment, t.blockComment], color: 'var(--syn-comment)', fontStyle: 'italic' },
  { tag: [t.function(t.variableName), t.function(t.propertyName), t.macroName], color: 'var(--syn-function)' },
  { tag: [t.typeName, t.className, t.namespace, t.tagName], color: 'var(--syn-type)' },
  { tag: [t.propertyName, t.attributeName], color: 'var(--syn-prop)' },
  { tag: [t.operator, t.punctuation, t.bracket, t.angleBracket], color: 'var(--syn-punct)' },
  { tag: t.invalid, color: 'var(--bad)' },
]);

const theme = EditorView.theme({
  '&': { backgroundColor: 'var(--code-bg)', color: 'var(--code-fg)', fontSize: '14.5px' },
  '&.cm-focused': { outline: '2px solid var(--primary)', outlineOffset: '-2px' },
  '.cm-scroller': { fontFamily: 'var(--mono)', lineHeight: '1.65', overflow: 'auto' },
  '.cm-content': { padding: '10px 0', caretColor: 'var(--code-fg)' },
  '.cm-line': { padding: '0 12px 0 6px' },
  '.cm-gutters': { backgroundColor: 'var(--code-bg)', color: 'var(--code-gutter)', border: 'none' },
  '.cm-activeLine': { backgroundColor: 'var(--code-line)' },
  '.cm-activeLineGutter': { backgroundColor: 'transparent', color: 'var(--code-fg)' },
  '.cm-cursor': { borderLeftColor: 'var(--code-fg)' },
  '.cm-selectionBackground': { backgroundColor: 'var(--code-sel) !important' },
  '&.cm-focused .cm-selectionBackground': { backgroundColor: 'var(--code-sel) !important' },
  '.cm-matchingBracket': { backgroundColor: 'var(--code-sel)', outline: 'none' },
});

export const grundErweiterungen: Extension[] = [syntaxHighlighting(farben), theme, EditorView.lineWrapping];
