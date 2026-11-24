// 职责：页面内取副本并调用纯函数；本文件不做：不清洗、不组装载荷、不发请求。
(() => {
  try {
    const url = normalizeUrl(location.href);
    if (!url.ok) return { ok: false, code: "bad_scheme" };
    const cleaned = sanitize(document.documentElement.cloneNode(true));
    if (!cleaned.html.trim()) return { ok: false, code: "no_content" };
    const { bytes } = buildBody(url.url, cleaned.html);
    return { ok: true, url: url.url, html: cleaned.html, stats: { deleted: cleaned.deleted, blanked: cleaned.blanked, bytes } };
  } catch {
    return { ok: false, code: "extract_failed" };
  }
})();