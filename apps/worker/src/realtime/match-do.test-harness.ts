import { MatchDO } from "../durable-objects/match-do";
import { createLocalEnv } from "../index";

type CapturedMessage = {
  type: string;
};

export async function createMatchConnectionHarness(): Promise<{
  connect(): Promise<CapturedMessage[]>;
}> {
  const env = createLocalEnv();
  const match = new MatchDO(
    {
      storage: {
        async get() {
          return undefined;
        },
        async put() {},
        async setAlarm() {}
      },
      setWebSocketAutoResponse() {}
    },
    env
  ) as MatchDO & {
    connectClient?: () => Promise<CapturedMessage[]>;
  };

  return {
    async connect(): Promise<CapturedMessage[]> {
      if (!match.connectClient) {
        return [];
      }

      return match.connectClient();
    }
  };
}
