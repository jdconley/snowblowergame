//! One running game. All the rules are in snowblower-sim's `Arena`; this gives it sockets and a clock.
//! The clock only runs while someone is here (or expected back), so an empty arena costs nothing.

use crate::guard::MAX_MESSAGE;
use crate::sockets::{Homes, Pass, Sockets};
use crate::{ADDRESS, arena_region, query};
use snowblower_sim::arena::{Arena as Game, ConnId, Data, Out};
use snowblower_sim::config::TICK_HZ;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use worker::js_sys::{ArrayBuffer, JsString, Uint8Array};
use worker::worker_sys::web_sys;
use worker::*;

const TICK_MS: f64 = 1000.0 / TICK_HZ as f64;

#[wasm_bindgen]
extern "C" {
    /// 122 bits from the platform's secure generator.
    #[wasm_bindgen(js_namespace = crypto, js_name = randomUUID)]
    fn random_uuid() -> String;
}

/// 32 hex digits nobody can guess.
fn secret() -> String {
    random_uuid().replace('-', "")
}

struct Live {
    game: Option<Game>,
    sockets: Sockets<WebSocket>,
    running: bool,
}

#[durable_object(fetch)]
pub struct Arena {
    state: State,
    env: Env,
    live: Rc<RefCell<Live>>,
}

impl DurableObject for Arena {
    fn new(state: State, env: Env) -> Self {
        let live = Live { game: None, sockets: Sockets::new(secret()), running: false };
        Self { state, env, live: Rc::new(RefCell::new(live)) }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        let url = req.url()?;
        if url.path() == "/homes" {
            let live = &mut *self.live.borrow_mut();
            if let Some(home) = req.headers().get(ADDRESS)? {
                live.clear(&home);
            }
            return Response::from_json(&live.sockets.homes());
        }
        let id = query(&url, "id").unwrap_or_default();
        let name = query(&url, "n").and_then(|n| n.parse().ok()).unwrap_or(0);
        let resume = query(&url, "r");
        let home = req.headers().get(ADDRESS)?.unwrap_or_default();
        let pair = WebSocketPair::new()?;
        {
            let live = &mut *self.live.borrow_mut();
            let pass = live.sockets.next_pass();
            let seed = (js_sys::Math::random() * 9e15) as u64;
            let game = live.game.get_or_insert_with(|| Game::new(&id, seed));
            let Some(hello) = game.connect_at(pass.id, name, resume.as_deref(), secret(), crate::difficulty(&url))
            else {
                return Response::error("Full", 409);
            };
            self.state.accept_web_socket(&pair.server);
            pair.server.serialize_attachment(&pass)?;
            live.sockets.add(&pass, pair.server, home);
            live.send(hello);
        }
        if !std::mem::replace(&mut self.live.borrow_mut().running, true) {
            spawn_local(run(self.live.clone(), self.env.clone(), id));
        }
        Response::from_websocket(pair.client)
    }
}

/// The socket events, without the `worker` crate's wrapper: it copies a message whole before anyone can
/// look at its size, and one may be 32 MiB.
#[wasm_bindgen]
impl Arena {
    #[wasm_bindgen(js_name = webSocketMessage)]
    pub fn message(&self, ws: web_sys::WebSocket, message: JsValue) {
        let ws = WebSocket::from(ws);
        let live = &mut *self.live.borrow_mut();
        // A socket from before a restart: its game is gone, so it should join again.
        let Some(socket) = live.sockets.find(pass(&ws).as_ref()) else {
            let _ = ws.close(Some(4001), Some("restarted"));
            return;
        };
        let flood = !Sockets::hear(socket);
        if socket.closed {
            return;
        }
        let id = socket.id;
        let bytes = message.dyn_ref::<ArrayBuffer>().filter(|b| b.byte_length() <= MAX_MESSAGE);
        let small_text = message.dyn_ref::<JsString>().is_some_and(|t| t.length() <= MAX_MESSAGE);
        if flood {
            live.hang_up(id, 4002, "flood");
        } else if let Some(bytes) = bytes {
            if let Some(game) = live.game.as_mut() {
                game.message(id, &Uint8Array::new(bytes).to_vec());
            }
        } else if !small_text {
            live.hang_up(id, 1009, "too big");
        }
    }

    #[wasm_bindgen(js_name = webSocketClose)]
    pub fn closed(&self, ws: web_sys::WebSocket, code: u16) {
        let ws = WebSocket::from(ws);
        self.drop_socket(&ws);
        // 1005 and 1006 mean "no code" and may not be sent back.
        let code = if matches!(code, 1005 | 1006 | 1015) { 1000 } else { code };
        let _ = ws.close(Some(code), Some("bye"));
    }

    #[wasm_bindgen(js_name = webSocketError)]
    pub fn failed(&self, ws: web_sys::WebSocket) {
        self.drop_socket(&WebSocket::from(ws));
    }
}

impl Arena {
    fn drop_socket(&self, ws: &WebSocket) {
        let live = &mut *self.live.borrow_mut();
        if let Some(id) = live.sockets.remove(pass(ws).as_ref())
            && let Some(game) = live.game.as_mut()
        {
            game.disconnect(id);
        }
    }
}

fn pass(ws: &WebSocket) -> Option<Pass> {
    ws.deserialize_attachment().ok().flatten()
}

impl Live {
    fn send(&mut self, out: Vec<Out>) {
        for o in out {
            if let (Data::Close(why), Some(id)) = (&o.data, o.to) {
                self.hang_up(id, 4000, why);
                continue;
            }
            for s in self.sockets.open().filter(|s| o.to.is_none_or(|to| to == s.id)) {
                // A socket that can't be written to is about to report its own close.
                let _ = match &o.data {
                    Data::Text(t) => s.ws.send_with_str(t),
                    Data::Binary(b) => s.ws.send_with_bytes(b),
                    Data::Close(why) => s.ws.close(Some(4000), Some(why)),
                };
            }
        }
    }

    /// Lets go of an address's sockets that have gone quiet. Anyone still there joins again.
    fn clear(&mut self, home: &str) {
        for s in self.sockets.clear(home) {
            let _ = s.ws.close(Some(4001), Some("quiet"));
            if let Some(game) = self.game.as_mut() {
                game.disconnect(s.id);
            }
        }
    }

    /// Closes a socket and frees its seat now: the other end may never answer.
    fn hang_up(&mut self, id: ConnId, code: u16, why: &str) {
        if let Some(s) = self.sockets.open().find(|s| s.id == id) {
            s.closed = true;
            let _ = s.ws.close(Some(code), Some(why));
        }
        if let Some(game) = self.game.as_mut() {
            game.disconnect(id);
        }
    }
}

/// The clock: a steady 20 Hz that makes up for late timers, and stops when nobody is left.
async fn run(live: Rc<RefCell<Live>>, env: Env, id: String) {
    let now = || Date::now().as_millis() as f64;
    let mut next = now() + TICK_MS;
    let mut reported = 0.0;
    loop {
        Delay::from(Duration::from_millis((next - now()).max(0.0) as u64)).await;
        next += TICK_MS;
        if now() - next > 5.0 * TICK_MS {
            next = now();
        }
        let (count, homes) = {
            let live = &mut *live.borrow_mut();
            let Some(game) = live.game.as_mut() else { break };
            let before = game.people();
            let out = game.tick();
            live.sockets.tick();
            live.send(out);
            let count = live.game.as_ref().map_or(0, Game::people);
            if count == 0 {
                live.game = None;
                live.running = false;
            }
            let news = live.sockets.news() || count != before || now() - reported > 60_000.0;
            (count, news.then(|| live.sockets.homes()))
        };
        if let Some(homes) = homes {
            reported = now();
            let (env, id) = (env.clone(), id.clone());
            spawn_local(async move {
                if let Err(e) = report(&env, &id, count, &homes).await {
                    console_error!("report: {e}");
                }
            });
        }
        if count == 0 {
            break;
        }
    }
}

async fn report(env: &Env, id: &str, people: usize, homes: &Homes) -> Result<()> {
    let Some(region) = arena_region(id) else { return Ok(()) };
    let lobby = env.durable_object("LOBBY")?.get_by_name_with_location_hint(region, region)?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post).with_body(Some(serde_json::to_string(homes)?.into()));
    let url = format!("https://lobby/report?id={id}&people={people}");
    lobby.fetch_with_request(Request::new_with_init(&url, &init)?).await?;
    Ok(())
}
