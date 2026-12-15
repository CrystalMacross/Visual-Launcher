/** Setzt Codezeilen zu einem Text zusammen – bequemer als Template-Strings, wenn der Code selbst Backticks oder ${…} enthält. */
export const L = (...zeilen: string[]): string => zeilen.join('\n');
