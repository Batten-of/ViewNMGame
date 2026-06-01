/**
 * 从版本名称中提取 Minecraft 游戏版本号
 * "fabric-loader-0.19.2-1.21.1" → "1.21.1"
 * "1.21.1-forge-52.0.0" → "1.21.1"
 * "quilt-loader-0.26.2-1.21.4" → "1.21.4"
 * "1.21.1" → "1.21.1"
 */
export function extractGameVersion(name) {
  if (!name) return "";
  if (name.startsWith("fabric-loader-")) {
    const after = name.slice("fabric-loader-".length);
    const pos = after.lastIndexOf("-");
    return pos >= 0 ? after.slice(pos + 1) : after;
  }
  if (name.startsWith("quilt-loader-")) {
    const after = name.slice("quilt-loader-".length);
    const pos = after.lastIndexOf("-");
    return pos >= 0 ? after.slice(pos + 1) : after;
  }
  const forgePos = name.indexOf("-forge-");
  if (forgePos >= 0) return name.slice(0, forgePos);
  const neoPos = name.indexOf("-neoforge-");
  if (neoPos >= 0) return name.slice(0, neoPos);
  return name;
}

/**
 * 从版本名称检测模组加载器
 * "fabric-loader-0.19.2-1.21.1" → "fabric"
 * "1.21.1-forge-52.0.0" → "forge"
 * "1.21.1" → null
 */
export function detectLoader(name) {
  if (!name) return null;
  if (name.startsWith("fabric-loader-")) return "fabric";
  if (name.startsWith("quilt-loader-")) return "quilt";
  if (name.includes("-forge-")) return "forge";
  if (name.includes("-neoforge-")) return "neoforge";
  if (name.startsWith("neoforge-")) return "neoforge";
  return null;
}

/** 提取主版本号 "1.21.1" → "1.21" */
export function toMajorMinor(ver) {
  const parts = (ver || "").split(".");
  return parts.length >= 2 ? parts[0] + "." + parts[1] : ver;
}

/** 字节转可读大小 */
export function formatSize(bytes) {
  if (bytes >= 1073741824) return (bytes / 1073741824).toFixed(1) + " GB";
  if (bytes >= 1048576) return (bytes / 1048576).toFixed(1) + " MB";
  if (bytes >= 1024) return (bytes / 1024).toFixed(0) + " KB";
  return bytes + " B";
}

/** 下载量格式化 1000000 → "1M" */
export function formatDownloads(count) {
  if (count >= 1000000) return (count / 1000000).toFixed(1) + "M";
  if (count >= 1000) return (count / 1000).toFixed(0) + "k";
  return String(count);
}

/** 从分类列表中分离 loader 和功能分类 */
const LOADERS = new Set(["fabric", "forge", "quilt", "neoforge", "rift", "liteloader"]);
export function splitCategories(list) {
  const loaders = [];
  const funcs = [];
  for (const c of list || []) {
    if (LOADERS.has(c.toLowerCase())) loaders.push(c);
    else if (c) funcs.push(c);
  }
  return { loaders, funcs };
}
