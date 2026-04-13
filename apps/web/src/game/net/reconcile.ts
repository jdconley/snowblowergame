import type { PendingInput } from "./prediction-store";

export function reconcilePlayer(input: {
  authoritative: { x: number; y: number; heading: number; ackSeq: number };
  predicted: { x: number; y: number; heading: number };
  pendingInputs: PendingInput[];
}): {
  position: { x: number; y: number };
  heading: number;
  replayedCount: number;
  rubberbanded: boolean;
} {
  const remaining = input.pendingInputs.filter((item) => item.seq > input.authoritative.ackSeq);

  return {
    position: { x: input.authoritative.x, y: input.authoritative.y },
    heading: input.authoritative.heading,
    replayedCount: remaining.length,
    rubberbanded: Math.abs(input.predicted.x - input.authoritative.x) > 1
  };
}
