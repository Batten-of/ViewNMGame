// ViewNM Signal Broker — REST API + WebSocket 中继 + 昵称索引 + 限流
const TTL_SEC = 300;
const relaySessions = new Map();

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    const path = url.pathname;

    const cors = { "Access-Control-Allow-Origin": "*", "Access-Control-Allow-Methods": "GET, POST, OPTIONS", "Access-Control-Allow-Headers": "Content-Type" };
    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: cors });

    // 限流: 同一 IP 1min 最多 20 次
    const clientIp = request.headers.get("cf-connecting-ip") || "unknown";
    const rateKey = `rate:${clientIp}`;
    const count = parseInt(await env.ROOMS.get(rateKey) || "0");
    if (count > 20) return new Response("rate limited", { status: 429 });
    await env.ROOMS.put(rateKey, String(count + 1), { expirationTtl: 60 });

    // WebSocket 中继
    if (path.startsWith("/relay/")) {
      const roomId = path.slice(7);
      const role = url.searchParams.get("peer") || "guest";
      if (request.headers.get("Upgrade") !== "websocket") return new Response("expected websocket", { status: 426 });
      const pair = new WebSocketPair();
      const [client, server] = Object.values(pair);
      server.accept();
      if (!relaySessions.has(roomId)) relaySessions.set(roomId, { host: null, guest: null });
      const room = relaySessions.get(roomId);
      room[role] = server;
      const cleanupTimer = setTimeout(() => { try { server.close(1000, "timeout"); } catch (_) {} if (room.host?.readyState !== 1 && room.guest?.readyState !== 1) relaySessions.delete(roomId); }, TTL_SEC * 1000);
      server.addEventListener("message", (event) => {
        const peer = role === "host" ? room.guest : room.host;
        if (peer?.readyState === 1) { try { peer.send(event.data); } catch (_) {} clearTimeout(cleanupTimer); }
      });
      server.addEventListener("close", () => { room[role] = null; if (!room.host && !room.guest) relaySessions.delete(roomId); });
      server.addEventListener("error", () => { room[role] = null; });
      return new Response(null, { status: 101, webSocket: client });
    }

    try {
      switch (path) {
        case "/create": {
          const { room_id, password_hash, peer_id, multiaddr, nat_type, nick } = await request.json();
          if (!room_id || !peer_id) return json({ ok: false, error: "missing fields" }, 400, cors);
          const code = room_id.slice(-6);
          const hostNick = (nick || peer_id).slice(0, 6);
          const room = { room_id, code, password_hash: password_hash || null, host: { peer_id, multiaddr, nat_type, nick: hostNick }, members: [{ peer_id, nick: hostNick, joined_at: Date.now() }], created_at: Date.now(), heartbeat_at: Date.now() };
          await env.ROOMS.put(room_id, JSON.stringify(room), { expirationTtl: TTL_SEC });
          await env.ROOMS.put(`code:${code}`, room_id, { expirationTtl: TTL_SEC });
          await env.ROOMS.put(`nick:${hostNick}`, room_id, { expirationTtl: TTL_SEC });
          return json({ ok: true, room_code: code, nick: hostNick }, 200, cors);
        }
        case "/find-by-nick": {
          const { nick } = await request.json();
          if (!nick) return json({ ok: false, error: "missing nick" }, 400, cors);
          const roomId = await env.ROOMS.get(`nick:${nick}`);
          if (!roomId) return json({ ok: false }, 404, cors);
          const raw = await env.ROOMS.get(roomId);
          if (!raw) return json({ ok: false }, 404, cors);
          const room = JSON.parse(raw);
          return json({ ok: true, room_id: roomId, host_nick: room.host?.nick || nick, has_password: !!room.password_hash }, 200, cors);
        }
        case "/join": {
          const { room_id_or_code, password } = await request.json();
          if (!room_id_or_code) return json({ ok: false }, 400, cors);
          let roomId = room_id_or_code;
          if (!roomId.startsWith("room-")) roomId = await env.ROOMS.get(`code:${roomId}`) || await env.ROOMS.get(`nick:${roomId}`);
          if (!roomId) return json({ ok: false, error: "not found" }, 404, cors);
          const raw = await env.ROOMS.get(roomId);
          if (!raw) return json({ ok: false, error: "expired" }, 404, cors);
          const room = JSON.parse(raw);
          if (room.password_hash && room.password_hash !== password) return json({ ok: false, error: "wrong password" }, 403, cors);
          return json({ ok: true, host: room.host, member_count: room.members.length, room_id: roomId, code: room.code, has_password: !!room.password_hash }, 200, cors);
        }
        case "/heartbeat": {
          const { room_id } = await request.json();
          const raw = await env.ROOMS.get(room_id);
          if (!raw) return json({ ok: false }, 404, cors);
          const room = JSON.parse(raw);
          room.heartbeat_at = Date.now();
          await env.ROOMS.put(room_id, JSON.stringify(room), { expirationTtl: TTL_SEC });
          return json({ ok: true }, 200, cors);
        }
        case "/destroy": {
          const { room_id } = await request.json();
          const raw = await env.ROOMS.get(room_id);
          if (raw) { const room = JSON.parse(raw); await env.ROOMS.delete(room_id); await env.ROOMS.delete(`code:${room.code}`); }
          relaySessions.delete(room_id);
          return json({ ok: true }, 200, cors);
        }
        case "/health": return json({ ok: true }, 200, cors);
        default: return json({ ok: false }, 404, cors);
      }
    } catch (e) { return json({ ok: false, error: e.message }, 500, cors); }
  },
};

const json = (data, status, headers) => new Response(JSON.stringify(data), { status, headers: { "Content-Type": "application/json", ...(headers||{}) } });
