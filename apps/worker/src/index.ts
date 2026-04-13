import { LobbyDO } from "./durable-objects/lobby-do";
import { MatchDO } from "./durable-objects/match-do";
import type {
  DurableObjectId,
  DurableObjectNamespace,
  DurableObjectState,
  DurableObjectStorage,
  DurableObjectStub,
  Env
} from "./env";
import { handleJoin } from "./routes/join";

class InMemoryDurableObjectId implements DurableObjectId {
  private readonly name: string;

  public constructor(name: string) {
    this.name = name;
  }

  public toString(): string {
    return this.name;
  }
}

class InMemoryStorage implements DurableObjectStorage {
  private readonly values = new Map<string, unknown>();
  private alarmTime = 0;

  public async get<T>(key: string): Promise<T | undefined> {
    return this.values.get(key) as T | undefined;
  }

  public async put(key: string, value: unknown): Promise<void> {
    this.values.set(key, value);
  }

  public async setAlarm(scheduledTime: number): Promise<void> {
    this.alarmTime = scheduledTime;
  }

  public getAlarm(): number {
    return this.alarmTime;
  }
}

class InMemoryDurableObjectState implements DurableObjectState {
  public readonly storage = new InMemoryStorage();

  public setWebSocketAutoResponse(): void {}
}

function createNamespace<T extends DurableObjectStub>(
  factory: () => T
): DurableObjectNamespace {
  const stubs = new Map<string, T>();

  return {
    idFromName(name: string): DurableObjectId {
      return new InMemoryDurableObjectId(name);
    },
    get(id: DurableObjectId): DurableObjectStub {
      const key = id.toString();

      if (!stubs.has(key)) {
        stubs.set(key, factory());
      }

      return stubs.get(key)!;
    }
  };
}

export function createLocalEnv(): Env {
  const env = {} as Env;

  env.LOBBY_DO = createNamespace(() => new LobbyDO(new InMemoryDurableObjectState(), env));
  env.MATCH_DO = createNamespace(() => new MatchDO(new InMemoryDurableObjectState(), env));

  return env;
}

const worker = {
  async fetch(request: Request, env: Env = createLocalEnv()): Promise<Response> {
    const url = new URL(request.url);

    if (url.pathname === "/api/join") {
      return handleJoin(request, env);
    }

    // WebSocket connection route: /api/connect/:roomId
    const connectMatch = url.pathname.match(/^\/api\/connect\/(.+)$/);
    if (connectMatch) {
      const roomId = connectMatch[1];
      const id = env.MATCH_DO.idFromName(roomId);
      const stub = env.MATCH_DO.get(id);

      // Forward the request to the MatchDO
      return stub.fetch(new Request("https://match.internal/ws", {
        headers: request.headers,
      }));
    }

    if (env.ASSETS) {
      return env.ASSETS.fetch(request);
    }

    return new Response("Not Found", { status: 404 });
  }
};

export default worker;
