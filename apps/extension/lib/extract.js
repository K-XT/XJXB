// 职责：网页清洗、URL 归一、载荷组装、端口校验与提示映射；本文件不做：不触碰 document、不访问 chrome 命名空间、不做正文判定、不发请求。
const REMOVE_TAGS = ["script", "style", "noscript", "template"];
const MAX_URL = 2048, MAX_BODY_BYTES = 5242880;
function dropComments(node, deleted) {
  for (const child of Array.from(node.childNodes || [])) {
    if (child.nodeType === 8) { deleted.comment += 1; child.remove(); }
    else dropComments(child, deleted);
  }
}
function sanitize(cloneRoot) {
  const deleted = { script: 0, style: 0, noscript: 0, template: 0, comment: 0 };
  for (const tag of REMOVE_TAGS) {
    for (const node of Array.from(cloneRoot.querySelectorAll(tag))) {
      deleted[tag] += 1;
      node.remove();
    }
  }
  dropComments(cloneRoot, deleted);
  const blanked = { src: 0, srcset: 0, href: 0 };
  for (const attr of ["src", "srcset", "href"]) {
    for (const node of Array.from(cloneRoot.querySelectorAll("[" + attr + "]"))) {
      if (!/^\s*data:/i.test(node.getAttribute(attr) || "")) continue;
      node.setAttribute(attr, "");
      blanked[attr] += 1;
    }
  }
  return { html: cloneRoot.outerHTML, deleted, blanked };
}
function normalizeUrl(href) {
  const raw = String(href || "").split("#")[0].trim();
  if (!raw) return { ok: false, code: "empty" };
  if (raw.length > MAX_URL) return { ok: false, code: "too_long" };
  if (/[\u0000-\u001f\u007f]/.test(raw)) return { ok: false, code: "control_char" };
  if (!/^https?:\/\//i.test(raw)) return { ok: false, code: "bad_scheme" };
  return { ok: true, url: raw };
}
function validatePort(value) {
  const text = String(value == null ? "" : value).trim();
  if (!/^\d+$/.test(text)) return { ok: false, code: "bad_port" };
  const port = Number(text);
  if (!Number.isInteger(port) || port < 1024 || port > 65535) return { ok: false, code: "bad_port" };
  return { ok: true, port };
}
function buildBody(url, html) {
  const body = JSON.stringify({ url, html });
  const bytes = new TextEncoder().encode(body).byteLength;
  return { body, bytes, tooLarge: bytes > MAX_BODY_BYTES };
}
const NOTICES = {
  "N-00": ["已收录", "done"],
  "N-01": ["请先配置端口与令牌", "configure"],
  // N-02 同时覆盖 401(token_invalid) 与网络类失败（spec EX-D-15），文案不能只写"令牌无效"，
  // 否则宿主未启动时会把用户引向错误的排查方向。
  "N-02": ["连接已失效，请确认宿主已启动后重新获取", "refetch-token"],
  "N-03": ["端口不合法", "configure"],
  "N-04": ["当前页不可收录", "none"],
  "N-05": ["等待页面加载", "wait"],
  "N-06": ["正在收录", "wait"],
  "N-07": ["未选择页面", "none"],
  "N-08": ["内容过大", "none"],
  "N-09": ["服务暂不可用", "later"],
  "N-10": ["来源被拒绝", "check-origin"],
  "N-11": ["请求过频或超时", "later"],
  "N-12": ["本地超时", "later"],
};
function notice(id) {
  const [text, next] = NOTICES[id];
  return { id, text, next };
}
function noticeOf(httpStatus, code, kind) {
  if (!httpStatus) return notice(kind === "timeout" ? "N-12" : "N-02");
  if (httpStatus === 202) return notice("N-00");
  if (httpStatus === 401) return notice("N-02");
  if (httpStatus === 403) return notice("N-10");
  if ([408, 429, 431].includes(httpStatus)) return notice("N-11");
  if (httpStatus === 413) return notice("N-08");
  return notice("N-09");
}
if (typeof module === "object" && module.exports) {
  module.exports = { sanitize, normalizeUrl, validatePort, buildBody, noticeOf, NOTICES };
}