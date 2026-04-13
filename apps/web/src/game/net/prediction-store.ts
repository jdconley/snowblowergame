export type PendingInput = {
  seq: number;
  heading: number;
  chute: number;
};

export type PredictionState = {
  nextSeq: number;
  pendingInputs: PendingInput[];
};

export function createPredictionState(): PredictionState {
  return {
    nextSeq: 1,
    pendingInputs: []
  };
}
