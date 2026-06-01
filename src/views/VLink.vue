<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAppStore } from "../stores/index";
import { LinkIcon, UserGroupIcon, PlayIcon, StopIcon, XMarkIcon, ClipboardIcon, ArrowRightIcon } from "@heroicons/vue/24/outline";

const store = useAppStore();
const nick = ref("");
const appDir = ref("");
const viewState = ref("idle");
const roomCard = ref(null);
const createPassword = ref("");
const joinCode = ref("");
const joinPassword = ref("");
const mcPort = ref("25565");
const tunnelActive = ref(false);

async function loadNick() {
  appDir.value = await invoke("get_default_install_dir");
  nick.value = await invoke("get_or_create_nickname", { appDir: appDir.value });
  try {
    const session = await invoke("load_vlink_session", { appDir: appDir.value });
    const resp = await invoke("join_room", { roomCode: session.room_id, password: null });
    if (resp && resp.role) {
      roomCard.value = { ...resp, nick: nick.value, code: resp.code || session.code || "" };
      viewState.value = "connected";
    }
  } catch (_) {}
}

async function createRoom() {
  try {
    const resp = await invoke("create_room", { password: createPassword.value || null });
    roomCard.value = { room_id: resp.room_id, code: resp.room_code || "", role: "host", nick: nick.value, member_count: 1 };
    viewState.value = "waiting";
    await invoke("save_vlink_session", { appDir: appDir.value, session: { room_id: resp.room_id, code: resp.room_code || "", role: "host", nick: nick.value } });
  } catch (e) { store.toastError("创建失败: " + e); }
}

async function joinRoom() {
  try {
    const resp = await invoke("join_room", { roomCode: joinCode.value.trim(), password: joinPassword.value || null });
    roomCard.value = { ...resp, nick: nick.value, code: joinCode.value.trim() };
    viewState.value = "connected";
    await invoke("save_vlink_session", { appDir: appDir.value, session: { room_id: resp.room_id, code: joinCode.value.trim(), role: resp.role || "guest", nick: nick.value } });
  } catch (e) { store.toastError("加入失败: " + e); }
}

async function leaveRoom() {
  try {
    await invoke("leave_room");
    await invoke("clear_vlink_session", { appDir: appDir.value });
    roomCard.value = null; viewState.value = "idle"; tunnelActive.value = false;
  } catch (e) { store.toastError("离开失败: " + e); }
}

async function destroyRoom() {
  if (!confirm("确定销毁房间？")) return;
  try {
    await invoke("destroy_room", { roomId: roomCard.value.room_id });
    await invoke("clear_vlink_session", { appDir: appDir.value });
    roomCard.value = null; viewState.value = "idle"; tunnelActive.value = false;
  } catch (e) { store.toastError("销毁失败: " + e); }
}

async function startTunnel() {
  if (!roomCard.value) return;
  try {
    const role = roomCard.value.role || "guest";
    const port = parseInt(mcPort.value) || 25565;
    await invoke("start_game_tunnel", { role, roomId: roomCard.value.room_id, port });
    tunnelActive.value = true; viewState.value = "playing";
    store.toastSuccess(role === "host" ? `中继已启动, 端口: ${port}` : `中继已启动, 监听 localhost:${port}`);
  } catch (e) { store.toastError("隧道失败: " + e); }
}

function copyCode() { navigator.clipboard.writeText(roomCard.value?.code || ""); store.toastSuccess("已复制"); }
onMounted(loadNick);
</script>

<template>
  <div class="flex h-full flex-col p-6">
    <div class="flex items-center gap-3 mb-6">
      <LinkIcon class="h-6 w-6 text-accent-400" />
      <h1 class="text-xl font-bold text-heading">V-Link 联机</h1>
      <span class="rounded-full bg-elevated px-3 py-1 text-xs text-faded">👤 {{ nick }}</span>
    </div>

    <!-- Beta 提示 -->
    <div class="rounded-lg px-4 py-2 mb-4 text-xs text-center" style="background:#f59e0b22;color:#f59e0b;border:1px solid #f59e0b44">
      ⚠ V-Link 目前处于内测阶段，功能尚不稳定，不代表最终性能。请勿在生产环境依赖。
    </div>

    <div v-if="viewState === 'idle'" class="grid grid-cols-1 md:grid-cols-2 gap-6">
      <div class="rounded-xl bg-surface border border-edge p-6 space-y-4">
        <h2 class="text-lg font-bold text-heading flex items-center gap-2"><UserGroupIcon class="h-5 w-5 text-accent-400"/> 创建房间</h2>
        <input v-model="createPassword" type="text" placeholder="房间密码 (可选)" class="w-full rounded-lg bg-elevated text-heading placeholder:text-faded px-4 py-2 text-sm outline-none"/>
        <button @click="createRoom" class="w-full rounded-lg bg-accent-600 py-2.5 text-sm font-bold text-heading transition-all active:scale-95">创建房间</button>
      </div>
      <div class="rounded-xl bg-surface border border-edge p-6 space-y-4">
        <h2 class="text-lg font-bold text-heading flex items-center gap-2"><ArrowRightIcon class="h-5 w-5 text-accent-400"/> 加入房间</h2>
        <input v-model="joinCode" type="text" placeholder="输入昵称 / 短码 / 房间ID" class="w-full rounded-lg bg-elevated text-heading placeholder:text-faded px-4 py-2 text-sm outline-none"/>
        <input v-model="joinPassword" type="text" placeholder="房间密码 (如果需要)" class="w-full rounded-lg bg-elevated text-heading placeholder:text-faded px-4 py-2 text-sm outline-none"/>
        <button @click="joinRoom" :disabled="!joinCode" class="w-full rounded-lg py-2.5 text-sm font-bold text-heading transition-all active:scale-95 disabled:opacity-50" :style="{ background: '#22c55e' }">加入房间</button>
      </div>
    </div>

    <div v-if="roomCard" class="rounded-xl bg-surface border-2 mb-4 overflow-hidden" :style="{ borderColor: viewState === 'playing' ? '#22c55e' : viewState === 'waiting' ? '#f59e0b' : 'var(--accent-400)' }">
      <div class="px-6 py-4 flex items-center justify-between border-b border-edge">
        <div class="flex items-center gap-3"><span class="h-2.5 w-2.5 rounded-full" :style="{ background: viewState === 'playing' ? '#22c55e' : viewState === 'waiting' ? '#f59e0b' : 'var(--accent-400)' }"></span><span class="text-sm font-bold text-heading">{{ viewState === 'playing' ? '联机中' : viewState === 'waiting' ? '等待加入' : '已连接' }}</span></div>
        <div class="flex items-center gap-2"><span class="text-xs text-faded">短码: <b class="text-heading">{{ roomCard.code }}</b></span><button @click="copyCode" class="rounded p-1 text-faded hover:text-heading"><ClipboardIcon class="h-4 w-4"/></button></div>
      </div>
      <div class="px-6 py-4 grid grid-cols-2 gap-4 text-sm">
        <div><span class="text-faded">房间ID:</span> <span class="text-heading font-mono text-xs">{{ roomCard.room_id }}</span></div>
        <div><span class="text-faded">角色:</span> <span class="text-heading">{{ roomCard.role === 'host' ? '主机' : '访客' }}</span></div>
        <div><span class="text-faded">在线:</span> <span class="text-heading">{{ roomCard.member_count || 1 }} 人</span></div>
        <div><span class="text-faded">密码:</span> <span class="text-heading">{{ roomCard.has_password ? '已设置' : '无' }}</span></div>
      </div>
      <div class="px-6 pb-4 flex items-center gap-3 flex-wrap">
        <div class="flex items-center gap-2"><span class="text-xs text-faded">MC端口:</span><input v-model="mcPort" type="number" class="w-20 rounded-lg bg-elevated text-heading px-2 py-1 text-xs outline-none"/></div>
        <button v-if="!tunnelActive" @click="startTunnel" class="rounded-lg px-4 py-2 text-xs font-bold text-heading transition-all active:scale-95 flex items-center gap-1" :style="{ background: '#22c55e' }"><PlayIcon class="h-3.5 w-3.5"/>开始联机</button>
        <button v-else @click="tunnelActive=false" class="rounded-lg px-4 py-2 text-xs font-bold text-heading transition-all active:scale-95 bg-err/30 text-err flex items-center gap-1"><StopIcon class="h-3.5 w-3.5"/>停止联机</button>
        <button @click="leaveRoom" class="rounded-lg bg-elevated px-4 py-2 text-xs text-faded transition-all active:scale-95 flex items-center gap-1"><XMarkIcon class="h-3.5 w-3.5"/>离开</button>
        <button v-if="roomCard.role === 'host'" @click="destroyRoom" class="rounded-lg bg-err/20 px-4 py-2 text-xs text-err transition-all active:scale-95">销毁房间</button>
      </div>
    </div>

    <!-- 底部法律条款 -->
    <div class="mt-auto pt-6 border-t border-edge text-[10px] text-faded/60 space-y-3">
      <div>
        <span class="font-bold text-faded/80">用户行为守则：</span>
        禁止利用 V-Link 传播违法内容、恶意软件、侵犯他人隐私。禁止对他人进行网络攻击、骚扰或任何形式的滥用。违规者将被永久禁用联机功能。
      </div>
      <div>
        <span class="font-bold text-faded/80">隐私条款：</span>
        V-Link 联机过程中，您的 Minecraft 游戏数据通过加密隧道传输。Cloudflare Worker 中继仅转发加密流量，不存储游戏内容。房间创建者的昵称和房间短码存储在 Worker KV 中，5 分钟无心跳自动删除。我们不会收集您的 IP 地址、设备信息或个人身份信息用于任何商业目的。
      </div>
      <div>
        <span class="font-bold text-faded/80">信息收集与使用：</span>
        仅收集以下必要数据以提供联机服务：(1) 系统生成的随机昵称（6位，不可追溯至个人）；(2) 房间短码（临时标识，5分钟过期）；(3) 联机会话状态（仅存储在您本地设备，不进行云端同步）。所有数据仅用于建立和维持 P2P 联机连接，不进行用户画像、不分享至第三方。
      </div>
      <div class="text-center pt-2">
        ViewNM Studio © 2026 · V-Link 联机模块 v0.1-alpha
      </div>
    </div>
  </div>
</template>
