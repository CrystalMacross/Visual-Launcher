import { findeKurs } from './content';
import { pfad, useRoute, useScrollNachOben } from './router';
import { useTheme } from './theme';
import { Start } from './pages/Start';
import { KursSeite } from './pages/KursSeite';
import { LektionSeite } from './pages/LektionSeite';

export function App() {
  const route = useRoute();
  const [theme, wechsleTheme] = useTheme();
  useScrollNachOben(route.join('/'));

  let seite;
  if (route[0] === 'kurs' && route[1]) {
    const kurs = findeKurs(route[1]);
    if (!kurs) seite = <Unbekannt />;
    else if (route[2]) seite = <LektionSeite kurs={kurs} lektionId={route[2]} />;
    else seite = <KursSeite kurs={kurs} />;
  } else if (route.length === 0) {
    seite = <Start />;
  } else {
    seite = <Unbekannt />;
  }

  return (
    <>
      <header className="kopf">
        <a className="logo" href={pfad.start()} aria-label="LearnCode – zur Startseite">
          <span className="logo-zeichen">&lt;/&gt;</span> LearnCode
        </a>
        <button className="theme-knopf" onClick={wechsleTheme} aria-label={theme === 'dark' ? 'Helles Design einschalten' : 'Dunkles Design einschalten'} title="Hell / Dunkel">
          {theme === 'dark' ? '☀️' : '🌙'}
        </button>
      </header>
      <main>{seite}</main>
      <footer className="fuss">LearnCode · Dein Fortschritt wird nur in deinem Browser gespeichert.</footer>
    </>
  );
}

function Unbekannt() {
  return (
    <div className="seite schmal">
      <h1>Diese Seite gibt es nicht</h1>
      <a className="btn btn-primary" href={pfad.start()}>
        Zur Startseite
      </a>
    </div>
  );
}
