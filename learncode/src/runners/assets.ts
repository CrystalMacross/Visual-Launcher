/** Absolute URL einer Datei aus public/ – funktioniert auch, wenn die App in einem Unterordner liegt. */
export function assetUrl(name: string): string {
  return new URL(`${import.meta.env.BASE_URL}${name}`, document.baseURI).href;
}
