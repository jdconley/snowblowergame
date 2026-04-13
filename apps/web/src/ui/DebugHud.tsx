export function DebugHud(props: {
  fps: number;
  pingMs: number;
  tickMs: number;
  botCount: number;
  playerCount: number;
  latestSnapshotSize?: number;
  dirtyChunkCount?: number;
}) {
  return (
    <aside>
      <div>{props.fps} FPS</div>
      <div>{props.pingMs} ms RTT</div>
      <div>{props.tickMs} ms tick</div>
      <div>{props.playerCount} players</div>
      <div>{props.botCount} bots</div>
      <div>{props.latestSnapshotSize ?? 0} B snapshot</div>
      <div>{props.dirtyChunkCount ?? 0} dirty chunks</div>
    </aside>
  );
}
