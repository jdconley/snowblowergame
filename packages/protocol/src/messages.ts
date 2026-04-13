export type ClientMessage =
  | { type: "input"; seq: number; heading: number; chute: number; sentAt: number }
  | { type: "ping"; sentAt: number };

export type ServerMessage =
  | { type: "welcome"; playerId: number; roomId: string; protocolVersion: number }
  | { type: "snapshot"; tick: number; ackSeq: number; players: unknown[] }
  | { type: "event"; tick: number; events: unknown[] }
  | { type: "debug"; fps: number; tickMs: number };

export function decodeClientMessage(raw: string): ClientMessage {
  return JSON.parse(raw) as ClientMessage;
}

export function encodeServerMessage(message: ServerMessage): string {
  return JSON.stringify(message);
}
