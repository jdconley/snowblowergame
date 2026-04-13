export type Fetcher = {
  fetch(request: Request): Promise<Response>;
};

export type DurableObjectId = {
  toString(): string;
};

export type DurableObjectStub = {
  fetch(request: Request): Promise<Response>;
};

export type DurableObjectNamespace = {
  idFromName(name: string): DurableObjectId;
  get(id: DurableObjectId): DurableObjectStub;
};

export type DurableObjectStorage = {
  get<T>(key: string): Promise<T | undefined>;
  put(key: string, value: unknown): Promise<void>;
  setAlarm(scheduledTime: number): Promise<void>;
};

export type DurableObjectState = {
  storage: DurableObjectStorage;
  setWebSocketAutoResponse(pair: WebSocketRequestResponsePair): void;
};

export interface Env {
  ASSETS?: Fetcher;
  LOBBY_DO: DurableObjectNamespace;
  MATCH_DO: DurableObjectNamespace;
}

export abstract class DurableObject {
  protected readonly ctx: DurableObjectState;
  protected readonly env: Env;

  public constructor(ctx: DurableObjectState, env: Env) {
    this.ctx = ctx;
    this.env = env;
  }
}

export class WebSocketRequestResponsePair {
  public readonly request: string;
  public readonly response: string;

  public constructor(request: string, response: string) {
    this.request = request;
    this.response = response;
  }
}

