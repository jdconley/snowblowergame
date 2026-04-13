export function ZoneOverlay(props: {
  zones: Array<{ id: number; revealed: boolean; heated: boolean }>;
}) {
  return (
    <section aria-label="zone-overlay">
      {props.zones.filter((zone) => zone.revealed).map((zone) => (
        <div key={zone.id}>{zone.heated ? "heated zone" : "revealed zone"}</div>
      ))}
    </section>
  );
}
