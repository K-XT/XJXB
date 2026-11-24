// 职责：读取一次性通道、注入主框架、单次投递并映射结果；本文件不做：不清洗 DOM、不渲染 UI、不使用 local/sync 存储。
importScripts("lib/extract.js");
function pick(id) {
  return { ok: false, notice: { id, text: NOTICES[id][0], next: NOTICES[id][1] } };
}
async function capture(tabId) {
  let channel = null;
  try {
    const stored = await chrome.storage.session.get("sc.channel");
    channel = stored["sc.channel"];
    await chrome.storage.session.remove("sc.channel");
  } catch {
    return pick("N-01");
  }
  if (!channel || !validatePort(channel.port).ok || !channel.token) return pick("N-01");
  let result = null;
  try {
    const injection = await chrome.scripting.executeScript({
      target: { tabId, frameIds: [0] },
      files: ["lib/extract.js", "content.js"],
      world: "ISOLATED",
    });
    result = injection[0] && injection[0].result;
  } catch (error) {
    return pick(String(error).includes("file://") ? "N-04" : "N-03");
  }
  if (!result || !result.ok) {
    return pick(result && result.code === "no_content" ? "N-06" : "N-03");
  }
  const built = buildBody(result.url, result.html);
  if (built.tooLarge) return pick("N-08");
  try {
    const response = await fetch(`http://127.0.0.1:${channel.port}/ingest`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json; charset=utf-8",
        "X-Ingest-Token": channel.token,
      },
      body: built.body,
      credentials: "omit",
      redirect: "error",
      signal: AbortSignal.timeout(12000),
    });
    if (response.status === 202 && JSON.parse(await response.text()).code === "ingest.accepted") {
      return { ok: true, notice: noticeOf(202, "", "http"), bytes: built.bytes };
    }
    return { ok: false, notice: noticeOf(response.status, "", "http") };
  } catch (error) {
    const kind = error && error.name === "TimeoutError" ? "timeout" : "network";
    return { ok: false, notice: noticeOf(0, "", kind) };
  }
}
chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (!message || message.type !== "sc.capture" || !Number.isInteger(message.tabId) || message.tabId <= 0) {
    return undefined;
  }
  capture(message.tabId).then(sendResponse);
  return true;
});