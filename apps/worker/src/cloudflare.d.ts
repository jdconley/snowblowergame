/**
 * Cloudflare Workers runtime type stubs.
 * These are provided globally by the Workers runtime.
 */

interface CloudflareWebSocket extends WebSocket {
  accept(): void;
}

declare class WebSocketPair {
  0: WebSocket;
  1: CloudflareWebSocket;
}

interface ResponseInit {
  webSocket?: WebSocket;
}
