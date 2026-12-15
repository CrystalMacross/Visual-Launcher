import type { Kurs } from '../types';
import { L } from './helfer';

const K1 = 'HTML: Die Struktur';
const K2 = 'HTML: Mehr Inhalt';
const K3 = 'CSS: Das Aussehen';
const K4 = 'CSS: Layout';

export const html: Kurs = {
  id: 'html',
  sprache: 'html',
  name: 'HTML & CSS',
  kuerzel: '</>',
  beschreibung: 'Baue Webseiten: HTML bestimmt den Inhalt, CSS das Aussehen. Du siehst sofort, was du gebaut hast.',
  farbe: '#e44d26',
  textfarbe: '#ffffff',
  akzentAnteil: 70,
  lektionen: [
    {
      id: 'html-erste-seite',
      kapitel: K1,
      titel: 'Deine erste Webseite',
      intro: 'Webseiten bestehen aus **HTML**: Das sind Elemente, die mit **Tags** in spitzen Klammern geschrieben werden. Die meisten Tags gibt es paarweise: ein öffnendes `<p>` und ein schließendes `</p>` (mit Schrägstrich).',
      beispiel: {
        code: L('<h1>Hallo Welt!</h1>', '<p>Das ist meine erste Webseite.</p>'),
        erklaerungen: [
          { z: 1, text: '`<h1>` ist eine **Überschrift** der obersten Ebene. Sie beginnt mit `<h1>` und endet mit `</h1>`. Dazwischen steht der Text.' },
          { z: 2, text: '`<p>` steht für „paragraph“: ein **Textabsatz**.' },
        ],
      },
      aufgabe: {
        text: 'Erstelle eine Seite mit einer Überschrift (`<h1>`) mit deinem Namen und zwei Absätzen (`<p>`) über dein Hobby.',
        startcode: L('<!-- Schreibe hier dein HTML -->', ''),
        tests: [
          { typ: 'html_element', selector: 'h1', text: '\\S', ziel: 'Es gibt eine `<h1>`-Überschrift mit Text', hinweis: 'Schreibe `<h1>Dein Name</h1>`.' },
          { typ: 'html_element', selector: 'p', text: '\\S', min: 2, ziel: 'Es gibt mindestens zwei `<p>`-Absätze mit Text', hinweis: 'Jeder Absatz braucht sein eigenes `<p>…</p>`.' },
        ],
        tipps: ['Eine Überschrift: `<h1>Mia</h1>`', 'Ein Absatz: `<p>Ich spiele gern Fußball.</p>`', 'Du brauchst zwei Absätze – also zwei `<p>…</p>` untereinander.'],
        loesung: L('<h1>Mia</h1>', '<p>Ich spiele gern Fußball.</p>', '<p>Am Wochenende gehe ich zum Training.</p>'),
      },
    },
    {
      id: 'html-text',
      kapitel: K1,
      titel: 'Text gestalten',
      intro: 'HTML kennt viele Elemente für Text: Überschriften in verschiedenen Größen, wichtige Wörter, Zeilenumbrüche. Tags darf man auch **ineinander schachteln**.',
      beispiel: {
        code: L('<h1>Mein Haustier</h1>', '<h2>Steckbrief</h2>', '<p>Mein Hund heißt <strong>Bello</strong> und ist <em>sehr</em> verspielt.</p>', '<p>Er wohnt bei mir.<br>Ich gehe jeden Tag mit ihm raus.</p>'),
        erklaerungen: [
          { z: [1, 2], text: 'Es gibt Überschriften von `<h1>` (die wichtigste) bis `<h6>`. `<h2>` ist eine Unterüberschrift.' },
          { z: 3, text: '`<strong>` macht Text **fett** (wichtig), `<em>` macht ihn kursiv (betont). Die Tags stehen **innerhalb** des `<p>`-Absatzes – das nennt man Schachteln.' },
          { z: 4, text: '`<br>` ist ein Zeilenumbruch mitten im Absatz. Es hat kein schließendes Tag.' },
        ],
      },
      aufgabe: {
        text: 'Schreibe eine `<h2>`-Überschrift und darunter einen Absatz, in dem ein Wort fett (`<strong>`) und ein anderes kursiv (`<em>`) ist.',
        startcode: L('<h1>Mein Lieblingsort</h1>', '', '<!-- Ergänze hier deine h2 und deinen Absatz -->', ''),
        tests: [
          { typ: 'html_element', selector: 'h2', text: '\\S', ziel: 'Es gibt eine `<h2>`-Überschrift mit Text' },
          { typ: 'html_element', selector: 'p strong', text: '\\S', ziel: 'In einem Absatz steht ein fettes Wort (`<strong>`)', hinweis: '`<strong>` muss **innerhalb** von `<p>…</p>` stehen.' },
          { typ: 'html_element', selector: 'p em', text: '\\S', ziel: 'In einem Absatz steht ein kursives Wort (`<em>`)', hinweis: '`<em>` muss **innerhalb** von `<p>…</p>` stehen.' },
        ],
        tipps: ['`<h2>Am Strand</h2>`', '`<p>Dort ist es <strong>wunderschön</strong>.</p>`', 'Für das kursive Wort ebenso: `<em>ruhig</em>`.'],
        loesung: L('<h1>Mein Lieblingsort</h1>', '<h2>Am Strand</h2>', '<p>Dort ist es <strong>wunderschön</strong> und <em>ruhig</em>.</p>'),
      },
    },
    {
      id: 'html-listen',
      kapitel: K1,
      titel: 'Listen',
      intro: 'Aufzählungen und Anleitungen schreibt man in HTML als **Listen**. Es gibt Listen mit Punkten und nummerierte Listen.',
      beispiel: {
        code: L('<h2>Einkaufsliste</h2>', '<ul>', '  <li>Brot</li>', '  <li>Milch</li>', '</ul>', '<h2>Rezept</h2>', '<ol>', '  <li>Teig rühren</li>', '  <li>Backen</li>', '</ol>'),
        erklaerungen: [
          { z: [2, 5], text: '`<ul>` ist eine Liste mit **Punkten** (unordered list). Jeder Eintrag steht in einem `<li>` (list item). Die Einrückung ist nur für dich – sie macht den Code lesbar.' },
          { z: [7, 10], text: '`<ol>` ist eine **nummerierte** Liste (ordered list) – gut für Reihenfolgen und Anleitungen.' },
        ],
      },
      aufgabe: {
        text: 'Erstelle eine Liste mit Punkten (`<ul>`) mit drei Lieblingsfilmen und eine nummerierte Liste (`<ol>`) mit drei Schritten, wie man ein Brot belegt.',
        startcode: L('<h2>Meine Lieblingsfilme</h2>', '<!-- Hier kommt die Liste mit Punkten -->', '', '<h2>Brot belegen</h2>', '<!-- Hier kommt die nummerierte Liste -->', ''),
        tests: [
          { typ: 'html_element', selector: 'ul > li', text: '\\S', min: 3, ziel: 'Die Liste mit Punkten (`<ul>`) hat mindestens 3 Einträge', hinweis: 'Jeder Eintrag braucht ein `<li>…</li>` direkt im `<ul>`.' },
          { typ: 'html_element', selector: 'ol > li', text: '\\S', min: 3, ziel: 'Die nummerierte Liste (`<ol>`) hat mindestens 3 Schritte', hinweis: 'Jeder Schritt braucht ein `<li>…</li>` direkt im `<ol>`.' },
        ],
        tipps: ['Eine Liste beginnt mit `<ul>` und endet mit `</ul>`.', 'Dazwischen: `<li>Film 1</li>` – für jeden Eintrag eine Zeile.', 'Für die Schritte nimmst du `<ol>` statt `<ul>`.'],
        loesung: L('<h2>Meine Lieblingsfilme</h2>', '<ul>', '  <li>Der König der Löwen</li>', '  <li>Findet Nemo</li>', '  <li>Shrek</li>', '</ul>', '', '<h2>Brot belegen</h2>', '<ol>', '  <li>Butter aufs Brot streichen</li>', '  <li>Käse darauflegen</li>', '  <li>Zusammenklappen</li>', '</ol>'),
      },
    },
    {
      id: 'html-links-bilder',
      kapitel: K2,
      titel: 'Links und Bilder',
      intro: 'Das Besondere am Web sind **Links**, die Seiten verbinden – und natürlich **Bilder**. Beides sind HTML-Elemente mit **Attributen**: Zusatzangaben im Tag, die wie `name="wert"` geschrieben werden.',
      beispiel: {
        code: L('<a href="https://de.wikipedia.org">Zur Wikipedia</a>', '<br><br>', '<img src="bilder/katze.svg" alt="Eine gelbe Katze" width="120">'),
        erklaerungen: [
          { z: 1, text: '`<a>` erzeugt einen **Link**. Das Attribut `href` verrät das Ziel, der Text dazwischen wird angeklickt. (In der Vorschau hier sind Links ausgeschaltet.)' },
          { z: 2, text: 'Zwei Zeilenumbrüche für etwas Abstand.' },
          { z: 3, text: '`<img>` zeigt ein **Bild**. `src` sagt, wo die Datei liegt, `alt` ist ein Ersatztext (wichtig für Menschen, die den Bildschirm nicht sehen), `width` die Breite in Pixeln. `<img>` hat kein schließendes Tag. In LearnCode kannst du `bilder/katze.svg`, `bilder/sonne.svg` und `bilder/baum.svg` benutzen.' },
        ],
      },
      aufgabe: {
        text: 'Füge einen Link zu einer Webseite deiner Wahl ein (mit Linktext) und ein Bild mit `alt`-Text. Du kannst `bilder/sonne.svg` oder `bilder/baum.svg` benutzen.',
        startcode: L('<h1>Meine Lieblingsseite</h1>', '', '<!-- Füge hier deinen Link und dein Bild ein -->', ''),
        tests: [
          { typ: 'html_attr', selector: 'a', attr: 'href', wert: '^https?://', ziel: 'Es gibt einen Link, der mit `http://` oder `https://` beginnt', hinweis: '`<a href="https://…">Text</a>`' },
          { typ: 'html_element', selector: 'a', text: '\\S', ziel: 'Der Link hat einen Text zum Anklicken' },
          { typ: 'html_attr', selector: 'img', attr: 'src', wert: '\\S', ziel: 'Es gibt ein Bild (`<img>`) mit `src`', hinweis: 'Zum Beispiel `<img src="bilder/sonne.svg">`' },
          { typ: 'html_attr', selector: 'img', attr: 'alt', wert: '\\S', ziel: 'Das Bild hat einen `alt`-Text', hinweis: 'Beschreibe das Bild: `alt="Eine lachende Sonne"`' },
        ],
        tipps: ['Ein Link: `<a href="https://www.wikipedia.org">Wikipedia</a>`', 'Ein Bild: `<img src="bilder/sonne.svg" alt="…">`', 'Der `alt`-Text beschreibt, was auf dem Bild zu sehen ist.'],
        loesung: L('<h1>Meine Lieblingsseite</h1>', '', '<a href="https://www.wikipedia.org">Wikipedia</a>', '<br><br>', '<img src="bilder/sonne.svg" alt="Eine lachende Sonne" width="120">'),
      },
    },
    {
      id: 'css-farben',
      kapitel: K3,
      titel: 'CSS: Farben',
      intro: 'HTML bestimmt, **was** auf der Seite steht. **CSS** bestimmt, **wie** es aussieht. Du schreibst CSS in einen `<style>`-Bereich: erst der **Selektor** (welches Element?), dann in `{ }` Paare aus `eigenschaft: wert;`.',
      beispiel: {
        code: L('<style>', '  h1 {', '    color: tomato;', '    background-color: lightyellow;', '  }', '  p {', '    color: navy;', '  }', '</style>', '<h1>Bunte Seite</h1>', '<p>CSS macht Webseiten schön.</p>'),
        erklaerungen: [
          { z: 1, text: 'Alles zwischen `<style>` und `</style>` ist CSS.' },
          { z: 2, text: 'Der **Selektor** `h1` wählt alle `<h1>`-Überschriften aus. In den geschweiften Klammern stehen die Regeln dafür.' },
          { z: 3, text: '`color` ist die **Textfarbe**. Farben kannst du mit Namen schreiben (`tomato`, `navy`, `green` …) oder als Hex-Code wie `#ff6347`.' },
          { z: 4, text: '`background-color` ist die **Hintergrundfarbe**. Jede Regel endet mit einem Semikolon.' },
          { z: [6, 8], text: 'Dasselbe für alle Absätze: dunkelblaue Schrift.' },
        ],
      },
      aufgabe: {
        text: 'Mache die `<h2>`-Überschrift grün (`color`) und gib dem ganzen `body` eine Hintergrundfarbe (`background-color`).',
        startcode: L('<style>', '  /* Schreibe hier dein CSS */', '</style>', '', '<h2>Mein Garten</h2>', '<p>Hier wachsen Blumen und Tomaten.</p>'),
        tests: [
          { typ: 'css', selector: 'h2', eigenschaft: 'color', farbe: 'gruen', ziel: 'Die `h2`-Überschrift ist grün', hinweis: 'Schreibe `h2 { color: green; }`' },
          { typ: 'css', selector: 'body', eigenschaft: 'background-color', nicht: 'transparent', ziel: 'Der `body` hat eine Hintergrundfarbe', hinweis: 'Schreibe `body { background-color: lightyellow; }`' },
        ],
        tipps: ['Der Selektor für die Überschrift heißt `h2`.', '`h2 { color: green; }`', '`body { background-color: lightyellow; }` – `body` ist die ganze Seite.'],
        loesung: L('<style>', '  h2 {', '    color: green;', '  }', '  body {', '    background-color: lightyellow;', '  }', '</style>', '', '<h2>Mein Garten</h2>', '<p>Hier wachsen Blumen und Tomaten.</p>'),
      },
    },
    {
      id: 'css-text',
      kapitel: K3,
      titel: 'CSS: Schrift und Abstände',
      intro: 'Mit CSS bestimmst du auch Schriftgröße, Ausrichtung und Abstände. Jedes Element ist eine **Box** mit Innenabstand (`padding`) und Außenabstand (`margin`).',
      beispiel: {
        code: L('<style>', '  p {', '    font-size: 20px;', '    font-family: Arial, sans-serif;', '    text-align: center;', '    margin: 30px;', '    padding: 10px;', '    background-color: #e8eeff;', '  }', '</style>', '<p>Text mit Abstand</p>'),
        erklaerungen: [
          { z: 3, text: '`font-size` ist die Schriftgröße in Pixeln (`px`).' },
          { z: 4, text: '`font-family` ist die Schriftart. Die Liste ist eine Reihenfolge: Gibt es Arial nicht, nimmt der Browser irgendeine Schrift ohne Serifen (`sans-serif`).' },
          { z: 5, text: '`text-align` richtet den Text aus: `left`, `center` oder `right`.' },
          { z: 6, text: '`margin` ist der **Außenabstand** – Luft um das Element herum.' },
          { z: 7, text: '`padding` ist der **Innenabstand** – Luft zwischen Text und Rand der Box. Gut zu sehen am Hintergrund.' },
          { z: 8, text: 'Hintergrundfarbe, damit du die Box siehst. Du kannst Farben auch als Hex-Code schreiben.' },
        ],
      },
      aufgabe: {
        text: 'Gib dem Absatz (`p`) eine Schriftgröße von mindestens `24px`, zentriere den Text und gib ihm `20px` Innenabstand (`padding`).',
        startcode: L('<style>', '  p {', '    background-color: #e8eeff;', '    /* Schreibe hier weitere Regeln */', '  }', '</style>', '', '<p>Ich werde ganz groß!</p>'),
        tests: [
          { typ: 'css', selector: 'p', eigenschaft: 'font-size', min: 24, ziel: 'Die Schrift ist mindestens `24px` groß', hinweis: '`font-size: 24px;`' },
          { typ: 'css', selector: 'p', eigenschaft: 'text-align', gleich: ['center'], ziel: 'Der Text ist zentriert', hinweis: '`text-align: center;`' },
          { typ: 'css', selector: 'p', eigenschaft: 'padding-top', gleich: ['20px'], ziel: 'Der Innenabstand beträgt `20px`', hinweis: '`padding: 20px;`' },
        ],
        tipps: ['Alle Regeln gehören in die geschweiften Klammern von `p { … }`.', '`font-size: 24px;` und `text-align: center;`', '`padding: 20px;` – vergiss die Semikolons nicht.'],
        loesung: L('<style>', '  p {', '    background-color: #e8eeff;', '    font-size: 24px;', '    text-align: center;', '    padding: 20px;', '  }', '</style>', '', '<p>Ich werde ganz groß!</p>'),
      },
    },
    {
      id: 'css-boxen',
      kapitel: K3,
      titel: 'CSS: Klassen und Boxen',
      intro: 'Mit **Klassen** gibst du Elementen einen Namen, den du in CSS ansprechen kannst – praktisch für mehrere gleich aussehende Boxen. Im HTML schreibst du `class="karte"`, in CSS `.karte` (mit Punkt).',
      beispiel: {
        code: L('<style>', '  .karte {', '    background-color: white;', '    border: 2px solid steelblue;', '    border-radius: 12px;', '    padding: 16px;', '    width: 200px;', '  }', '</style>', '<div class="karte">', '  <h3>Karte 1</h3>', '  <p>Ich bin eine Box.</p>', '</div>'),
        erklaerungen: [
          { z: 2, text: '`.karte` wählt **alle** Elemente mit `class="karte"` aus.' },
          { z: 4, text: '`border` setzt einen Rahmen: Dicke, Art (`solid` = durchgezogen) und Farbe.' },
          { z: 5, text: '`border-radius` rundet die Ecken ab.' },
          { z: 7, text: '`width` legt die Breite der Box fest.' },
          { z: [10, 13], text: '`<div>` ist eine neutrale **Box** ohne eigene Bedeutung – ideal, um Inhalte zu gruppieren. Mit `class="karte"` bekommt sie das Aussehen aus dem CSS.' },
        ],
      },
      aufgabe: {
        text: 'Erstelle zwei `<div>`-Boxen mit der Klasse `box`. Gib der Klasse `.box` einen Rahmen (`border`), abgerundete Ecken (`border-radius`) und eine Hintergrundfarbe.',
        startcode: L('<style>', '  .box {', '    /* Schreibe hier dein CSS */', '  }', '</style>', '', '<!-- Erstelle hier deine zwei Boxen -->', ''),
        tests: [
          { typ: 'html_element', selector: 'div.box', min: 2, ziel: 'Es gibt mindestens zwei `<div>`-Elemente mit `class="box"`', hinweis: '`<div class="box">Inhalt</div>` – zweimal.' },
          { typ: 'css', selector: '.box', eigenschaft: 'border-top-style', nicht: 'none', ziel: 'Die Boxen haben einen Rahmen', hinweis: '`border: 2px solid black;`' },
          { typ: 'css', selector: '.box', eigenschaft: 'border-top-left-radius', min: 1, ziel: 'Die Ecken sind abgerundet', hinweis: '`border-radius: 10px;`' },
          { typ: 'css', selector: '.box', eigenschaft: 'background-color', nicht: 'transparent', ziel: 'Die Boxen haben eine Hintergrundfarbe', hinweis: '`background-color: lightblue;`' },
        ],
        tipps: ['Eine Box: `<div class="box">Hallo</div>`', 'In CSS: `border: 2px solid black;` und `border-radius: 10px;`', '`background-color: lightblue;` färbt die Fläche.'],
        loesung: L('<style>', '  .box {', '    border: 2px solid black;', '    border-radius: 10px;', '    background-color: lightblue;', '    padding: 12px;', '    margin-bottom: 10px;', '  }', '</style>', '', '<div class="box">Erste Box</div>', '<div class="box">Zweite Box</div>'),
      },
    },
    {
      id: 'css-flexbox',
      kapitel: K4,
      titel: 'CSS: Layout mit Flexbox',
      intro: 'Normalerweise stehen Boxen untereinander. Mit **Flexbox** ordnest du sie nebeneinander an, verteilst den Platz und richtest sie aus – die wichtigste Technik für moderne Layouts.',
      beispiel: {
        code: L('<style>', '  .reihe {', '    display: flex;', '    gap: 10px;', '    justify-content: center;', '  }', '  .reihe div {', '    background-color: gold;', '    padding: 20px;', '  }', '</style>', '<div class="reihe">', '  <div>1</div>', '  <div>2</div>', '  <div>3</div>', '</div>'),
        erklaerungen: [
          { z: 3, text: '`display: flex` macht `.reihe` zu einem **Flex-Container**: Seine Kinder stehen jetzt **nebeneinander** statt untereinander.' },
          { z: 4, text: '`gap` ist der Abstand zwischen den Kindern.' },
          { z: 5, text: '`justify-content: center` zentriert die Kinder in der Reihe. Andere Werte: `flex-start`, `flex-end`, `space-between`.' },
          { z: [7, 10], text: '`.reihe div` bedeutet: alle `div` **innerhalb** von `.reihe` – also die drei Kästchen, nicht die Reihe selbst.' },
          { z: [12, 16], text: 'Der äußere `div` ist der Container, die drei inneren sind seine Kinder.' },
        ],
      },
      aufgabe: {
        text: 'Die drei Boxen stehen noch untereinander. Mache aus `.container` einen Flex-Container, damit sie nebeneinander stehen, und gib ihnen `15px` Abstand (`gap`).',
        startcode: L('<style>', '  .container {', '    /* Schreibe hier dein CSS */', '  }', '  .container div {', '    background-color: lightblue;', '    padding: 20px;', '  }', '</style>', '', '<div class="container">', '  <div>A</div>', '  <div>B</div>', '  <div>C</div>', '</div>'),
        tests: [
          { typ: 'css', selector: '.container', eigenschaft: 'display', gleich: ['flex'], ziel: 'Der Container ist ein Flex-Container (`display: flex`)', hinweis: '`display: flex;` gehört in die Regel für `.container`.' },
          { typ: 'css', selector: '.container', eigenschaft: 'column-gap', gleich: ['15px'], ziel: 'Der Abstand zwischen den Boxen beträgt `15px`', hinweis: '`gap: 15px;`' },
        ],
        tipps: ['Die Regel steht in `.container { … }`.', '`display: flex;` stellt die Boxen nebeneinander.', '`gap: 15px;` sorgt für den Abstand.'],
        loesung: L('<style>', '  .container {', '    display: flex;', '    gap: 15px;', '  }', '  .container div {', '    background-color: lightblue;', '    padding: 20px;', '  }', '</style>', '', '<div class="container">', '  <div>A</div>', '  <div>B</div>', '  <div>C</div>', '</div>'),
      },
    },
  ],
};
