//! The game server: a Worker that seats people, a Lobby per part of the world that knows which arenas
//! have room, and an Arena per game that runs the simulation at 20 Hz. The web client is served from the
//! same Worker as static files (wrangler.jsonc).

mod arena;
mod guard;
mod lobby;
mod sockets;

use snowblower_sim::bots::Difficulty;
use worker::*;

/// Carries an address between the Worker, the lobby and the arenas.
const ADDRESS: &str = "X-Plowdown-Address";

/// Where an arena lives: Cloudflare's location hints. An arena's id starts with one.
const REGIONS: [&str; 9] = ["wnam", "enam", "sam", "weur", "eeur", "apac", "oc", "afr", "me"];

/// The nearest region to a request.
fn region(cf: Option<&Cf>) -> &'static str {
    let lon = cf.and_then(Cf::coordinates).map_or(0.0, |c| c.1);
    match cf.and_then(Cf::continent).as_deref() {
        Some("NA") if lon > -95.0 && lon != 0.0 => "enam",
        Some("SA") => "sam",
        Some("EU") if lon > 20.0 => "eeur",
        Some("EU") => "weur",
        Some("AS") if lon > 0.0 && lon < 60.0 => "me",
        Some("AS") => "apac",
        Some("OC") => "oc",
        Some("AF") => "afr",
        _ => "wnam",
    }
}

/// An arena id's region, if it is one of ours: `wnam-abcd`.
fn arena_region(id: &str) -> Option<&'static str> {
    let (r, code) = id.split_once('-')?;
    let fine = code.len() == 4 && code.bytes().all(|b| b.is_ascii_lowercase());
    REGIONS.into_iter().find(|&x| x == r).filter(|_| fine)
}

fn query(url: &Url, key: &str) -> Option<String> {
    url.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned()).filter(|v| !v.is_empty())
}

fn difficulty(url: &Url) -> Option<Difficulty> {
    Difficulty::from_level(query(url, "b")?.parse().ok()?)
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    match req.path().as_str() {
        "/healthz" => Response::from_json(&serde_json::json!({ "ok": true })),
        "/ws" => join(req, env).await,
        _ => Response::error("Not found", 404),
    }
}

/// `/ws?n=<name>&a=<arena>&r=<resume>&b=<bot level>`: finds a seat and hands the socket to its arena. `a` (an invite, or
/// the game you dropped out of) is a wish: if that arena is full or gone you get the best other one. A full
/// one still has the seat it's holding for you.
async fn join(req: Request, env: Env) -> Result<Response> {
    if req.headers().get("Upgrade")?.as_deref() != Some("websocket") {
        return Response::error("Expected a WebSocket", 426);
    }
    let address = req.headers().get("CF-Connecting-IP")?.map(|ip| guard::address(&ip));
    if let Some(a) = &address
        && !env.rate_limiter("JOINS")?.limit(a.clone()).await?.success
    {
        return Response::error("Slow down", 429);
    }
    let url = req.url()?;
    let bots = difficulty(&url);
    let opening = u8::from(bots.is_some_and(|d| d.level() <= 2));
    let wish = query(&url, "a").filter(|a| arena_region(a).is_some());
    let name: u16 = query(&url, "n").and_then(|n| n.parse().ok()).unwrap_or(0);
    let resume = query(&url, "r").filter(|r| r.len() == 32 && r.bytes().all(|b| b.is_ascii_hexdigit()));
    let home = wish.as_deref().and_then(arena_region).unwrap_or_else(|| region(req.cf()));
    let lobby = env.durable_object("LOBBY")?.get_by_name_with_location_hint(home, home)?;
    // The address goes in a header, because URLs end up in logs.
    let ask = |url: &str, upgrade: bool| {
        let headers = Headers::new();
        if let Some(a) = &address {
            headers.set(ADDRESS, a)?;
        }
        if upgrade {
            headers.set("Upgrade", "websocket")?;
        }
        let mut init = RequestInit::new();
        init.with_headers(headers);
        Request::new_with_init(url, &init)
    };
    let back = resume.is_some() as u8;
    let mut full = String::new();
    for _ in 0..3 {
        let wish = wish.as_deref().unwrap_or("");
        let pick = format!("https://lobby/pick?region={home}&wish={wish}&back={back}&full={full}&opening={opening}");
        let mut res = lobby.fetch_with_request(ask(&pick, false)?).await?;
        if res.status_code() == 429 {
            return turn_away();
        }
        let id = res.text().await?;
        let mut to = format!("https://arena/join?id={id}&n={name}");
        if let Some(d) = bots {
            to += &format!("&b={}", d.level());
        }
        if let Some(r) = &resume {
            to += &format!("&r={r}");
        }
        let stub = env.durable_object("ARENA")?.get_by_name_with_location_hint(&id, home)?;
        let res = stub.fetch_with_request(ask(&to, true)?).await?;
        if res.status_code() != 409 {
            return Ok(res);
        }
        full = id;
    }
    Response::error("Every arena is full", 503)
}

/// Too many sockets from one address. A page can't read why an upgrade was refused, so this one goes
/// through and then says so. Clients that don't know the code try again a few times, then give up.
fn turn_away() -> Result<Response> {
    let pair = WebSocketPair::new()?;
    pair.server.accept()?;
    pair.server.close(Some(4003), Some("crowded"))?;
    Response::from_websocket(pair.client)
}
