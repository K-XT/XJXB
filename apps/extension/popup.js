// 职责：手势发起与 6 态渲染；本文件不做：不直接投递、不读 token、不发请求。
const portInput = document.getElementById("port"), tokenInput = document.getElementById("token");
const notice = document.getElementById("fail"), captureButton = document.getElementById("capture");
function render(state) {
  document.querySelectorAll("[data-state]").forEach((n) => n.classList.toggle("on", n.dataset.state === state));
  captureButton.disabled = state === "extracting" || state === "sending";
}
async function saveChannel(event) {
  event.preventDefault();
  const port = validatePort(portInput.value);
  if (!port.ok) { notice.textContent = "N-01"; render("failed"); return; }
  const token = tokenInput.value; portInput.value = ""; tokenInput.value = "";
  await chrome.storage.session.remove("sc.channel");
  await chrome.storage.session.set({ "sc.channel": { mode: "smoke", port: port.port, token } });
  render("ready");
}
async function capture() {
  render("extracting");
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  render("sending");
  const reply = await chrome.runtime.sendMessage({ type: "sc.capture", tabId: tab.id });
  const ok = reply && reply.ok;
  notice.textContent = ok ? "" : (reply ? reply.notice.text : "N-09");
  if (ok) document.getElementById("ok").textContent = `已收录，共 ${reply.bytes} 字节`;
  render(ok ? "success" : "failed");
}
document.getElementById("save").addEventListener("click", saveChannel);
captureButton.addEventListener("click", capture);
render("idle");