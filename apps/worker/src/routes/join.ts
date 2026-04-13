import type { Env } from "../env";

export async function handleJoin(_request: Request, env: Env): Promise<Response> {
  const id = env.LOBBY_DO.idFromName("public-lobby");
  const stub = env.LOBBY_DO.get(id);

  return stub.fetch(new Request("https://lobby.internal/join", { method: "POST" }));
}
