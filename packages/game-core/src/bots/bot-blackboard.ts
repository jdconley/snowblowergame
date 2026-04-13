export type BotBlackboard = {
  targetWaypointId: string[];
};

export function createBotBlackboard(count: number): BotBlackboard {
  return {
    targetWaypointId: new Array(count).fill("center")
  };
}
