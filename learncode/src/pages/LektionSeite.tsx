import { useEffect, useMemo, useState } from 'react';
import type { Kurs, Lektion, RunResult } from '../types';
import { fuehreAus, pythonVorwaermen } from '../runners';
import { pruefeAufgabe, type Pruefung } from '../checker/check';
import { ladeEntwurf, markiereErledigt, speichereEntwurf, useFortschritt } from '../store/progress';
import { pfad } from '../router';
import { kursStil } from '../components/kursStil';
import { CodeEditor } from '../components/CodeEditor';
import { CodeView, type Marke } from '../components/CodeView';
import { Ausgabe } from '../components/Ausgabe';
import { Vorschau } from '../components/Vorschau';
import { Ziele } from '../components/Ziele';
import { Rich } from '../components/Rich';
import { Fortschrittsbalken } from '../components/Fortschritt';

export function LektionSeite({ kurs, lektionId }: { kurs: Kurs; lektionId: string }) {
  const index = kurs.lektionen.findIndex((l) => l.id === lektionId);
  if (index < 0) {
    return (
      <div className="seite schmal">
        <h1>Lektion nicht gefunden</h1>
        <a className="btn" href={pfad.kurs(kurs.id)}>
          Zurück zum Kurs
        </a>
      </div>
    );
  }
  // key = Lektion: beim Wechsel wird alles (Code, Ergebnisse, Tipps) frisch aufgebaut.
  return <LektionInhalt key={lektionId} kurs={kurs} lektion={kurs.lektionen[index]} index={index} />;
}

function LektionInhalt({ kurs, lektion, index }: { kurs: Kurs; lektion: Lektion; index: number }) {
  const sprache = kurs.sprache;
  const istHtml = sprache === 'html';
  const { erledigt } = useFortschritt();
  const vorige = kurs.lektionen[index - 1];
  const naechste = kurs.lektionen[index + 1];
  const fertigAnzahl = kurs.lektionen.filter((l) => erledigt[l.id]).length;

  const [code, setCode] = useState(() => ladeEntwurf(lektion.id) ?? lektion.aufgabe.startcode);
  const [aktiv, setAktiv] = useState<number | null>(null);
  const [beispielLauf, setBeispielLauf] = useState<RunResult | null>(null);
  const [beispielStatus, setBeispielStatus] = useState<string | null>(null);
  const [lauf, setLauf] = useState<RunResult | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [pruefung, setPruefung] = useState<Pruefung | null>(null);
  const [tipps, setTipps] = useState(0);
  const [pruefungNr, setPruefungNr] = useState(0); // zählt abgeschlossene Prüfungen (für automatische Tests)

  useEffect(() => {
    if (sprache === 'python') pythonVorwaermen();
  }, [sprache]);

  // Entwurf automatisch merken, damit nichts verloren geht.
  useEffect(() => {
    const t = setTimeout(() => speichereEntwurf(lektion.id, code === lektion.aufgabe.startcode ? null : code), 400);
    return () => clearTimeout(t);
  }, [code, lektion]);

  const erklaerungen = useMemo(
    () =>
      lektion.beispiel.erklaerungen
        .map((e) => ({ text: e.text, von: Array.isArray(e.z) ? e.z[0] : e.z, bis: Array.isArray(e.z) ? e.z[1] : e.z }))
        .sort((a, b) => a.von - b.von),
    [lektion],
  );
  const marken: Marke[] = useMemo(() => erklaerungen.map((e, i) => ({ n: i + 1, von: e.von, bis: e.bis })), [erklaerungen]);

  const beschaeftigt = status !== null || beispielStatus !== null;

  async function beispielAusfuehren() {
    setBeispielLauf(null);
    setBeispielStatus('Läuft …');
    try {
      setBeispielLauf(await fuehreAus(sprache, lektion.beispiel.code, setBeispielStatus));
    } finally {
      setBeispielStatus(null);
    }
  }

  async function ausfuehren() {
    setPruefung(null);
    setLauf(null);
    setStatus('Läuft …');
    try {
      setLauf(await fuehreAus(sprache, code, setStatus));
    } finally {
      setStatus(null);
    }
  }

  async function pruefen() {
    setPruefung(null);
    setLauf(null);
    setStatus('Prüfe …');
    try {
      const p = await pruefeAufgabe(sprache, lektion, code, setStatus);
      setPruefung(p);
      setLauf(p.lauf);
      if (p.bestanden) markiereErledigt(lektion.id);
    } catch (e) {
      setLauf({ ok: false, stdout: '', art: 'laufzeit', fehler: `Die Prüfung ist fehlgeschlagen: ${(e as Error).message}` });
    } finally {
      setStatus(null);
      setPruefungNr((n) => n + 1);
    }
  }

  function zuruecksetzen() {
    setCode(lektion.aufgabe.startcode);
    setLauf(null);
    setPruefung(null);
  }

  const programmFehler = !!pruefung?.lauf && !pruefung.lauf.ok;
  const zustand = status !== null ? 'running' : pruefung?.bestanden ? 'ok' : programmFehler ? 'error' : pruefung ? 'fail' : 'idle';
  const tippListe = lektion.aufgabe.tipps;

  return (
    <div className="seite breit" style={kursStil(kurs)}>
      <nav className="krumen" aria-label="Navigation">
        <a href={pfad.start()}>Start</a> › <a href={pfad.kurs(kurs.id)}>{kurs.name}</a> › <span>{lektion.kapitel}</span>
        <span className="krumen-fortschritt">
          <Fortschrittsbalken erledigt={fertigAnzahl} gesamt={kurs.lektionen.length} />
          <span className="klein">
            Lektion {index + 1} von {kurs.lektionen.length} · {fertigAnzahl} geschafft
          </span>
        </span>
      </nav>

      <div className="lektion">
        {/* ───── Links: lernen ───── */}
        <section className="karte lernen" aria-labelledby="titel">
          <p className="ueberschrift-klein">{lektion.kapitel}</p>
          <h1 id="titel">
            {lektion.titel} {erledigt[lektion.id] && <span className="haken" title="Geschafft">✓</span>}
          </h1>
          <p className="intro">
            <Rich text={lektion.intro} />
          </p>

          <h2>
            <span className="schritt">1</span> Das Beispiel
          </h2>
          {istHtml ? (
            <>
              <CodeView sprache={sprache} code={lektion.beispiel.code} marken={marken} aktiv={aktiv} onWaehle={setAktiv} testid="beispiel-code" />
              <p className="label">So sieht das Ergebnis aus:</p>
              <Vorschau code={lektion.beispiel.code} testid="beispiel-vorschau" />
            </>
          ) : (
            <>
              <CodeView sprache={sprache} code={lektion.beispiel.code} marken={marken} aktiv={aktiv} onWaehle={setAktiv} testid="beispiel-code" />
              <div className="knopfreihe">
                <button className="btn" onClick={beispielAusfuehren} disabled={beschaeftigt} data-testid="btn-beispiel">
                  ▶ Beispiel ausführen
                </button>
              </div>
              {(beispielLauf || beispielStatus) && <Ausgabe sprache={sprache} status={beispielStatus} lauf={beispielLauf} testid="beispiel-ausgabe" />}
            </>
          )}

          <h2>
            <span className="schritt">2</span> Das bedeutet das
          </h2>
          <p className="klein">Klicke auf eine Erklärung oder auf eine Zeile im Code, um sie zu markieren.</p>
          <ol className="erklaerungen">
            {erklaerungen.map((e, i) => (
              <li key={i} className={aktiv === i + 1 ? 'aktiv' : ''}>
                <button onClick={() => setAktiv(aktiv === i + 1 ? null : i + 1)} aria-pressed={aktiv === i + 1}>
                  <span className="nummer">{i + 1}</span>
                  <span>
                    <span className="zeilen">{e.von === e.bis ? `Zeile ${e.von}` : `Zeilen ${e.von}–${e.bis}`}</span>
                    <Rich text={e.text} />
                  </span>
                </button>
              </li>
            ))}
          </ol>
        </section>

        {/* ───── Rechts: nachmachen ───── */}
        <section className="karte aufgabe" aria-labelledby="aufgabe-titel">
          <h2 id="aufgabe-titel">
            <span className="schritt">3</span> Jetzt du!
          </h2>
          <p className="aufgabentext">
            <Rich text={lektion.aufgabe.text} />
          </p>

          <h3 className="mini">Deine Ziele</h3>
          <Ziele tests={lektion.aufgabe.tests} ergebnisse={pruefung && !programmFehler ? pruefung.ergebnisse : null} />

          <CodeEditor sprache={sprache} value={code} onChange={setCode} onRun={istHtml ? pruefen : ausfuehren} />

          <div className="knopfreihe">
            {!istHtml && (
              <button className="btn" onClick={ausfuehren} disabled={beschaeftigt} data-testid="btn-ausfuehren">
                ▶ Ausführen
              </button>
            )}
            <button className="btn btn-primary" onClick={pruefen} disabled={beschaeftigt} data-testid="btn-pruefen">
              ✓ Prüfen
            </button>
            <button className="btn btn-ghost" onClick={() => setTipps((n) => Math.min(n + 1, tippListe.length))} disabled={tipps >= tippListe.length} data-testid="btn-tipp">
              💡 Tipp ({tipps}/{tippListe.length})
            </button>
            <button className="btn btn-ghost" onClick={zuruecksetzen} data-testid="btn-zuruecksetzen">
              ↺ Zurücksetzen
            </button>
          </div>

          {tipps > 0 && (
            <ol className="tipps" data-testid="tipps">
              {tippListe.slice(0, tipps).map((t, i) => (
                <li key={i}>
                  <Rich text={t} />
                </li>
              ))}
            </ol>
          )}

          {istHtml ? (
            <>
              <p className="label">Live-Vorschau:</p>
              <Vorschau code={code} testid="aufgabe-vorschau" />
            </>
          ) : (
            <Ausgabe sprache={sprache} status={status} lauf={lauf} testid="aufgabe-ausgabe" />
          )}
          {istHtml && status && <p className="klein" role="status">{status}</p>}

          <div className={`rueckmeldung ${zustand}`} data-testid="ergebnis" data-state={zustand} data-nr={pruefungNr} role="status" aria-live="polite">
            {zustand === 'ok' && (
              <>
                <p>
                  🎉 <strong>Richtig!</strong> Du hast die Aufgabe gelöst.
                </p>
                {naechste ? (
                  <a className="btn btn-primary" href={pfad.lektion(kurs.id, naechste.id)} data-testid="btn-weiter">
                    Nächste Lektion: {naechste.titel} →
                  </a>
                ) : (
                  <a className="btn btn-primary" href={pfad.kurs(kurs.id)} data-testid="btn-weiter">
                    Kurs abgeschlossen – zur Übersicht →
                  </a>
                )}
              </>
            )}
            {zustand === 'fail' && <p>Noch nicht ganz – schau dir die ✗ bei deinen Zielen an. Du schaffst das!</p>}
            {zustand === 'error' && <p>Dein Programm läuft noch nicht. Lies die Fehlermeldung oben – sie sagt dir, wo es hakt.</p>}
          </div>

          <details className="loesung" data-testid="loesung">
            <summary>Ich komme nicht weiter – Lösung ansehen</summary>
            <CodeView sprache={sprache} code={lektion.aufgabe.loesung} />
            <div className="knopfreihe">
              <button className="btn" onClick={() => setCode(lektion.aufgabe.loesung)} data-testid="btn-loesung-uebernehmen">
                In meinen Editor übernehmen
              </button>
            </div>
          </details>
        </section>
      </div>

      <nav className="lektions-nav">
        {vorige ? (
          <a className="btn btn-ghost" href={pfad.lektion(kurs.id, vorige.id)}>
            ← {vorige.titel}
          </a>
        ) : (
          <span />
        )}
        {naechste ? (
          <a className="btn btn-ghost" href={pfad.lektion(kurs.id, naechste.id)}>
            {naechste.titel} →
          </a>
        ) : (
          <a className="btn btn-ghost" href={pfad.kurs(kurs.id)}>
            Zur Kursübersicht →
          </a>
        )}
      </nav>
    </div>
  );
}
