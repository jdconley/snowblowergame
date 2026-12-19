//! One running game. All the rules are in snowblower-sim's `Arena`; this gives it sockets and a clock.
//! The clock only runs while someone is here (or expected back), so an empty arena costs nothing.

use crate::{arena_region, query};
use snowblower_sim::arena::{Arena as Game, ConnId, Data, Out};
use snowblower_sim::config::TICK_HZ;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen_futures::spawn_local;
use worker::*;

const TICK_MS: f64 = 1000.0 / TICK_HZ as f64;
/// Messages a tick before a socket is taken for a flood.
const FLOOD: u32 = 20;

struct Socket {
    id: ConnId,
    ws: WebSocket,
    /// Messages since the last tick.
    burst: u32,
}

#[derive(Default)]
struct Live {
    game: Option<Game>,
    sockets: Vec<Socket>,
    next_id: ConnId,
    running: bool,
}

#[durable_object]
pub struct Arena {
    state: State,
    env: Env,
    live: Rc<RefCell<Live>>,
}

impl DurableObject for Arena {
    fn new(state: State, env: Env) -> Self {
        Self { state, env, live: Rc::default() }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        let url = req.url()?;
        let id = query(&url, "id").unwrap_or_default();
        let name = query(&url, "n").and_then(|n| n.parse().ok()).unwrap_or(0);
        let resume = query(&url, "r");
        let pair = WebSocketPair::new()?;
        {
            let mut live = self.live.borrow_mut();
            let conn = live.next_id;
            live.next_id += 1;
            let seed = (js_sys::Math::random() * 9e15) as u64;
            let game = live.game.get_or_insert_with(|| Game::new(&id, seed));
            let Some(hello) = game.connect(conn, name, resume.as_deref()) else {
                return Response::error("Full", 409);
            };
            self.state.accept_web_socket(&pair.server);
            pair.server.serialize_attachment(conn)?;
            live.sockets.push(Socket { id: conn, ws: pair.server, burst: 0 });
            send(&live.sockets, hello);
        }
        if !std::mem::replace(&mut self.live.borrow_mut().running, true) {
            spawn_local(run(self.live.clone(), self.env.clone(), id));
        }
        Response::from_websocket(pair.client)
    }

    async fn websocket_message(&self, ws: WebSocket, message: WebSocketIncomingMessage) -> Result<()> {
        let live = &mut *self.live.borrow_mut();
        let socket = match ws.deserialize_attachment::<ConnId>()? {
            Some(id) => live.sockets.iter_mut().find(|s| s.id == id),
            None => None,
        };
        // A socket from before a restart: its game is gone, so it should join again.
        let Some(socket) = socket else { return ws.close(Some(4001), Some("restarted")) };
        socket.burst += 1;
        if socket.burst > FLOOD {
            return ws.close(Some(4002), Some("flood"));
        }
        if let (WebSocketIncomingMessage::Binary(bytes), Some(game)) = (message, live.game.as_mut()) {
            game.message(socket.id, &bytes);
        }
        Ok(())
    }

    async fn websocket_close(&self, ws: WebSocket, code: usize, _reason: String, _clean: bool) -> Result<()> {
        self.drop_socket(&ws);
        // 1005 and 1006 mean "no code" and may not be sent back.
        let code = if matches!(code, 1005 | 1006 | 1015) { 1000 } else { code as u16 };
        let _ = ws.close(Some(code), Some("bye"));
        Ok(())
    }

    async fn websocket_error(&self, ws: WebSocket, _error: Error) -> Result<()> {
        self.drop_socket(&ws);
        Ok(())
    }
}

impl Arena {
    fn drop_socket(&self, ws: &WebSocket) {
        let live = &mut *self.live.borrow_mut();
        if let Ok(Some(id)) = ws.deserialize_attachment::<ConnId>() {
            live.sockets.retain(|s| s.id != id);
            if let Some(game) = live.game.as_mut() {
                game.disconnect(id);
            }
        }
    }
}

fn send(sockets: &[Socket], out: Vec<Out>) {
    for o in out {
        for s in sockets.iter().filter(|s| o.to.is_none_or(|to| to == s.id)) {
            // A socket that can't be written to is about to report its own close.
            let _ = match &o.data {
                Data::Text(t) => s.ws.send_with_str(t),
                Data::Binary(b) => s.ws.send_with_bytes(b),
                Data::Close(why) => s.ws.close(Some(4000), Some(why)),
            };
        }
    }
}

/// The clock: a steady 20 Hz that makes up for late timers, and stops when nobody is left.
async fn run(live: Rc<RefCell<Live>>, env: Env, id: String) {
    let now = || Date::now().as_millis() as f64;
    let mut next = now() + TICK_MS;
    let (mut people, mut reported) = (usize::MAX, 0.0);
    loop {
        Delay::from(Duration::from_millis((next - now()).max(0.0) as u64)).await;
        next += TICK_MS;
        if now() - next > 5.0 * TICK_MS {
            next = now();
        }
        let count = {
            let live = &mut *live.borrow_mut();
            let Some(game) = live.game.as_mut() else { break };
            let out = game.tick();
            let count = game.people();
            for s in &mut live.sockets {
                s.burst = 0;
            }
            send(&live.sockets, out);
            if count == 0 {
                live.game = None;
                live.running = false;
            }
            count
        };
        if count != people || now() - reported > 60_000.0 {
            (people, reported) = (count, now());
            let (env, id) = (env.clone(), id.clone());
            spawn_local(async move {
                if let Err(e) = report(&env, &id, count).await {
                    console_error!("report: {e}");
                }
            });
        }
        if count == 0 {
            break;
        }
    }
}

async fn report(env: &Env, id: &str, people: usize) -> Result<()> {
    let Some(region) = arena_region(id) else { return Ok(()) };
    let lobby = env.durable_object("LOBBY")?.get_by_name_with_location_hint(region, region)?;
    lobby.fetch_with_str(&format!("https://lobby/report?id={id}&people={people}")).await?;
    Ok(())
}
