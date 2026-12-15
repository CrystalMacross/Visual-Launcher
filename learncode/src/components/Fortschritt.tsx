export function Fortschrittsbalken({ erledigt, gesamt }: { erledigt: number; gesamt: number }) {
  const prozent = gesamt === 0 ? 0 : Math.round((erledigt / gesamt) * 100);
  return (
    <div className="balken" role="progressbar" aria-valuemin={0} aria-valuemax={gesamt} aria-valuenow={erledigt} aria-label="Fortschritt">
      <div className="balken-fuellung" style={{ width: `${prozent}%` }} />
    </div>
  );
}
