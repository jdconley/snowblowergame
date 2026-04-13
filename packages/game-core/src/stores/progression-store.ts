export type ProgressionStore = {
  xp: number[];
  tier: number[];
};

export function createProgressionStore(count: number): ProgressionStore {
  return {
    xp: new Array(count).fill(0),
    tier: new Array(count).fill(0)
  };
}
