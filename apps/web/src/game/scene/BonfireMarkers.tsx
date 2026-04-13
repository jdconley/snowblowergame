export function BonfireMarkers(props: {
  bonfires: Array<{ id: number; x: number; y: number }>;
}) {
  return (
    <section aria-label="bonfire-markers">
      {props.bonfires.map((bonfire) => (
        <div key={bonfire.id}>
          bonfire-{bonfire.id}@{bonfire.x},{bonfire.y}
        </div>
      ))}
    </section>
  );
}
