export type SocketMessageEvent = {
  data: string;
};

export type SocketLike = {
  send(payload: string): void;
  addEventListener(type: "message", listener: (event: SocketMessageEvent) => void): void;
};

export type Session = {
  playerId: number;
  socket: SocketLike;
  lastAckSeq: number;
};

export function registerSession(
  sessions: Map<SocketLike, Session>,
  socket: SocketLike,
  playerId: number
): Session {
  const session = {
    playerId,
    socket,
    lastAckSeq: 0
  };

  sessions.set(socket, session);

  return session;
}
