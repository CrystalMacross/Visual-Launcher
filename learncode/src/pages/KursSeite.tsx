import type { Kurs } from '../types';
import { useFortschritt } from '../store/progress';
import { Fortschrittsbalken } from '../components/Fortschritt';
import { pfad } from '../router';
import { kursStil } from '../components/kursStil';

export function KursSeite({ kurs }: { kurs: Kurs }) {
  const { erledigt } = useFortschritt();
  const fertig = kurs.lektionen.filter((l) => erledigt[l.id]).length;
  const naechste = kurs.lektionen.find((l) => !erledigt[l.id]) ?? kurs.lektionen[0];

  // Lektionen nach Kapiteln gruppieren (Reihenfolge bleibt erhalten).
  const kapitel: { name: string; lektionen: { l: Kurs['lektionen'][number]; nr: number }[] }[] = [];
  kurs.lektionen.forEach((l, i) => {
    let k = kapitel[kapitel.length - 1];
    if (!k || k.name !== l.kapitel) {
      k = { name: l.kapitel, lektionen: [] };
      kapitel.push(k);
    }
    k.lektionen.push({ l, nr: i + 1 });
  });

  return (
    <div className="seite schmal" style={kursStil(kurs)}>
      <a className="zurueck" href={pfad.start()}>
        ← Alle Sprachen
      </a>
      <header className="kurs-kopf">
        <span className="abzeichen gross">{kurs.kuerzel}</span>
        <div>
          <h1>{kurs.name}</h1>
          <p>{kurs.beschreibung}</p>
        </div>
      </header>
      <div className="kurs-fortschritt">
        <Fortschrittsbalken erledigt={fertig} gesamt={kurs.lektionen.length} />
        <span className="klein">
          {fertig} von {kurs.lektionen.length} Lektionen geschafft
        </span>
        <a className="btn btn-primary" href={pfad.lektion(kurs.id, naechste.id)} data-testid="kurs-weiter">
          {fertig === 0 ? 'Mit Lektion 1 starten' : fertig === kurs.lektionen.length ? 'Noch einmal von vorn' : 'Weiter lernen'} →
        </a>
      </div>

      {kapitel.map((k) => (
        <section key={k.name} className="kapitel">
          <h2>{k.name}</h2>
          <ol className="lektionsliste">
            {k.lektionen.map(({ l, nr }) => (
              <li key={l.id}>
                <a href={pfad.lektion(kurs.id, l.id)} className={erledigt[l.id] ? 'erledigt' : ''}>
                  <span className="nr">{erledigt[l.id] ? '✓' : nr}</span>
                  <span>{l.titel}</span>
                </a>
              </li>
            ))}
          </ol>
        </section>
      ))}
    </div>
  );
}
