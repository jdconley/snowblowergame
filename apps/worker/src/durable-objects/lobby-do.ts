import { DurableObject } from "../env";

export class LobbyDO extends DurableObject {
  public async fetch(_request: Request): Promise<Response> {
    return Response.json({ roomId: "room-1", wsUrl: "/api/connect/room-1" });
  }
}
