import { kurse } from '../content';
import { useFortschritt, setzeFortschrittZurueck } from '../store/progress';
import { Fortschrittsbalken } from '../components/Fortschritt';
import { pfad } from '../router';
import { kursStil } from '../components/kursStil';

export function Start() {
  const { erledigt } = useFortschritt();
  const insgesamt = Object.keys(erledigt).length;

  return (
    <div className="seite">
      <section className="hero">
        <h1>Programmieren lernen – Schritt für Schritt</h1>
        <p>
          Wähle eine Sprache. In jeder Lektion siehst du ein <strong>Beispiel</strong>, verstehst es <strong>Zeile für Zeile</strong> und
          machst dann etwas <strong>Ähnliches selbst</strong>. Dein Code wird sofort geprüft.
        </p>
      </section>

      <div className="kurs-raster">
        {kurse.map((k) => {
          const fertig = k.lektionen.filter((l) => erledigt[l.id]).length;
          const naechste = k.lektionen.find((l) => !erledigt[l.id]);
          const aktion = fertig === 0 ? 'Starten' : fertig === k.lektionen.length ? 'Wiederholen' : 'Weiter lernen';
          return (
            <a
              key={k.id}
              className="kurs-karte"
              href={naechste && fertig > 0 ? pfad.lektion(k.id, naechste.id) : pfad.kurs(k.id)}
              style={kursStil(k)}
              data-testid={`kurs-${k.id}`}
            >
              <span className="abzeichen">{k.kuerzel}</span>
              <h2>{k.name}</h2>
              <p>{k.beschreibung}</p>
              <div className="karte-fuss">
                <Fortschrittsbalken erledigt={fertig} gesamt={k.lektionen.length} />
                <span className="klein">
                  {fertig} von {k.lektionen.length} Lektionen
                </span>
                <span className="btn btn-primary">{aktion} →</span>
              </div>
            </a>
          );
        })}
      </div>

      {insgesamt > 0 && (
        <p className="zuruecksetzen">
          <button
            className="link-knopf"
            onClick={() => {
              if (window.confirm('Willst du wirklich deinen ganzen Fortschritt löschen?')) setzeFortschrittZurueck();
            }}
          >
            Fortschritt zurücksetzen
          </button>
        </p>
      )}
    </div>
  );
}
