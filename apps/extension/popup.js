// 职责：手势发起与 6 态渲染；本文件不做：不直接投递、不读 token、不发请求。
const portInput = document.getElementById("port"), tokenInput = document.getElementById("token");
// 注意：不能命名为 notice —— lib/extract.js 已声明全局 function notice(id)，
// 同作用域声明 const notice 会触发 "Identifier 'notice' has already been declared"，
// 导致整份 popup.js 不执行（保存/收录按钮均无响应、所有 pane 不显示）。
const noticeEl = document.getElementById("fail"), captureButton = document.getElementById("capture");
function render(state) {
  document.querySelectorAll("[data-state]").forEach((n) => n.classList.toggle("on", n.dataset.state === state));
  captureButton.disabled = state === "extracting" || state === "sending";
}
async function saveChannel(event) {
  event.preventDefault();
  const port = validatePort(portInput.value);
  if (!port.ok) { noticeEl.textContent = NOTICES["N-01"][0]; render("failed"); return; }
  const token = tokenInput.value;
  try {
    await chrome.storage.session.remove("sc.channel");
    await chrome.storage.session.set({ "sc.channel": { mode: "smoke", port: port.port, token } });
  } catch {
    // storage.session 不可用或被拒时不能静默失败，否则界面毫无反馈。
    noticeEl.textContent = NOTICES["N-01"][0];
    render("failed");
    return;
  }
  portInput.value = ""; tokenInput.value = "";
  render("ready");
}
async function capture() {
  render("extracting");
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  render("sending");
  let reply = null;
  try {
    reply = await chrome.runtime.sendMessage({ type: "sc.capture", tabId: tab.id });
  } catch {
    reply = null;
  }
  const ok = reply && reply.ok;
  noticeEl.textContent = ok ? "" : (reply && reply.notice ? reply.notice.text : NOTICES["N-09"][0]);
  if (ok) document.getElementById("ok").textContent = `已收录，共 ${reply.bytes} 字节`;
  render(ok ? "success" : "failed");
}
document.getElementById("save").addEventListener("click", saveChannel);
captureButton.addEventListener("click", capture);
render("idle");