export type CombatStore = {
  jam: number[];
  pendingFreshHits: number[];
  stallTicks: number[];
  shieldTicks: number[];
};

export function createCombatStore(count: number): CombatStore {
  return {
    jam: new Array(count).fill(0),
    pendingFreshHits: new Array(count).fill(0),
    stallTicks: new Array(count).fill(0),
    shieldTicks: new Array(count).fill(0)
  };
}
