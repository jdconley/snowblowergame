export function SnowChunks(props: { dirtyChunks: number[] }) {
  return (
    <div aria-label="snow-chunks">
      {props.dirtyChunks.map((chunkId) => (
        <div key={chunkId} data-chunk-id={chunkId} />
      ))}
    </div>
  );
}
