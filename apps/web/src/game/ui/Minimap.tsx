export function Minimap(props: {
  zones: Array<{ id: number; revealed: boolean; heated: boolean }>;
}) {
  return (
    <div aria-label="minimap">
      {props.zones
        .filter((zone) => zone.revealed)
        .map((zone) => (
          <div key={zone.id} aria-label={`zone-${zone.id}`}>
            {zone.heated ? "heated" : "revealed"}
          </div>
        ))}
    </div>
  );
}
