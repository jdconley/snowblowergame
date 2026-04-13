import { BonfireMarkers } from "./BonfireMarkers";
import { SnowChunks } from "./SnowChunks";
import { ZoneOverlay } from "./ZoneOverlay";

export function GameScene(props: {
  dirtyChunks: number[];
  zones: Array<{ id: number; revealed: boolean; heated: boolean }>;
  bonfires: Array<{ id: number; x: number; y: number }>;
}) {
  return (
    <section aria-label="game-scene">
      <SnowChunks dirtyChunks={props.dirtyChunks} />
      <ZoneOverlay zones={props.zones} />
      <BonfireMarkers bonfires={props.bonfires} />
    </section>
  );
}
