const appElement = document.getElementById("app");
const contentRoot = document.getElementById("contentRoot");
const treeRoot = document.getElementById("treeRoot");
const agentMessages = document.getElementById("agentMessages");
const modalRoot = document.getElementById("modalRoot");
const searchInput = document.getElementById("globalSearch");
const searchResults = document.getElementById("searchResults");
const fileInput = document.getElementById("fileInput");
const dropOverlay = document.getElementById("dropOverlay");
const agentInput = document.getElementById("agentInput");

const invoke = (command, args = {}) => {
  if (!window.__TAURI__ || !window.__TAURI__.core) {
    return Promise.reject(new Error("未检测到 Tauri 宿主，请从桌面应用启动。"));
  }
  return window.__TAURI__.core.invoke(command, args);
};

const state = {
  data: null,
  selectedNodeId: null,
  view: "knowledge",
  contentTab: "knowledge",
  treeFilter: "all",
  inboxFilter: "all",
  expanded: new Set(["fw-io", "fw-io-01", "fw-py", "fw-ee"]),
  treeOpen: true,
  agentOpen: true,
  agentBusy: false,
  agentIntent: "",
  agentRun: null,
  agentProgressTimer: null,
  llm: {
    baseUrl: "https://api.deepseek.com/v1",
    model: "deepseek-chat",
    configured: false,
  },
  workbuddy: {
    brokerUrl: "",
    model: "",
    connected: false,
    balanceAvailable: false,
    message: "通过自建 OAuth Broker 连接 WorkBuddy 账号。",
  },
  modelHealth: null,
  workbuddyProfile: null,
  workbuddyResult: null,
  workbuddyQr: null,
  workbuddyQrStatus: "",
  workbuddyQrTimer: null,
  workbuddyQrBusy: false,
  workbuddyModels: [],
  workbuddyExtractionBusy: false,
  workbuddySuggestedNodes: [],
  workbuddySuggestedPreviewId: null,
  responseStyleQuestionnaire: null,
  storage: null,
  styleQuiz: {
    index: 0,
    answers: {},
    result: null,
    returnToSettings: false,
    saving: false,
  },
  ingest: null,
  ingestPollBusy: false,
  ingestTimer: null,
  showReviewAnswer: false,
  rootShowAll: false,
  searchSequence: 0,
  searchTimer: null,
  messages: [
    {
      role: "assistant",
      initial: true,
      summary:
        "我可以直接使用当前本地知识树和来源资料。在线模型可用时可执行单 Agent 回答或多 Agent 分工汇总；未配置时仍可使用本地整理策略。",
    },
  ],
};

const ICONS = {
  "panel-left": '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/>',
  search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
  "calendar-check":
    '<path d="M8 2v4M16 2v4"/><rect width="18" height="18" x="3" y="4" rx="2"/><path d="M3 10h18M9 16l2 2 4-4"/>',
  bot: '<rect width="16" height="12" x="4" y="8" rx="2"/><path d="M9 12h.01M15 12h.01M12 2v6M8 20h8"/>',
  "sun-moon":
    '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.42 1.42M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.42 1.42"/>',
  plus: '<path d="M5 12h14M12 5v14"/>',
  inbox:
    '<path d="M22 12h-6l-2 3h-4l-2-3H2"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/>',
  "chevron-right": '<path d="m9 18 6-6-6-6"/>',
  "chevron-down": '<path d="m6 9 6 6 6-6"/>',
  sparkles:
    '<path d="m12 3-1.9 5.1L5 10l5.1 1.9L12 17l1.9-5.1L19 10l-5.1-1.9L12 3z"/><path d="M5 3v4M3 5h4M19 17v4M17 19h4"/>',
  "arrow-up": '<path d="m5 12 7-7 7 7M12 19V5"/>',
  "upload-cloud":
    '<path d="M12 13v8M8 17l4-4 4 4"/><path d="M20 16.7A5 5 0 0 0 18 7h-1.3A8 8 0 1 0 4 15.3"/>',
  "arrow-right": '<path d="M5 12h14M13 6l6 6-6 6"/>',
  "file-text":
    '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v5h5M8 13h8M8 17h6"/>',
  "folder-tree":
    '<path d="M20 10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 3h-4a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1z"/><path d="M20 21a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 14h-4a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1zM6 10v8"/>',
  link: '<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
  quote: '<path d="M3 21c3 0 7-1 7-8V5c0-1.25-.75-2-2-2H4c-1.25 0-2 .75-2 2v4c0 1.25.75 2 2 2h3c0 3-1 4-4 4v4zM14 21c3 0 7-1 7-8V5c0-1.25-.75-2-2-2h-4c-1.25 0-2 .75-2 2v4c0 1.25.75 2 2 2h3c0 3-1 4-4 4v4z"/>',
  target:
    '<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="6"/><circle cx="12" cy="12" r="2"/>',
  "check-circle": '<path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><path d="m9 11 3 3L22 4"/>',
  "alert-circle": '<circle cx="12" cy="12" r="10"/><path d="M12 8v4M12 16h.01"/>',
  info: '<circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/>',
  refresh:
    '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  shield: '<path d="M20 13c0 5-3.5 7.5-8 9-4.5-1.5-8-4-8-9V5l8-3 8 3z"/><path d="m9 12 2 2 4-4"/>',
  database:
    '<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14a9 3 0 0 0 18 0V5M3 12a9 3 0 0 0 18 0"/>',
  x: '<path d="M18 6 6 18M6 6l12 12"/>',
  eye: '<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  check: '<path d="m20 6-11 11-5-5"/>',
  star: '<path d="m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2-6.2 3.2L7 14.2 2 9.3l6.9-1L12 2z"/>',
  clock: '<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>',
  "git-branch":
    '<circle cx="6" cy="3" r="2"/><circle cx="18" cy="6" r="2"/><circle cx="6" cy="21" r="2"/><path d="M6 5v14M18 8a4 4 0 0 1-4 4H6"/>',
  "more-horizontal": '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
  settings:
    '<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.38a2 2 0 0 0-.73-2.73l-.15-.09a2 2 0 0 1-1-1.74v-.51a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
  pencil: '<path d="M17 3a2.85 2.85 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/><path d="m15 5 4 4"/>',
  download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>',
  "trash-2": '<path d="M3 6h18M8 6V4h8v2M19 6l-1 15H6L5 6M10 11v5M14 11v5"/>',
  move: '<path d="M5 9 2 12l3 3M9 5l3-3 3 3M15 19l-3 3-3-3M19 9l3 3-3 3M2 12h20M12 2v20"/>',
};

function icon(name, size = 18) {
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" aria-hidden="true">${ICONS[name] || ICONS.info}</svg>`;
}

function hydrateIcons(root = document) {
  root.querySelectorAll("[data-icon]").forEach((element) => {
    element.innerHTML = icon(element.dataset.icon, element.dataset.size || 18);
  });
}

function escapeHtml(value) {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

function truncate(value, length = 120) {
  const text = String(value ?? "");
  return text.length > length ? `${text.slice(0, length)}…` : text;
}

function normalize(value) {
  return String(value ?? "").toLowerCase();
}

function nodeById(id) {
  return state.data?.nodes.find((node) => node.id === id) || null;
}

function kpById(id) {
  return state.data?.knowledgePoints.find((kp) => kp.id === id) || null;
}

function sourceById(id) {
  return state.data?.sources.find((source) => source.id === id) || null;
}

function childrenOf(nodeId) {
  return (state.data?.nodes || [])
    .filter((node) => node.parentId === nodeId)
    .sort((left, right) => left.orderKey - right.orderKey || left.title.localeCompare(right.title));
}

function roots() {
  return (state.data?.nodes || [])
    .filter((node) => !node.parentId)
    .sort((left, right) => left.orderKey - right.orderKey);
}

function descendantIds(nodeId) {
  const ids = new Set([nodeId]);
  const visit = (parentId) => {
    childrenOf(parentId).forEach((child) => {
      ids.add(child.id);
      visit(child.id);
    });
  };
  visit(nodeId);
  return ids;
}

function ancestorsOf(nodeId) {
  const chain = [];
  let cursor = nodeById(nodeId);
  while (cursor) {
    chain.unshift(cursor);
    cursor = cursor.parentId ? nodeById(cursor.parentId) : null;
  }
  return chain;
}

function knowledgeForNode(nodeId) {
  const ids = descendantIds(nodeId);
  return state.data.knowledgePoints.filter((kp) => ids.has(kp.nodeId));
}

function sourceForKnowledge(kp) {
  return sourcesForKnowledge(kp)[0] || sourceById(kp.sourceId);
}

function sourcesForKnowledge(kp) {
  const links = (state.data?.kpSources || [])
    .filter((link) => link.kpId === kp.id)
    .sort((left, right) => {
      const primaryDelta =
        Number(right.relation === "primary") - Number(left.relation === "primary");
      if (primaryDelta) return primaryDelta;
      return left.createdAtMs - right.createdAtMs;
    });
  const sourceIds = links.length ? links.map((link) => link.sourceId) : [kp.sourceId];
  return [...new Set(sourceIds)]
    .map(sourceById)
    .filter(Boolean);
}

function typeMeta(type) {
  return {
    Concept: { label: "概念", symbol: "○" },
    Method: { label: "方法", symbol: "▷" },
    Case: { label: "案例", symbol: "□" },
    Tool: { label: "工具", symbol: "⬡" },
  }[type] || { label: "概念", symbol: "○" };
}

function difficultyLabel(difficulty) {
  return ["入门", "基础", "进阶", "高级", "专家"][Math.max(0, Math.min(4, difficulty - 1))];
}

function statusLabel(status) {
  if (status === "conflict") return "存在对立观点";
  if (status === "pending") return "待确认";
  if (status === "invalid") return "已标记错误";
  if (status === "deprecated") return "已过时";
  return "";
}

function candidateReady(candidate) {
  return candidate?.quality === "high" || candidate?.quality === "verified";
}

function candidateQualityMeta(candidate) {
  return {
    high: { label: "高质量", className: "success" },
    verified: { label: "已校验", className: "success" },
    needs_review: { label: "待修正", className: "warning" },
    low: { label: "低质量", className: "danger" },
    draft: { label: "规则草稿", className: "warning" },
  }[candidate?.quality] || { label: "待校对", className: "warning" };
}

function confidenceText(value, kind = "解析") {
  return Number(value) > 0 ? `${kind}置信度 ${Number(value)}%` : `${kind}置信度未提供`;
}

function selectedNode() {
  return nodeById(state.selectedNodeId) || state.data?.nodes[0] || null;
}

async function boot() {
  restorePreferences();
  bindEvents();
  renderLoading();
  try {
    await refresh(false);
    await refreshLlmConfig();
    await refreshWorkBuddyStatus();
    void refreshModelHealth();
    await refreshIngestStatus();
    await refreshStorageStatus();
    startIngestPolling();
    if (state.storage?.writeBlocked) openStorageRecovery();
    await maybeOpenStyleOnboarding();
  } catch (error) {
    renderFatal(error);
  }
}

async function refresh(preserveSelection = true) {
  const snapshot = await invoke("bootstrap");
  state.data = snapshot;
  if (!preserveSelection || !nodeById(state.selectedNodeId)) {
    state.selectedNodeId = snapshot.selectedNodeId;
  }
  if (state.view === "knowledge") {
    ancestorsOf(state.selectedNodeId).forEach((node) => state.expanded.add(node.id));
  }
  renderAll();
}

async function refreshLlmConfig() {
  try {
    state.llm = await invoke("llm_config_get");
  } catch (error) {
    state.llm = {
      baseUrl: "https://api.deepseek.com/v1",
      model: "deepseek-chat",
      configured: false,
      error: formatError(error),
    };
  }
  if (state.data) renderAll();
}

async function refreshWorkBuddyStatus() {
  try {
    state.workbuddy = await invoke("workbuddy_status");
    if (!state.workbuddy.connected) {
      state.workbuddyProfile = null;
      state.workbuddyModels = [];
    }
  } catch (error) {
    state.workbuddy = {
      brokerUrl: "",
      model: "",
      connected: false,
      balanceAvailable: false,
      message: `WorkBuddy 状态读取失败：${formatError(error)}`,
    };
    state.workbuddyProfile = null;
  }
  if (state.data) renderAll();
}

async function refreshModelHealth() {
  if (state.modelHealth) {
    state.modelHealth = { ...state.modelHealth, status: "checking" };
    if (state.data) renderAll();
  }
  try {
    state.modelHealth = await invoke("model_health");
  } catch (error) {
    state.modelHealth = {
      status: "invalid",
      provider: null,
      model: null,
      healthCheck: false,
      sessionValid: false,
      modelCatalogAvailable: false,
      errorCode: "model.health.failed",
      errorMessage: formatError(error),
      suggestedAction: "retry",
    };
  }
  if (state.data) renderAll();
}

function modelHealthLabel(health = state.modelHealth) {
  if (!health || health.status === "unconfigured") return "尚未配置模型";
  if (health.status === "checking") return "正在检查模型连接";
  if (health.status === "ready") {
    return `${health.provider === "workbuddy" ? "WorkBuddy" : "兼容 API"} · ${health.model || "模型可用"}`;
  }
  if (health.status === "invalid") return "模型配置失效，需要修复";
  return "已登录，模型暂不可用";
}

function restorePreferences() {
  const theme = localStorage.getItem("sc.theme");
  if (theme === "dark" || theme === "light") {
    document.documentElement.dataset.theme = theme;
  } else if (window.matchMedia("(prefers-color-scheme: dark)").matches) {
    document.documentElement.dataset.theme = "dark";
  }
  if (localStorage.getItem("sc.treeClosed") === "1") {
    state.treeOpen = false;
  }
  if (localStorage.getItem("sc.agentClosed") === "1") {
    state.agentOpen = false;
  }
  hydrateIcons();
}

function bindEvents() {
  document.getElementById("themeToggle").addEventListener("click", toggleTheme);
  document.getElementById("toggleTree").addEventListener("click", () => {
    state.treeOpen = !state.treeOpen;
    applyPanelState();
    localStorage.setItem("sc.treeClosed", state.treeOpen ? "0" : "1");
  });
  document.getElementById("toggleAgent").addEventListener("click", () => {
    state.agentOpen = true;
    applyPanelState();
    localStorage.setItem("sc.agentClosed", "0");
  });
  document.getElementById("collapseAgent").addEventListener("click", () => {
    state.agentOpen = false;
    applyPanelState();
    localStorage.setItem("sc.agentClosed", "1");
  });
  fileInput.addEventListener("change", () => {
    handleFiles(fileInput.files);
    fileInput.value = "";
  });
  document.getElementById("agentForm").addEventListener("submit", submitAgent);
  agentInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      document.getElementById("agentForm").requestSubmit();
    }
  });
  agentInput.addEventListener("input", () => {
    state.agentIntent = "";
    agentInput.style.height = "auto";
    agentInput.style.height = `${Math.min(agentInput.scrollHeight, 130)}px`;
  });
  searchInput.addEventListener("input", () => {
    if (state.searchTimer) window.clearTimeout(state.searchTimer);
    if (!searchInput.value.trim()) {
      searchResults.hidden = true;
      searchResults.innerHTML = "";
      return;
    }
    searchResults.hidden = false;
    searchResults.innerHTML = `<div class="tree-empty">正在搜索…</div>`;
    state.searchTimer = window.setTimeout(() => {
      state.searchTimer = null;
      void renderSearch();
    }, 300);
  });
  searchInput.addEventListener("focus", () => {
    if (searchInput.value.trim()) void renderSearch();
  });
  document.addEventListener("click", handleDelegatedClick);
  document.addEventListener("change", handleDelegatedChange);
  document.addEventListener("error", handleOcrImageError, true);
  document.addEventListener("keydown", handleKeydown);
  treeRoot.addEventListener("keydown", handleTreeKeydown);
  treeRoot.addEventListener("dragstart", handleTreeDragStart);
  treeRoot.addEventListener("dragover", handleTreeDragOver);
  treeRoot.addEventListener("dragleave", handleTreeDragLeave);
  treeRoot.addEventListener("drop", handleTreeDrop);
  treeRoot.addEventListener("dragend", clearTreeDragState);
  void bindAgentProgressEvents();
  bindDragAndDrop();
}

async function bindAgentProgressEvents() {
  const listen = window.__TAURI__?.event?.listen;
  if (!listen) return;
  await listen("agent://progress", ({ payload }) => {
    if (!payload?.runId || !state.agentBusy) return;
    if (state.agentRun?.runId && state.agentRun.runId !== "pending" && state.agentRun.runId !== payload.runId) {
      return;
    }
    state.agentRun = {
      ...state.agentRun,
      ...payload,
      startedAtMs: Date.now() - Number(payload.elapsedMs || 0),
    };
    renderAgentMessages();
  });
}

function bindDragAndDrop() {
  let dragDepth = 0;
  window.addEventListener("dragenter", (event) => {
    if (!event.dataTransfer?.types?.includes("Files")) return;
    event.preventDefault();
    dragDepth += 1;
    dropOverlay.hidden = false;
  });
  window.addEventListener("dragover", (event) => {
    if (!event.dataTransfer?.types?.includes("Files")) return;
    event.preventDefault();
  });
  window.addEventListener("dragleave", (event) => {
    if (!event.dataTransfer?.types?.includes("Files")) return;
    event.preventDefault();
    dragDepth = Math.max(0, dragDepth - 1);
    if (dragDepth === 0) dropOverlay.hidden = true;
  });
  window.addEventListener("drop", (event) => {
    event.preventDefault();
    dragDepth = 0;
    dropOverlay.hidden = true;
    if (event.dataTransfer?.files?.length) handleFiles(event.dataTransfer.files);
  });
}

function toggleTheme() {
  const dark = document.documentElement.dataset.theme === "dark";
  document.documentElement.dataset.theme = dark ? "light" : "dark";
  localStorage.setItem("sc.theme", dark ? "light" : "dark");
}

function applyPanelState() {
  appElement.classList.toggle("tree-closed", !state.treeOpen);
  appElement.classList.toggle("agent-closed", !state.agentOpen);
  document.getElementById("toggleTree").setAttribute("aria-label", state.treeOpen ? "折叠知识树" : "展开知识树");
  document.getElementById("toggleAgent").setAttribute("aria-label", state.agentOpen ? "收起 Agent" : "显示 Agent");
}

function renderLoading() {
  contentRoot.innerHTML = `
    <div class="loading-shell">
      <div class="loading-card">
        <div class="skeleton-line medium"></div>
        <div class="skeleton-line short"></div>
        <div class="skeleton-line"></div>
        <div class="skeleton-line"></div>
        <div class="skeleton-line medium"></div>
      </div>
    </div>
  `;
}

function renderFatal(error) {
  contentRoot.innerHTML = `
    <div class="empty-state">
      <div class="empty-illustration">
        <span class="empty-ring"></span>
        <span class="empty-planet">${icon("alert-circle", 26)}</span>
      </div>
      <h2>桌面宿主没有正常响应</h2>
      <p>${escapeHtml(error?.message || error)}</p>
      <button class="button primary" data-action="retry-boot">${icon("refresh")}重试</button>
    </div>
  `;
}

function renderAll() {
  if (!state.data) return;
  document.getElementById("serviceMode").textContent = state.data.service.mode;
  document.getElementById("dueBadge").textContent = String(state.data.stats.dueCount);
  document.getElementById("inboxBadge").textContent = String(state.data.stats.inboxCount);
  document.getElementById("sourceCount").textContent = String(state.data.stats.sourceCount);
  document.getElementById("knowledgeCount").textContent = String(state.data.stats.knowledgeCount);
  document.getElementById("agentRuntimeStatus").textContent =
    state.modelHealth?.status === "ready"
      ? modelHealthLabel()
      : state.modelHealth
        ? modelHealthLabel()
        : state.llm.configured
          ? "兼容 API · 待检查"
          : "本地策略 · 未选择模型";
  document.getElementById("quickOrganizeLabel").textContent = state.data.previews.length
    ? "整理收件箱"
    : "分析已有知识";
  renderTree();
  renderContent();
  renderAgentMessages();
  applyPanelState();
}

async function refreshIngestStatus() {
  try {
    state.ingest = await invoke("ingest_status");
  } catch (error) {
    state.ingest = {
      running: false,
      ready: false,
      tokenActive: false,
      received: 0,
      lastError: formatError(error),
    };
  }
}

async function refreshStorageStatus() {
  try {
    state.storage = await invoke("storage_status");
  } catch (error) {
    state.storage = {
      ready: false,
      writeBlocked: true,
      backupCount: 0,
      error: `本地存储状态读取失败：${formatError(error)}`,
    };
  }
}

function startIngestPolling() {
  if (state.ingestTimer) window.clearInterval(state.ingestTimer);
  state.ingestTimer = window.setInterval(pollIngest, 1400);
}

async function pollIngest() {
  if (state.ingestPollBusy || !state.data) return;
  state.ingestPollBusy = true;
  try {
    const response = await invoke("ingest_poll");
    state.ingest = response.status;
    if (response.error) {
      showToast(response.error, "error");
    }
    if ((response.error || response.preview) && document.querySelector("#statusTitle")) {
      openStatus();
    }
    if (response.preview) {
      state.data = response.snapshot;
      renderAll();
      const preview = response.preview;
      showToast(`已从浏览器收录《${preview.title}》`, "success");
      if (document.hasFocus() && !modalRoot.innerHTML) {
        openPreview(preview.id);
      }
    }
  } catch (error) {
    showToast(formatError(error), "error");
  } finally {
    state.ingestPollBusy = false;
  }
}

function renderTree() {
  const validIds = visibleTreeIds();
  const rendered = roots()
    .filter((node) => validIds.has(node.id))
    .map((node) => renderTreeNode(node, 0, validIds))
    .join("");
  treeRoot.innerHTML =
    rendered ||
    `<div class="tree-empty">当前筛选条件下没有节点<br>切回“全部”查看完整知识树</div>`;
  void renderSearch();
}

function visibleTreeIds() {
  if (state.treeFilter === "all") {
    return new Set(state.data.nodes.map((node) => node.id));
  }
  const dueKpIds = new Set(state.data.reviews.filter((review) => review.due).map((review) => review.kpId));
  const matching = new Set();
  state.data.nodes.forEach((node) => {
    const nodeKnowledge = state.data.knowledgePoints.filter((kp) => kp.nodeId === node.id);
    const relevant =
      state.treeFilter === "gap"
        ? node.gap
        : nodeKnowledge.some((kp) => dueKpIds.has(kp.id));
    if (relevant) {
      ancestorsOf(node.id).forEach((parent) => matching.add(parent.id));
    }
  });
  return matching;
}

function renderTreeNode(node, depth, validIds) {
  const children = childrenOf(node.id).filter((child) => validIds.has(child.id));
  const hasChildren = children.length > 0;
  const expanded = state.expanded.has(node.id);
  const selected = state.selectedNodeId === node.id;
  const count = node.kpCount;
  const arrow = hasChildren
    ? `<button class="tree-arrow ${expanded ? "expanded" : ""}" type="button" tabindex="-1" data-action="toggle-tree" data-node-id="${escapeHtml(node.id)}" aria-label="${expanded ? "收起" : "展开"} ${escapeHtml(node.title)}">${icon("chevron-right", 12)}</button>`
    : `<span class="tree-arrow placeholder">${icon("chevron-right", 12)}</span>`;
  const childMarkup =
    hasChildren && expanded
      ? `<div class="tree-children" style="--parent-depth:${depth}" role="group">${children
          .map((child) => renderTreeNode(child, depth + 1, validIds))
          .join("")}</div>`
      : "";
  return `
    <div class="tree-node" role="none">
      <div class="tree-row ${selected ? "selected" : ""}" style="--depth:${depth}" role="treeitem"
        tabindex="${selected ? "0" : "-1"}" aria-selected="${selected}" aria-expanded="${hasChildren ? expanded : "false"}"
        data-action="select-node" data-node-id="${escapeHtml(node.id)}" draggable="${node.parentId ? "true" : "false"}">
        ${arrow}
        ${node.gap ? '<span class="gap-dot" title="知识缺口"></span>' : ""}
        <span class="tree-title">${escapeHtml(node.title)}</span>
        ${count ? `<span class="tree-count">${count}</span>` : ""}
        <span class="mastery-bar" title="掌握度 ${node.mastery}%" aria-label="掌握度 ${node.mastery}%"><span style="--mastery:${node.mastery}"></span></span>
      </div>
      ${childMarkup}
    </div>
  `;
}

function renderContent() {
  if (state.view === "inbox") {
    renderInbox();
    return;
  }
  if (state.view === "review") {
    renderReview();
    return;
  }
  renderKnowledge();
}

function renderKnowledge() {
  const node = selectedNode();
  if (!node) {
    contentRoot.innerHTML = "";
    return;
  }
  if (node.id === "root-personal" && !state.rootShowAll) {
    renderLearningDashboard(node);
    return;
  }
  const breadcrumbs = ancestorsOf(node.id)
    .map(
      (item, index) =>
        `${index ? icon("chevron-right", 12) : ""}<button type="button" data-action="select-node" data-node-id="${escapeHtml(item.id)}">${escapeHtml(item.title)}</button>`,
    )
    .join("");
  const allKnowledge = knowledgeForNode(node.id);
  const directKnowledge = state.data.knowledgePoints.filter((kp) => kp.nodeId === node.id);
  const inboxCount = state.data.previews.length;
  const sourceIds = new Set(
    allKnowledge.flatMap((kp) => sourcesForKnowledge(kp).map((source) => source.id)),
  );
  const sources = state.data.sources.filter((source) => sourceIds.has(source.id));
  const gapMarkup = node.gap
    ? `<section class="gap-banner">
        <span>${icon("alert-circle")}</span>
        <div>
          <strong>这里有一条前置缺口</strong>
          <p>这个节点被其他知识点引用，但尚无独立内容。后续接入云模型后，可生成 2–3 条白名单来源进行补全。</p>
        </div>
      </section>`
    : "";
  contentRoot.innerHTML = `
    <nav class="breadcrumbs" aria-label="面包屑">${breadcrumbs}</nav>
    <header class="page-header">
      <div class="page-header-copy">
        <div class="page-kicker">${icon("folder-tree", 14)} ${node.gap ? "待补全节点" : "知识树节点"} · ${directKnowledge.length} 个直属知识点</div>
        <h1 class="page-title">${escapeHtml(node.title)}</h1>
        <p class="page-subtitle">${node.gap ? "补充前置内容后，Agent 会自动把相关知识重新对齐。" : "把分散内容沉淀为可检索、可复习、可回溯的知识单元。"}</p>
      </div>
      <div class="header-actions">
        <button class="button" type="button" data-action="import">${icon("inbox")}采集</button>
        <button class="button" type="button" data-action="export">${icon("download")}导出</button>
        <button class="icon-button" type="button" data-action="scan-gaps" aria-label="扫描知识缺口" title="扫描知识缺口">${icon("alert-circle")}</button>
        <button class="icon-button" type="button" data-action="node-menu" aria-label="管理当前节点" title="管理当前节点">${icon("more-horizontal")}</button>
        <button class="button primary" type="button" data-action="ask-organize" title="${inboxCount ? "整理收件箱中的待处理内容" : "使用多 Agent 分析并整理当前已有知识"}">${icon("sparkles")}${inboxCount ? "整理收件箱" : "分析已有知识"}</button>
      </div>
    </header>
    ${gapMarkup}
    <section class="metric-strip" aria-label="节点统计">
      <div class="metric">
        <div class="metric-label">${icon("target", 12)} 掌握度</div>
        <div class="metric-value mastery-value">${node.mastery}%</div>
        <div class="metric-foot">参考值，不用于评分</div>
      </div>
      <div class="metric">
        <div class="metric-label">${icon("check-circle", 12)} 知识点</div>
        <div class="metric-value">${allKnowledge.length}</div>
        <div class="metric-foot">当前分支累计</div>
      </div>
      <div class="metric">
        <div class="metric-label">${icon("link", 12)} 来源</div>
        <div class="metric-value">${sources.length}</div>
        <div class="metric-foot">均可追溯到引用片段</div>
      </div>
      <div class="metric">
        <div class="metric-label">${icon("git-branch", 12)} 子节点</div>
        <div class="metric-value">${node.childCount}</div>
        <div class="metric-foot">${node.gap ? "含 1 个待补全节点" : "结构已载入"}</div>
      </div>
    </section>
    <div class="section-bar">
      <div>
        <h2>${state.contentTab === "knowledge" ? "相关知识点" : "来源记录"}</h2>
        <p>${state.contentTab === "knowledge" ? "从当前节点及子分支汇总" : "每次采集都保留原始位置与引用"}</p>
      </div>
      <div class="section-actions">
        <button class="button" type="button" data-action="create-kp">${icon("plus")}新建知识点</button>
        <div class="segmented" role="tablist" aria-label="内容视图">
          <button class="${state.contentTab === "knowledge" ? "active" : ""}" type="button" data-content-tab="knowledge" role="tab" aria-selected="${state.contentTab === "knowledge"}">知识点</button>
          <button class="${state.contentTab === "sources" ? "active" : ""}" type="button" data-content-tab="sources" role="tab" aria-selected="${state.contentTab === "sources"}">来源</button>
        </div>
      </div>
    </div>
    ${state.contentTab === "knowledge" ? renderKnowledgeCards(allKnowledge) : renderSourceCards(sources)}
  `;
}

function renderLearningDashboard(node) {
  const due = state.data.reviews.filter((review) => review.due).length;
  const previews = state.data.previews;
  const reviewCandidates = previews.reduce(
    (sum, preview) =>
      sum +
      preview.candidates.filter((candidate) => !candidateReady(candidate)).length,
    0,
  );
  const ocrPages = previews.reduce(
    (sum, preview) =>
      sum +
      (preview.ocrPages || []).filter((page) => page.status !== "completed").length,
    0,
  );
  const recent = (state.data.operations || []).slice(-5).reverse();
  const children = state.data.nodes
    .filter((item) => item.parentId === node.id)
    .slice(0, 8)
    .map((item) => `
      <button class="knowledge-card" type="button" data-action="select-node" data-node-id="${escapeHtml(item.id)}">
        <div class="card-top">
          <span class="type-symbol">${icon("folder-tree", 14)}</span>
          <span class="card-title">${escapeHtml(item.title)}</span>
        </div>
        <p class="card-definition">${Number(item.kpCount || 0)} 个直属知识点 · ${Number(item.childCount || 0)} 个子节点</p>
      </button>
    `)
    .join("");
  contentRoot.innerHTML = `
    <div class="page-kicker">${icon("sparkles", 14)} LEARNING COMMAND CENTER</div>
    <header class="page-header">
      <div class="page-header-copy">
        <h1 class="page-title">学习决策中心</h1>
        <p class="page-subtitle">先处理到期复习、待校对资料和低质量内容，再进入完整知识树。</p>
      </div>
      <div class="header-actions">
        <button class="button primary" type="button" data-action="review">${icon("calendar-check")}开始今日复习</button>
        <button class="button" type="button" data-action="import">${icon("plus")}导入资料</button>
      </div>
    </header>
    <section class="metric-strip" aria-label="学习决策指标">
      <button class="metric metric-action" type="button" data-action="review">
        <div class="metric-label">${icon("calendar-check", 12)} 今日待复习</div>
        <div class="metric-value">${due}</div>
        <div class="metric-foot">按记忆风险排序</div>
      </button>
      <button class="metric metric-action" type="button" data-action="open-inbox">
        <div class="metric-label">${icon("inbox", 12)} 待整理资料</div>
        <div class="metric-value">${previews.length}</div>
        <div class="metric-foot">含 ${reviewCandidates} 条待修正候选</div>
      </button>
      <button class="metric metric-action" type="button" data-action="open-inbox">
        <div class="metric-label">${icon("file-text", 12)} OCR 待校对</div>
        <div class="metric-value">${ocrPages}</div>
        <div class="metric-foot">未提供置信度时强制校对</div>
      </button>
      <button class="metric metric-action" type="button" data-action="scan-gaps">
        <div class="metric-label">${icon("alert-circle", 12)} 结构缺口</div>
        <div class="metric-value">${state.data.nodes.filter((item) => item.gap).length}</div>
        <div class="metric-foot">查看扫描依据</div>
      </button>
    </section>
    <div class="section-bar">
      <div><h2>知识分支</h2><p>进入一个分支继续学习或整理</p></div>
      <button class="button" type="button" data-action="show-all-knowledge">查看全部知识点</button>
    </div>
    <div class="card-grid">${children || `<p class="source-excerpt">还没有子节点。</p>`}</div>
    <div class="section-bar">
      <div><h2>最近变更</h2><p>只展示最近 5 条本地操作</p></div>
    </div>
    <div class="source-list">
      ${recent.length ? recent.map((operation) => `<article class="source-card"><div><p class="source-excerpt">${escapeHtml(operation)}</p></div></article>`).join("") : `<p class="source-excerpt">还没有变更记录。</p>`}
    </div>
  `;
}

function renderKnowledgeCards(knowledge) {
  if (!knowledge.length) {
    return renderEmptyState({
      title: "这个分支还没有知识点",
      description: "导入一篇 PDF、Word、Markdown 或网页，再把解析出的候选知识点整理进来。",
      action: "import",
      actionLabel: "导入第一篇内容",
    });
  }
  return `<div class="card-grid">${knowledge
    .map((kp) => {
      const type = typeMeta(kp.kpType);
      const source = sourceForKnowledge(kp);
      const linkedSources = sourcesForKnowledge(kp);
      const status = statusLabel(kp.status);
      return `
        <button class="knowledge-card ${kp.status}" type="button" data-action="open-kp" data-kp-id="${escapeHtml(kp.id)}">
          <div class="card-top">
            <span class="type-symbol" aria-hidden="true">${type.symbol}</span>
            <span class="type-label">${type.label}</span>
            <span class="card-title">${escapeHtml(kp.canonicalName)}</span>
            ${status ? `<span class="${kp.status === "conflict" ? "conflict-pill" : "pending-pill"}">${status}</span>` : ""}
            <span class="difficulty">${difficultyLabel(kp.difficulty)}</span>
          </div>
          <p class="card-definition">${escapeHtml(kp.definition)}</p>
          <div class="card-footer">
            ${icon("link", 12)}
            <span>${linkedSources.length > 1 ? `${linkedSources.length} 个来源 · ` : ""}${escapeHtml(source?.title || "本地知识")}</span>
            <span class="dot-separator"></span>
            <span>${escapeHtml(nodeById(kp.nodeId)?.title || "未挂载")}</span>
            <span class="dot-separator"></span>
            <span>${escapeHtml(source?.format || "本地")}</span>
          </div>
        </button>
      `;
    })
    .join("")}</div>`;
}

function renderSourceCards(sources) {
  if (!sources.length) {
    return renderEmptyState({
      title: "还没有来源记录",
      description: "导入内容后，原文位置、作者、格式和置信度会一起保留。",
      action: "import",
      actionLabel: "开始采集",
    });
  }
  return `<div class="source-list">${sources
    .map(
      (source) => `
        <article class="source-card">
          <span class="source-format">${escapeHtml(source.format)}</span>
          <div>
            <h3 class="source-title">${escapeHtml(source.title)}</h3>
            <p class="source-excerpt">${escapeHtml(source.excerpt)}</p>
            <div class="source-meta">
              <span>${escapeHtml(source.platform)}</span>
              <span class="dot-separator"></span>
              <span>${escapeHtml(source.author)}</span>
              <span class="dot-separator"></span>
              <span>${escapeHtml(source.addedAt)}</span>
              <span class="dot-separator"></span>
              <span>置信度 ${source.confidence}%</span>
            </div>
          </div>
          <button class="source-link" type="button" data-action="open-source" data-source-id="${escapeHtml(source.id)}" aria-label="查看来源">${icon("eye")}</button>
        </article>
      `,
    )
    .join("")}</div>`;
}

function renderInbox() {
  const allPreviews = state.data.previews;
  const previews = allPreviews.filter(matchesInboxFilter);
  const filters = [
    ["all", "全部", allPreviews.length],
    ["high_quality", "高质量", allPreviews.filter(matchesInboxFilterWith("high_quality")).length],
    ["needs_review", "待修正", allPreviews.filter(matchesInboxFilterWith("needs_review")).length],
    ["no_candidates", "无候选", allPreviews.filter(matchesInboxFilterWith("no_candidates")).length],
    ["ocr_review", "OCR 待校对", allPreviews.filter(matchesInboxFilterWith("ocr_review")).length],
    ["duplicates", "疑似重复", allPreviews.filter(matchesInboxFilterWith("duplicates")).length],
  ];
  contentRoot.innerHTML = `
    <div class="page-kicker">${icon("inbox", 14)} COLLECTION INBOX</div>
    <header class="page-header">
      <div class="page-header-copy">
        <h1 class="page-title">采集收件箱</h1>
        <p class="page-subtitle">文件先经本地 Rust 解析器抽取正文与候选知识点，再确认挂载到知识树。</p>
      </div>
      <div class="header-actions">
        <button class="button primary" type="button" data-action="import">${icon("plus")}导入文件</button>
      </div>
    </header>
    <section class="drop-zone" data-action="import">
      <div class="drop-zone-icon">${icon("upload-cloud", 22)}</div>
      <h2>拖拽文件，或点击选择</h2>
      <p>HTML · Markdown · PDF · DOCX · PNG · JPG · WebP　单文件 ≤ 30 MB</p>
      <button class="button" type="button" data-action="import">${icon("file-text")}选择文件</button>
    </section>
    <div class="section-bar">
      <div>
        <h2>待整理内容</h2>
        <p>${allPreviews.length ? `${previews.length} / ${allPreviews.length} 篇符合当前筛选` : "当前没有待处理内容"}</p>
      </div>
    </div>
    <div class="inbox-filters" aria-label="收件箱筛选">
      ${filters
        .map(
          ([value, label, count]) => `<button class="filter-pill ${state.inboxFilter === value ? "active" : ""}" type="button"
            data-inbox-filter="${value}">${label} ${count}</button>`,
        )
        .join("")}
    </div>
    ${
      previews.length
        ? `<div class="inbox-list">${previews.map(renderPreviewCard).join("")}</div>`
        : renderEmptyState({
            title: "收件箱是空的",
            description: "可以从本地导入内容，也可以先把演示数据里的知识点挂载关系检查一遍。",
            action: "home",
            actionLabel: "回到知识树",
          })
    }
    <div class="section-bar">
      <div>
        <h2>最近来源</h2>
        <p>解析结果与原文位置保存在本地</p>
      </div>
    </div>
    ${renderSourceCards(state.data.sources.slice(-4).reverse())}
  `;
}

function matchesInboxFilter(preview) {
  return matchesInboxFilterWith(state.inboxFilter)(preview);
}

function matchesInboxFilterWith(filter) {
  return (preview) => {
    if (filter === "all") return true;
    if (filter === "high_quality") {
      return preview.candidates.some(candidateReady);
    }
    if (filter === "needs_review") {
      return preview.candidates.some((candidate) => !candidateReady(candidate));
    }
    if (filter === "no_candidates") {
      return !preview.candidates.length;
    }
    if (filter === "ocr_review") {
      return (preview.ocrBlocks || []).some(
        (block) => block.needsReview && !block.manuallyVerified,
      );
    }
    if (filter === "duplicates") {
      const keys = preview.candidates.map((candidate) =>
        normalizeCandidateKey(candidate.canonicalName),
      );
      return (
        preview.candidates.some((candidate) =>
          (candidate.signals || []).includes("near_duplicate_merged"),
        ) || new Set(keys).size < keys.length
      );
    }
    return true;
  };
}

function normalizeCandidateKey(value) {
  return String(value || "")
    .toLowerCase()
    .replace(/[{}\[\]()（）_\-.—…:：\s]/g, "");
}

function renderPreviewCard(preview) {
  return `
    <article class="preview-card">
      <div class="preview-card-head">
        <span class="preview-icon">${icon("file-text", 20)}</span>
        <div class="preview-card-copy">
          <h3>${escapeHtml(preview.title)}</h3>
          <p>${escapeHtml(preview.format)} · ${preview.blockCount} 块 · ${preview.charCount.toLocaleString()} 字符 · ${preview.candidates.length} 个候选</p>
        </div>
        <span class="chip ${Number(preview.confidence) > 0 ? "success" : ""}">${confidenceText(preview.confidence)}</span>
      </div>
      ${preview.parseStatus === "reviewing_ocr" || preview.ocrPages?.length
        ? `<div class="ocr-inline-status">OCR · ${preview.ocrPages?.length || 0} 页 · ${preview.ocrBlocks?.filter((block) => block.needsReview).length || 0} 个文本块待校对</div>`
        : ""}
      <p class="source-excerpt">${escapeHtml(preview.excerpt)}</p>
      <div class="preview-actions">
        <button class="button primary" type="button" data-action="open-preview" data-preview-id="${escapeHtml(preview.id)}">查看并入库</button>
        <button class="button ghost" type="button" data-action="remove-preview" data-preview-id="${escapeHtml(preview.id)}">移除</button>
      </div>
    </article>
  `;
}

function renderOcrReview(preview) {
  if (!preview.ocrPages?.length) return "";
  const pages = preview.ocrPages
    .map((page) => {
      const blocks = (preview.ocrBlocks || []).filter(
        (block) => Number(block.pageNumber) === Number(page.pageNumber),
      );
      const pending = blocks.filter((block) => block.needsReview && !block.manuallyVerified).length;
      return `
        <details class="ocr-page" ${pending ? "open" : ""}>
          <summary>
            <strong>第 ${page.pageNumber} 页</strong>
            <span>${pending ? `${pending} 块待校对` : "已校对"}</span>
            <span>${confidenceText(page.confidence, "OCR ")}</span>
          </summary>
          <div class="ocr-page-body">
            <div class="ocr-page-media">
              <img class="ocr-page-image" hidden data-preview-id="${escapeHtml(preview.id)}" data-page-number="${page.pageNumber}" alt="第 ${page.pageNumber} 页 OCR 原图">
              <div class="ocr-page-image-error" hidden>
                <strong>${icon("alert-circle", 15)} 原图加载失败</strong>
                <p>无法显示第 ${page.pageNumber} 页原图，OCR 文本仍可校对。</p>
                <button class="button compact" type="button" data-action="retry-ocr-image">${icon("refresh", 14)}重试加载</button>
              </div>
            </div>
            <div class="ocr-block-list">
              ${blocks.map((block) => `
                <div class="ocr-block ${block.needsReview ? "needs-review" : ""}">
                  <div class="ocr-block-meta">
                    <span>${escapeHtml(block.blockType || "paragraph")} · 顺序 ${block.readingOrder + 1}</span>
                    <span>${block.needsReview ? "需要校对" : "已校对"}</span>
                    ${block.bbox ? `<span>区域 ${Math.round(block.bbox.x)},${Math.round(block.bbox.y)}</span>` : ""}
                  </div>
                  <textarea data-ocr-block-id="${escapeHtml(block.id)}" data-preview-id="${escapeHtml(preview.id)}">${escapeHtml(block.text)}</textarea>
                  <div class="ocr-block-actions">
                    <button class="button compact" type="button" data-action="save-ocr-block"
                      data-preview-id="${escapeHtml(preview.id)}" data-block-id="${escapeHtml(block.id)}">保存并校对</button>
                  </div>
                </div>
              `).join("")}
            </div>
          </div>
          <button class="button compact" type="button" data-action="verify-ocr-page"
            data-preview-id="${escapeHtml(preview.id)}" data-page-number="${page.pageNumber}">
            ${pending ? "整页标记已校对" : "撤销整页校对"}
          </button>
        </details>
      `;
    })
    .join("");
  return `
    <section class="ocr-review-panel">
      <div class="section-bar" style="margin-top:0">
        <div>
          <h2>OCR 校对</h2>
          <p>Windows OCR 未提供置信度；低置信度按“需要校对”处理，不伪造百分比。</p>
        </div>
        <button class="button compact" type="button" data-action="retry-ocr" data-preview-id="${escapeHtml(preview.id)}">重新识别整份资料</button>
      </div>
      ${pages}
    </section>
  `;
}

function renderReview() {
  const dueReviews = state.data.reviews.filter((review) => review.due);
  const total = state.data.reviews.length;
  const completed = Math.max(0, total - dueReviews.length);
  const percent = total ? Math.round((completed / total) * 100) : 100;
  if (!dueReviews.length) {
    contentRoot.innerHTML = `
      <div class="review-shell">
        <div class="page-kicker">${icon("calendar-check", 14)} DAILY REVIEW</div>
        <header class="page-header">
          <div class="page-header-copy">
            <h1 class="page-title">今日复习</h1>
            <p class="page-subtitle">把当天的卡片清完即可，不需要追求一次记牢。</p>
          </div>
        </header>
        ${renderEmptyState({
          title: "今天的复习已经完成",
          description: "下一次复习会按评级自动排期。导入更多内容后，新的知识点会加入队列。",
          action: "home",
          actionLabel: "继续浏览知识树",
        })}
      </div>
    `;
    return;
  }
  const review = dueReviews[0];
  const kp = kpById(review.kpId);
  if (!kp) {
    review.due = false;
    renderReview();
    return;
  }
  const type = typeMeta(kp.kpType);
  const source = sourceForKnowledge(kp);
  contentRoot.innerHTML = `
    <div class="review-shell">
      <nav class="breadcrumbs"><button type="button" data-action="home">知识树</button>${icon("chevron-right", 12)}今日复习</nav>
      <header class="page-header">
        <div class="page-header-copy">
          <h1 class="page-title">今日复习</h1>
          <p class="page-subtitle">先回忆，再看答案。你的评级只影响下次出现时间。</p>
        </div>
      </header>
      <div class="review-progress">
        <div class="review-progress-copy">
          <strong>${completed} / ${total}</strong>
          <span>今日已完成</span>
        </div>
        <div class="progress-track" aria-label="复习进度 ${percent}%"><span style="width:${percent}%"></span></div>
      </div>
      <article class="flash-card">
        <div class="flash-card-top">
          <span class="chip">${type.label}</span>
          <span class="flash-index">CARD ${String(completed + 1).padStart(2, "0")}</span>
        </div>
        <div class="flash-front">
          <div>
            <div class="flash-type">${escapeHtml(source?.title || "本地知识")}</div>
            <h2 class="flash-question">${escapeHtml(kp.canonicalName)}</h2>
            <p class="flash-hint">${state.showReviewAnswer ? "对照下面的定义，检查自己是否遗漏关键点" : "先在脑中说出定义，再显示答案"}</p>
          </div>
        </div>
        ${
          state.showReviewAnswer
            ? `<div class="flash-answer">
                <div class="flash-answer-label">参考答案</div>
                <p>${escapeHtml(kp.definition)}</p>
              </div>
              <div class="rating-row">
                <button class="rating-button forgot" type="button" data-action="rate-review" data-rating="forgot"><strong>忘了</strong><small>明天再出现</small></button>
                <button class="rating-button fuzzy" type="button" data-action="rate-review" data-rating="fuzzy"><strong>有点印象</strong><small>间隔稍微拉长</small></button>
                <button class="rating-button easy" type="button" data-action="rate-review" data-rating="easy"><strong>很简单</strong><small>明显延长间隔</small></button>
              </div>`
            : `<div class="rating-row" style="grid-template-columns:1fr">
                <button class="rating-button easy" type="button" data-action="show-answer"><strong>显示答案</strong><small>空格键也可以</small></button>
              </div>`
        }
      </article>
    </div>
  `;
}

function renderEmptyState({ title, description, action, actionLabel }) {
  return `
    <div class="empty-state">
      <div class="empty-illustration">
        <span class="empty-ring"></span>
        <span class="empty-planet">${icon("sparkles", 26)}</span>
        <span class="empty-star one"></span>
        <span class="empty-star two"></span>
      </div>
      <h2>${escapeHtml(title)}</h2>
      <p>${escapeHtml(description)}</p>
      <button class="button primary" type="button" data-action="${escapeHtml(action)}">${escapeHtml(actionLabel)}</button>
    </div>
  `;
}

function renderAgentMessages() {
  const messages = state.messages
    .map((message) => {
      if (message.role === "user") {
        return `
          <div class="agent-message user">
            <div class="message-bubble"><p>${escapeHtml(message.text)}</p></div>
          </div>
        `;
      }
      if (message.initial) {
        return `
          <div class="agent-message">
            <span class="message-avatar">${icon("sparkles", 14)}</span>
            <div class="message-bubble">
              <p>${escapeHtml(message.summary)}</p>
            </div>
          </div>
        `;
      }
      const result = message.result;
      return `
        <div class="agent-message">
          <span class="message-avatar">${icon("sparkles", 14)}</span>
          <div class="message-bubble">
            <div class="agent-answer">${escapeHtml(result.summary)}</div>
            ${
              result.warnings?.length
                ? `<div class="agent-warning-list">${result.warnings.map((warning) => `<span>${escapeHtml(warning)}</span>`).join("")}</div>`
                : ""
            }
            ${
              result.plan?.length
                ? `<div class="agent-plan">
                    <div class="agent-plan-title">执行计划 · ${escapeHtml(result.state)}</div>
                    <ol>${result.plan
                      .map(
                        (step) =>
                          `<li>${step.role ? `<strong>${escapeHtml(step.role)}</strong> · ` : ""}${escapeHtml(step.intent)}</li>`,
                      )
                      .join("")}</ol>
                  </div>`
                : ""
            }
            ${
              result.steps?.length
                ? `<details class="agent-steps" open>
                    <summary>▸ Agent 执行轨迹 · ${result.steps.length} 步</summary>
                    <div class="step-list">
                      ${result.steps
                        .map(
                          (step) => `
                            <div class="agent-step">
                              <strong>${String(step.seq).padStart(2, "0")} · ${escapeHtml(step.toolLabel)}</strong>
                              <span>${escapeHtml(step.detail)}</span>
                            </div>
                          `,
                        )
                        .join("")}
                    </div>
                  </details>`
                : ""
            }
            ${
              result.canApply
                ? `<div class="apply-action"><button class="button primary" type="button" data-action="apply-agent" data-run-id="${escapeHtml(result.runId)}">${icon("check")}${escapeHtml(result.applyLabel)}</button></div>`
                : ""
            }
          </div>
        </div>
      `;
    })
    .join("");
  agentMessages.innerHTML =
    messages +
    (state.agentBusy
      ? `<div class="agent-message">
          <span class="message-avatar">${icon("sparkles", 14)}</span>
          <div class="message-bubble agent-progress-card" role="status" aria-live="polite">
            <div class="agent-progress-head">
              <strong>${escapeHtml(state.agentRun?.role || "协调员")}</strong>
              <span>${formatElapsed(state.agentRun?.elapsedMs || 0)}</span>
            </div>
            <p>${escapeHtml(state.agentRun?.label || "正在启动 Agent 任务")}</p>
            <div class="agent-progress-track" aria-hidden="true"><span></span></div>
            <button class="button compact agent-cancel" type="button" data-action="cancel-agent-run"
              aria-label="停止当前 Agent 任务"
              ${!state.agentRun?.runId || state.agentRun.runId === "pending" || state.agentRun.cancelRequested ? "disabled" : ""}>
              ${state.agentRun?.cancelRequested ? "正在停止…" : "停止任务"}
            </button>
          </div>
        </div>`
      : "");
  agentMessages.scrollTop = agentMessages.scrollHeight;
}

function formatElapsed(milliseconds) {
  const seconds = Math.max(0, Math.floor(Number(milliseconds || 0) / 1000));
  const minutes = Math.floor(seconds / 60);
  return `${String(minutes).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

async function renderSearch() {
  const rawQuery = searchInput.value.trim();
  const query = normalize(rawQuery);
  const sequence = ++state.searchSequence;
  if (!query || !state.data) {
    searchResults.hidden = true;
    searchResults.innerHTML = "";
    return;
  }
  const nodes = state.data.nodes
    .filter((node) => normalize(node.title).includes(query))
    .slice(0, 5);
  let knowledge = [];
  try {
    const result = await invoke("search_knowledge", { query: rawQuery });
    if (sequence !== state.searchSequence || searchInput.value.trim() !== rawQuery) return;
    knowledge = result.hits
      .map((hit) => kpById(hit.kpId))
      .filter(Boolean)
      .slice(0, 7);
  } catch (error) {
    if (sequence !== state.searchSequence) return;
    knowledge = state.data.knowledgePoints
      .filter((kp) => {
        const haystack = [
          kp.canonicalName,
          kp.definition,
          ...(kp.tags || []),
          ...(kp.aliases || []),
        ].join(" ");
        return normalize(haystack).includes(query);
      })
      .slice(0, 7);
  }
  const sources = state.data.sources
    .filter((source) => normalize(`${source.title} ${source.author} ${source.excerpt}`).includes(query))
    .slice(0, 3);
  const parts = [];
  if (knowledge.length) {
    parts.push(`<div class="search-section-label">知识点</div>`);
    parts.push(
      knowledge
        .map(
          (kp) => `
            <button class="search-result" type="button" data-action="search-kp" data-kp-id="${escapeHtml(kp.id)}">
              <span>${typeMeta(kp.kpType).symbol}</span>
              <span><strong>${escapeHtml(kp.canonicalName)}</strong><small>${escapeHtml(truncate(kp.definition, 64))}</small></span>
            </button>
          `,
        )
        .join(""),
    );
  }
  if (nodes.length) {
    parts.push(`<div class="search-section-label">知识树</div>`);
    parts.push(
      nodes
        .map(
          (node) => `
            <button class="search-result" type="button" data-action="search-node" data-node-id="${escapeHtml(node.id)}">
              <span>${icon("folder-tree", 14)}</span>
              <span><strong>${escapeHtml(node.title)}</strong><small>${node.kpCount} 个知识点 · ${node.childCount} 个子节点</small></span>
            </button>
          `,
        )
        .join(""),
    );
  }
  if (sources.length) {
    parts.push(`<div class="search-section-label">来源</div>`);
    parts.push(
      sources
        .map(
          (source) => `
            <button class="search-result" type="button" data-action="search-source" data-source-id="${escapeHtml(source.id)}">
              <span>${icon("file-text", 14)}</span>
              <span><strong>${escapeHtml(source.title)}</strong><small>${escapeHtml(source.format)} · ${escapeHtml(source.author)}</small></span>
            </button>
          `,
        )
        .join(""),
    );
  }
  searchResults.innerHTML = parts.length ? parts.join("") : `<div class="tree-empty">没有找到匹配内容</div>`;
  searchResults.hidden = false;
}

function handleDelegatedClick(event) {
  const actionElement = event.target.closest("[data-action]");
  const viewElement = event.target.closest("[data-view]");
  const tabElement = event.target.closest("[data-content-tab]");
  const filterElement = event.target.closest("[data-tree-filter]");
  const inboxFilterElement = event.target.closest("[data-inbox-filter]");
  const promptElement = event.target.closest("[data-prompt]");

  if (!event.target.closest(".search-area")) {
    state.searchSequence += 1;
    searchResults.hidden = true;
  }
  if (promptElement) {
    state.agentIntent = promptElement.dataset.intent || "";
    agentInput.value = promptElement.dataset.prompt;
    document.getElementById("agentForm").requestSubmit();
    return;
  }
  if (filterElement) {
    state.treeFilter = filterElement.dataset.treeFilter;
    document.querySelectorAll("[data-tree-filter]").forEach((button) => {
      button.classList.toggle("active", button === filterElement);
    });
    renderTree();
    return;
  }
  if (inboxFilterElement) {
    state.inboxFilter = inboxFilterElement.dataset.inboxFilter;
    renderInbox();
    return;
  }
  if (tabElement) {
    state.contentTab = tabElement.dataset.contentTab;
    renderKnowledge();
    return;
  }
  if (viewElement) {
    showView(viewElement.dataset.view);
    return;
  }
  if (!actionElement) return;
  const action = actionElement.dataset.action;
  if (action === "toggle-tree") {
    event.stopPropagation();
    const id = actionElement.dataset.nodeId;
    if (state.expanded.has(id)) state.expanded.delete(id);
    else state.expanded.add(id);
    renderTree();
    return;
  }
  if (action === "select-node" || action === "search-node") {
    selectNode(actionElement.dataset.nodeId);
    return;
  }
  if (action === "home" || action === "retry-boot") {
    if (action === "retry-boot") refresh(false).catch(renderFatal);
    else showView("knowledge");
    return;
  }
  if (action === "import") {
    openNativeImport();
    return;
  }
  if (action === "open-inbox") {
    showView("inbox");
    return;
  }
  if (action === "review") {
    showView("review");
    return;
  }
  if (action === "show-all-knowledge") {
    state.rootShowAll = true;
    renderKnowledge();
    document.getElementById("contentPane").scrollTop = 0;
    return;
  }
  if (action === "create-kp") {
    openCreateKnowledgePoint();
    return;
  }
  if (action === "save-kp") {
    saveKnowledgePoint();
    return;
  }
  if (action === "open-kp" || action === "search-kp") {
    openKnowledgeDetail(actionElement.dataset.kpId);
    return;
  }
  if (action === "edit-candidate") {
    openCandidateEditor(
      actionElement.dataset.previewId,
      actionElement.dataset.candidateId,
    );
    return;
  }
  if (action === "save-candidate") {
    void saveCandidateEditor();
    return;
  }
  if (action === "save-ocr-block") {
    void saveOcrBlock(
      actionElement.dataset.previewId,
      actionElement.dataset.blockId,
    );
    return;
  }
  if (action === "verify-ocr-page") {
    void verifyOcrPage(
      actionElement.dataset.previewId,
      Number(actionElement.dataset.pageNumber),
      actionElement.textContent.includes("撤销") ? false : true,
    );
    return;
  }
  if (action === "retry-ocr") {
    void retryOcr(actionElement.dataset.previewId);
    return;
  }
  if (action === "retry-ocr-image") {
    retryOcrImage(actionElement);
    return;
  }
  if (action === "edit-kp" || action === "mark-kp-invalid") {
    openKnowledgeEditor(actionElement.dataset.kpId, action === "mark-kp-invalid");
    return;
  }
  if (action === "save-kp-edit") {
    void saveKnowledgeEditor();
    return;
  }
  if (action === "split-kp") {
    openSplitKnowledgePoint(actionElement.dataset.kpId);
    return;
  }
  if (action === "add-split-part") {
    addSplitPart();
    return;
  }
  if (action === "save-split-kp") {
    void saveSplitKnowledgePoint();
    return;
  }
  if (action === "merge-kp") {
    openMergeKnowledgePoint(actionElement.dataset.kpId);
    return;
  }
  if (action === "save-merge-kp") {
    void saveMergeKnowledgePoint();
    return;
  }
  if (action === "restore-kp-revision") {
    void restoreKnowledgeRevision(actionElement.dataset.revisionId);
    return;
  }
  if (action === "open-node") {
    closeModal();
    selectNode(actionElement.dataset.nodeId);
    return;
  }
  if (action === "open-source" || action === "search-source") {
    openSourceDetail(actionElement.dataset.sourceId);
    return;
  }
  if (action === "show-answer") {
    state.showReviewAnswer = true;
    renderReview();
    return;
  }
  if (action === "rate-review") {
    rateReview(actionElement.dataset.rating);
    return;
  }
  if (action === "ask-organize") {
    if (!state.data.previews.length) {
      startExistingKnowledgeAnalysis();
      return;
    }
    const modeSelect = document.getElementById("agentMode");
    if (modeSelect) modeSelect.value = "local";
    agentInput.value = "整理收件箱到当前节点";
    state.agentOpen = true;
    applyPanelState();
    document.getElementById("agentForm").requestSubmit();
    return;
  }
  if (action === "export") {
    openExportDialog();
    return;
  }
  if (action === "export-format") {
    downloadExport(actionElement.dataset.format);
    return;
  }
  if (action === "export-capsule") {
    downloadExport("capsule");
    return;
  }
  if (action === "llm-settings") {
    void openLlmSettings();
    return;
  }
  if (action === "style-settings-open") {
    void openResponseStyleQuiz(true).catch((error) =>
      showToast(formatError(error), "error"),
    );
    return;
  }
  if (action === "style-answer") {
    selectStyleAnswer(actionElement.dataset.optionId);
    return;
  }
  if (action === "style-back") {
    previousStyleQuestion();
    return;
  }
  if (action === "style-next") {
    nextStyleQuestion();
    return;
  }
  if (action === "style-skip") {
    skipResponseStyleQuiz();
    return;
  }
  if (action === "style-restart") {
    void openResponseStyleQuiz(state.styleQuiz.returnToSettings).catch((error) =>
      showToast(formatError(error), "error"),
    );
    return;
  }
  if (action === "style-finish") {
    closeResponseStyleQuiz();
    return;
  }
  if (action === "style-manual-save") {
    void saveManualResponseStyle();
    return;
  }
  if (action === "storage-recovery") {
    openStorageRecovery();
    return;
  }
  if (action === "restore-storage-backup") {
    void restoreStorageBackup();
    return;
  }
  if (action === "save-llm") {
    void saveLlmSettings();
    return;
  }
  if (action === "test-llm") {
    void testLlmSettings();
    return;
  }
  if (action === "clear-llm-key") {
    void clearLlmKey();
    return;
  }
  if (action === "connect-workbuddy") {
    void connectWorkBuddy();
    return;
  }
  if (action === "scan-workbuddy") {
    void startWorkBuddyQrLogin();
    return;
  }
  if (action === "cancel-workbuddy-qr") {
    void cancelWorkBuddyQrLogin();
    return;
  }
  if (action === "check-workbuddy-login") {
    void pollWorkBuddyQrLogin();
    return;
  }
  if (action === "copy-workbuddy-qr-link") {
    copyIngestValue(actionElement.dataset.copyValue || "");
    return;
  }
  if (action === "analyze-workbuddy-material") {
    void analyzePreviewWithWorkBuddy(actionElement.dataset.previewId);
    return;
  }
  if (action === "extract-workbuddy-knowledge") {
    void extractPreviewKnowledge(actionElement.dataset.previewId, false);
    return;
  }
  if (action === "use-workbuddy-suggested-node") {
    openNodeEditor("create-node", actionElement.dataset.title || "");
    return;
  }
  if (action === "disconnect-workbuddy") {
    void disconnectWorkBuddy();
    return;
  }
  if (action === "refresh-workbuddy-profile") {
    void refreshWorkBuddyProfile();
    return;
  }
  if (action === "create-workbuddy-task") {
    void createWorkBuddyTask();
    return;
  }
  if (action === "list-workbuddy-tasks") {
    void listWorkBuddyTasks();
    return;
  }
  if (action === "get-workbuddy-task") {
    void getWorkBuddyTask();
    return;
  }
  if (action === "redeem-workbuddy-code") {
    void redeemWorkBuddyCode();
    return;
  }
  if (action === "preset-llm") {
    applyLlmPreset(actionElement.dataset.provider);
    return;
  }
  if (action === "sync-external") {
    void syncExternalAgent(actionElement.dataset.agentId);
    return;
  }
  if (action === "clear-external") {
    void clearExternalAgent(actionElement.dataset.agentId);
    return;
  }
  if (action === "scan-gaps") {
    scanGaps();
    return;
  }
  if (action === "gap-open-node") {
    closeModal();
    selectNode(actionElement.dataset.nodeId);
    return;
  }
  if (action === "node-menu") {
    openNodeMenu();
    return;
  }
  if (action === "create-node" || action === "rename-node") {
    openNodeEditor(action);
    return;
  }
  if (action === "save-node-editor") {
    saveNodeEditor(actionElement.dataset.mode);
    return;
  }
  if (action === "move-node-prompt") {
    openMoveNodeDialog();
    return;
  }
  if (action === "move-node-submit") {
    submitMoveNode();
    return;
  }
  if (action === "delete-node-prompt") {
    openDeleteNodeConfirmation();
    return;
  }
  if (action === "delete-node-confirm") {
    deleteCurrentNode();
    return;
  }
  if (action === "open-preview") {
    openPreview(actionElement.dataset.previewId);
    return;
  }
  if (action === "remove-preview") {
    removePreview(actionElement.dataset.previewId);
    return;
  }
  if (action === "status") {
    void refreshStorageStatus().then(openStatus);
    return;
  }
  if (action === "close-modal") {
    if (event.target === actionElement || event.target.closest(".icon-button, .button.ghost, .button")) closeModal();
    else closeModal();
    return;
  }
  if (action === "commit-preview") {
    commitPreview(actionElement.dataset.previewId);
    return;
  }
  if (action === "cancel-agent-run") {
    void cancelAgentRun();
    return;
  }
  if (action === "apply-agent") {
    openApplyConfirmation();
    return;
  }
  if (action === "commit-all") {
    commitAllPreviews();
    return;
  }
  if (action === "open-reset") {
    openResetConfirmation();
    return;
  }
  if (action === "open-undo") {
    openUndoConfirmation();
    return;
  }
  if (action === "undo-last-change") {
    void undoLastChange();
    return;
  }
  if (action === "reset-data") {
    resetData();
  }
  if (action === "copy-ingest") {
    copyIngestValue(actionElement.dataset.copyValue || "");
    return;
  }
  if (action === "restart-ingest") {
    restartIngest();
  }
}

function handleDelegatedChange(event) {
  const previewNode = event.target.closest("#previewNode");
  if (previewNode) {
    void savePreviewTargetNode(
      previewNode.dataset.previewId || "",
      previewNode.value,
      previewNode,
    );
    return;
  }
  const globalModel = event.target.closest("[data-global-workbuddy-model]");
  if (globalModel) {
    void saveWorkBuddyGlobalModel(globalModel.value, globalModel);
    return;
  }
  const toggle = event.target.closest("[data-auto-workbuddy-extract]");
  if (!toggle) return;
  localStorage.setItem("sc.workbuddyAutoExtract", toggle.checked ? "1" : "0");
  if (toggle.checked) {
    void maybeAutoExtractKnowledge(toggle.dataset.previewId || "");
  }
}

async function savePreviewTargetNode(previewId, nodeId, select) {
  const preview = state.data.previews.find((item) => item.id === previewId);
  if (!preview || !nodeId) return;
  const previous = preview.targetNodeId;
  try {
    await invoke("set_preview_target_node", {
      request: { previewId, nodeId },
    });
    preview.targetNodeId = nodeId;
  } catch (error) {
    select.value =
      state.data.nodes.find((node) => node.id === previous)?.id ||
      state.selectedNodeId ||
      state.data.nodes[0]?.id ||
      "";
    showToast(formatError(error), "error");
  }
}

function handleKeydown(event) {
  const styleQuizOpen = Boolean(modalRoot.querySelector("[data-style-quiz='1']"));
  const tag = document.activeElement?.tagName;
  if (
    styleQuizOpen &&
    !state.styleQuiz.result &&
    tag !== "INPUT" &&
    tag !== "TEXTAREA" &&
    tag !== "SELECT" &&
    (event.key === "1" || event.key === "2")
  ) {
    const question = state.responseStyleQuestionnaire?.questions?.[state.styleQuiz.index];
    const option = question?.options?.[Number(event.key) - 1];
    if (option) {
      event.preventDefault();
      selectStyleAnswer(option.id);
    }
    return;
  }
  if (event.key === "Escape") {
    if (modalRoot.innerHTML) closeModal();
    searchResults.hidden = true;
  }
  if (event.ctrlKey && event.key.toLowerCase() === "k") {
    event.preventDefault();
    searchInput.focus();
    searchInput.select();
  }
  if (state.view === "review" && !modalRoot.innerHTML && event.code === "Space") {
    if (tag !== "INPUT" && tag !== "TEXTAREA") {
      event.preventDefault();
      if (state.showReviewAnswer) {
        contentRoot.querySelector("[data-action='rate-review']")?.focus();
      } else {
        state.showReviewAnswer = true;
        renderReview();
      }
    }
  }
}

function handleTreeKeydown(event) {
  const row = event.target.closest(".tree-row");
  if (!row) return;
  const visibleRows = [...treeRoot.querySelectorAll(".tree-row")];
  const index = visibleRows.indexOf(row);
  if (event.key === "ArrowDown") {
    event.preventDefault();
    visibleRows[Math.min(index + 1, visibleRows.length - 1)]?.focus();
  } else if (event.key === "ArrowUp") {
    event.preventDefault();
    visibleRows[Math.max(index - 1, 0)]?.focus();
  } else if (event.key === "ArrowRight") {
    event.preventDefault();
    const id = row.dataset.nodeId;
    if (childrenOf(id).length && !state.expanded.has(id)) {
      state.expanded.add(id);
      renderTree();
      treeRoot.querySelector(`[data-node-id="${CSS.escape(id)}"].tree-row`)?.focus();
    }
  } else if (event.key === "ArrowLeft") {
    event.preventDefault();
    const id = row.dataset.nodeId;
    if (state.expanded.has(id)) {
      state.expanded.delete(id);
      renderTree();
      treeRoot.querySelector(`[data-node-id="${CSS.escape(id)}"].tree-row`)?.focus();
    } else {
      const parent = nodeById(id)?.parentId;
      if (parent) selectNode(parent);
    }
  } else if (event.key === "Enter") {
    event.preventDefault();
    selectNode(row.dataset.nodeId);
  }
}

function handleTreeDragStart(event) {
  const row = event.target.closest(".tree-row[draggable='true']");
  if (!row) return;
  state.draggingNodeId = row.dataset.nodeId;
  event.dataTransfer.effectAllowed = "move";
  event.dataTransfer.setData("text/plain", row.dataset.nodeId);
}

function handleTreeDragOver(event) {
  if (!state.draggingNodeId) return;
  const row = event.target.closest(".tree-row");
  if (!row || row.dataset.nodeId === state.draggingNodeId) return;
  event.preventDefault();
  event.dataTransfer.dropEffect = "move";
  treeRoot.querySelectorAll(".tree-row.drag-over").forEach((item) => item.classList.remove("drag-over"));
  row.classList.add("drag-over");
}

function handleTreeDragLeave(event) {
  const row = event.target.closest(".tree-row");
  if (row) row.classList.remove("drag-over");
}

async function handleTreeDrop(event) {
  const row = event.target.closest(".tree-row");
  if (!row || !state.draggingNodeId) return;
  event.preventDefault();
  const nodeId = state.draggingNodeId;
  const parentId = row.dataset.nodeId;
  clearTreeDragState();
  if (nodeId === parentId) return;
  try {
    state.data = await invoke("move_node", { request: { nodeId, parentId } });
    state.selectedNodeId = nodeId;
    ancestorsOf(nodeId).forEach((node) => state.expanded.add(node.id));
    renderAll();
    showToast("节点已移动", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function clearTreeDragState() {
  state.draggingNodeId = null;
  treeRoot.querySelectorAll(".tree-row.drag-over").forEach((item) => item.classList.remove("drag-over"));
}

function openNodeMenu() {
  const node = selectedNode();
  if (!node) return;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="nodeMenuTitle">
        <header class="modal-head">
          <div>
            <h2 id="nodeMenuTitle">${escapeHtml(node.title)}</h2>
            <p>管理当前知识树节点</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="node-menu-list">
            <button class="node-menu-button" type="button" data-action="create-node">
              <span>${icon("plus")}</span><span><strong>新建子节点</strong><small>在当前节点下扩展一级结构</small></span>
            </button>
            <button class="node-menu-button" type="button" data-action="rename-node">
              <span>${icon("pencil")}</span><span><strong>重命名节点</strong><small>节点 ID 与挂载关系保持不变</small></span>
            </button>
            <button class="node-menu-button" type="button" data-action="move-node-prompt">
              <span>${icon("move")}</span><span><strong>移动到其他节点</strong><small>也可以直接拖动左侧树节点</small></span>
            </button>
            <button class="node-menu-button" type="button" data-action="delete-node-prompt">
              <span>${icon("trash-2")}</span><span><strong>删除节点</strong><small>仅允许删除无子节点且无知识点的节点</small></span>
            </button>
          </div>
        </div>
      </section>
    </div>
  `;
}

function openNodeEditor(mode, suggestedTitle = "") {
  const node = selectedNode();
  if (!node) return;
  const isRename = mode === "rename-node";
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="nodeEditorTitle">
        <header class="modal-head">
          <div>
            <h2 id="nodeEditorTitle">${isRename ? "重命名节点" : "新建子节点"}</h2>
            <p>${isRename ? `当前名称：${escapeHtml(node.title)}` : `父节点：${escapeHtml(node.title)}`}</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="form-field">
            <label for="nodeTitleInput">节点名称</label>
            <input id="nodeTitleInput" type="text" maxlength="200" value="${isRename ? escapeHtml(node.title) : escapeHtml(suggestedTitle)}" placeholder="例如：用户增长">
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="save-node-editor" data-mode="${isRename ? "rename" : "create"}">${isRename ? "保存名称" : "创建节点"}</button>
        </footer>
      </section>
    </div>
  `;
  const input = document.getElementById("nodeTitleInput");
  input.focus();
  input.select();
}

async function saveNodeEditor(mode) {
  const input = document.getElementById("nodeTitleInput");
  const title = input?.value.trim() || "";
  if (!title) {
    showToast("请输入节点名称", "error");
    return;
  }
  const node = selectedNode();
  try {
    state.data =
      mode === "rename"
        ? await invoke("rename_node", { request: { nodeId: node.id, title } })
        : await invoke("create_node", { request: { parentId: node.id, title } });
    state.selectedNodeId = state.data.selectedNodeId;
    ancestorsOf(state.selectedNodeId).forEach((item) => state.expanded.add(item.id));
    closeModal();
    renderAll();
    showToast(mode === "rename" ? "节点名称已更新" : "子节点已创建", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function openMoveNodeDialog() {
  const node = selectedNode();
  if (!node) return;
  if (!node.parentId) {
    showToast("根节点不能移动", "error");
    return;
  }
  const blocked = descendantIds(node.id);
  const options = state.data.nodes
    .filter((item) => !blocked.has(item.id))
    .map(
      (item) =>
        `<option value="${escapeHtml(item.id)}">${"　".repeat(Math.max(0, item.depth - 1))}${escapeHtml(item.title)}</option>`,
    )
    .join("");
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="moveNodeTitle">
        <header class="modal-head">
          <div>
            <h2 id="moveNodeTitle">移动「${escapeHtml(node.title)}」</h2>
            <p>整个子分支会一起移动，节点 ID 保持不变</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="form-field">
            <label for="moveParentSelect">新的父节点</label>
            <select id="moveParentSelect">${options}</select>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="move-node-submit">确认移动</button>
        </footer>
      </section>
    </div>
  `;
}

async function submitMoveNode() {
  const node = selectedNode();
  const parentId = document.getElementById("moveParentSelect")?.value;
  if (!node || !parentId) return;
  try {
    state.data = await invoke("move_node", { request: { nodeId: node.id, parentId } });
    state.selectedNodeId = node.id;
    ancestorsOf(node.id).forEach((item) => state.expanded.add(item.id));
    closeModal();
    renderAll();
    showToast("节点已移动", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function openDeleteNodeConfirmation() {
  const node = selectedNode();
  if (!node) return;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="deleteNodeTitle">
        <header class="modal-head">
          <div>
            <h2 id="deleteNodeTitle">删除「${escapeHtml(node.title)}」？</h2>
            <p>只有无子节点且未挂载知识点的节点可以删除</p>
          </div>
        </header>
        <div class="modal-body">
          <div class="gap-banner">
            <span>${icon("alert-circle")}</span>
            <div><strong>结构变更不可撤销</strong><p>删除后该节点 ID 不会保留；知识树中的其他节点不受影响。</p></div>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button danger" type="button" data-action="delete-node-confirm">确认删除</button>
        </footer>
      </section>
    </div>
  `;
}

async function deleteCurrentNode() {
  const node = selectedNode();
  if (!node) return;
  try {
    state.data = await invoke("delete_node", { request: { nodeId: node.id } });
    state.selectedNodeId = state.data.selectedNodeId;
    closeModal();
    renderAll();
    showToast("节点已删除", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function scanGaps() {
  try {
    const report = await invoke("scan_gaps");
    const items = report.findings
      .map(
        (finding) => `
          <div class="gap-item">
            <div class="gap-item-head">
              <span class="gap-dot"></span>
              <strong>${escapeHtml(finding.title)}</strong>
              <span class="chip ${finding.severity === "high" ? "warn" : ""}">${finding.severity === "high" ? "高优先级" : "待补充"}</span>
            </div>
            <p>${escapeHtml(finding.reason)}</p>
            <p class="source-excerpt">影响：${escapeHtml(finding.impact || "")}</p>
            ${finding.evidence?.length ? `<div class="gap-related">依据：${finding.evidence.map(escapeHtml).join("；")}</div>` : ""}
            ${
              finding.relatedSources.length
                ? `<div class="gap-related">本地可用来源：${finding.relatedSources.map(escapeHtml).join("、")}</div>`
                : ""
            }
            <div class="gap-related">下一步：${escapeHtml(finding.nextStep || "补充知识与来源")}</div>
            <div class="preview-actions" style="padding-left:0">
              <button class="button" type="button" data-action="gap-open-node" data-node-id="${escapeHtml(finding.nodeId)}">打开节点</button>
            </div>
          </div>
        `,
      )
      .join("");
    modalRoot.innerHTML = `
      <div class="modal-backdrop">
        <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="gapReportTitle">
          <header class="modal-head">
            <div>
              <h2 id="gapReportTitle">知识缺口报告</h2>
              <p>扫描 ${report.scannedNodes} 个节点 · 叶子覆盖率 ${report.coveragePercent}%</p>
            </div>
            <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
          </header>
          <div class="modal-body">
            ${
              report.findings.length
                ? `<div class="gap-list">${items}</div>`
                : renderEmptyState({
                    title: "没有发现明显缺口",
                    description: `已扫描 ${report.scannedNodes} 个节点，检查${report.rules?.join("、") || "显式缺口和空叶子"}；叶子覆盖率 ${report.coveragePercent}%。`,
                    action: "close-modal",
                    actionLabel: "关闭",
                  })
            }
          </div>
          <footer class="modal-actions">
            <button class="button primary" type="button" data-action="close-modal">完成</button>
          </footer>
        </section>
      </div>
    `;
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function openExportDialog() {
  const node = selectedNode();
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="exportTitle">
        <header class="modal-head">
          <div>
            <h2 id="exportTitle">导出知识</h2>
            <p>${node ? `范围：${escapeHtml(node.title)} 及其子分支` : "范围：全部知识树"}</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="export-options">
            <button class="export-option" type="button" data-action="export-format" data-format="markdown">
              <strong>Markdown</strong>
              <span>保留标题层级、知识点、来源与双链，可导入 Obsidian 或 Logseq。</span>
            </button>
            <button class="export-option" type="button" data-action="export-format" data-format="opml">
              <strong>OPML</strong>
              <span>只导出知识树结构，可导入 XMind、幕布等大纲工具。</span>
            </button>
            <button class="export-option" type="button" data-action="export-format" data-format="capsule">
              <strong>Nexus 知识胶囊</strong>
              <span>导出当前分支的来源原文和知识点，可重新导入或交给其它 Agent。</span>
            </button>
          </div>
        </div>
        <footer class="modal-actions"><button class="button" type="button" data-action="close-modal">取消</button></footer>
      </section>
    </div>
  `;
}

async function downloadExport(format) {
  const node = selectedNode();
  const button = modalRoot.querySelector(
    `[data-action="export-format"][data-format="${format}"]`,
  );
  if (button) button.disabled = true;
  const label =
    format === "markdown" ? "Markdown" : format === "opml" ? "OPML" : "知识胶囊";
  try {
    const result = await invoke("export_and_save", {
      request: { format, nodeId: node?.id || null },
    });
    if (result.status === "cancelled") {
      if (button) button.disabled = false;
      showToast("已取消导出，文件没有写入");
      return;
    }
    if (result.status === "failed") {
      if (button) button.disabled = false;
      showToast(result.message || "导出文件写入失败", "error");
      return;
    }
    closeModal();
    showToast(`已保存 ${label}：${result.path}`, "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

function showView(view) {
  state.view = view;
  if (view === "knowledge") state.rootShowAll = false;
  state.showReviewAnswer = false;
  state.contentTab = "knowledge";
  searchResults.hidden = true;
  renderContent();
  document.getElementById("contentPane").scrollTop = 0;
}

function handleOcrImageError(event) {
  const image = event.target;
  if (!(image instanceof HTMLImageElement) || !image.classList.contains("ocr-page-image")) {
    return;
  }
  const media = image.closest(".ocr-page-media");
  const error = media?.querySelector(".ocr-page-image-error");
  if (!error) return;
  if (image.src.startsWith("blob:")) URL.revokeObjectURL(image.src);
  image.hidden = true;
  error.hidden = false;
}

function hydrateOcrPageImages() {
  modalRoot.querySelectorAll(".ocr-page-image[data-preview-id]").forEach((image) => {
    void loadOcrPageImage(image);
  });
}

const pendingOcrObjectUrls = new Set();

function revokeOcrObjectUrl(url) {
  if (pendingOcrObjectUrls.delete(url)) URL.revokeObjectURL(url);
}

async function loadOcrPageImage(image) {
  const previewId = image.dataset.previewId || "";
  const pageNumber = Number(image.dataset.pageNumber);
  const media = image.closest(".ocr-page-media");
  const error = media?.querySelector(".ocr-page-image-error");
  if (!previewId || !Number.isInteger(pageNumber) || pageNumber <= 0) return;
  try {
    const buffer = await invoke("ocr_page_asset", {
      request: { previewId, pageNumber },
    });
    if (!image.isConnected) return;
    const url = URL.createObjectURL(new Blob([buffer], { type: "image/jpeg" }));
    pendingOcrObjectUrls.add(url);
    image.addEventListener("load", () => revokeOcrObjectUrl(url), { once: true });
    image.addEventListener("error", () => revokeOcrObjectUrl(url), { once: true });
    image.src = url;
    image.hidden = false;
    if (error) error.hidden = true;
  } catch {
    if (image.src.startsWith("blob:")) revokeOcrObjectUrl(image.src);
    image.removeAttribute("src");
    image.hidden = true;
    if (error) error.hidden = false;
  }
}

function retryOcrImage(button) {
  const media = button.closest(".ocr-page-media");
  const image = media?.querySelector(".ocr-page-image");
  if (!image) return;
  void loadOcrPageImage(image);
}

function selectNode(nodeId) {
  if (!nodeById(nodeId)) return;
  state.selectedNodeId = nodeId;
  state.view = "knowledge";
  state.rootShowAll = false;
  state.contentTab = "knowledge";
  ancestorsOf(nodeId).forEach((node) => state.expanded.add(node.id));
  searchResults.hidden = true;
  renderAll();
  document.getElementById("contentPane").scrollTop = 0;
}

async function openNativeImport() {
  try {
    const response = await invoke("pick_files_and_parse");
    if (response.errors?.length) {
      response.errors.slice(0, 3).forEach((error) => showToast(error, "error"));
    }
    if (!response.previews?.length) return;
    await refresh(true);
    state.view = "inbox";
    renderContent();
    openPreview(response.previews.at(-1).id);
    showToast(
      response.previews.length === 1
        ? `《${response.previews[0].title}》分析完成`
        : `已分析 ${response.previews.length} 个文件`,
      "success",
    );
  } catch (error) {
    showToast(`原生文件选择失败：${formatError(error)}`, "error");
    fileInput.click();
  }
}

function openCreateKnowledgePoint() {
  const node = selectedNode();
  if (!node) return;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal" role="dialog" aria-modal="true" aria-labelledby="createKpTitle">
        <header class="modal-head">
          <div>
            <h2 id="createKpTitle">新建知识点</h2>
            <p>挂载到「${escapeHtml(node.title)}」，创建后会进入复习队列</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="detail-grid">
            <div class="form-field">
              <label for="kpName">知识点名称</label>
              <input id="kpName" type="text" maxlength="200" placeholder="例如：留存曲线">
            </div>
            <div class="form-field">
              <label for="kpType">类型</label>
              <select id="kpType">
                <option value="Concept">概念</option>
                <option value="Method">方法</option>
                <option value="Case">案例</option>
                <option value="Tool">工具</option>
              </select>
            </div>
          </div>
          <div class="form-field">
            <label for="kpDefinition">定义</label>
            <textarea id="kpDefinition" maxlength="4000" placeholder="用自己的语言写清这个概念、方法或案例。"></textarea>
          </div>
          <div class="detail-grid">
            <div class="form-field">
              <label for="kpDifficulty">难度</label>
              <select id="kpDifficulty">
                <option value="1">入门</option>
                <option value="2">基础</option>
                <option value="3" selected>进阶</option>
                <option value="4">高级</option>
                <option value="5">专家</option>
              </select>
            </div>
            <div class="form-field">
              <label for="kpTags">标签（逗号分隔）</label>
              <input id="kpTags" type="text" maxlength="400" placeholder="增长, 数据分析">
            </div>
          </div>
          <div class="form-field">
            <label for="kpQuote">原文引用或依据（可选）</label>
            <textarea id="kpQuote" maxlength="2000" placeholder="留空时使用上面的定义作为来源依据。"></textarea>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="save-kp">${icon("check")}创建知识点</button>
        </footer>
      </section>
    </div>
  `;
  document.getElementById("kpName").focus();
}

async function saveKnowledgePoint() {
  const node = selectedNode();
  if (!node) return;
  const canonicalName = document.getElementById("kpName")?.value.trim() || "";
  const definition = document.getElementById("kpDefinition")?.value.trim() || "";
  if (!canonicalName || !definition) {
    showToast("请填写知识点名称和定义", "error");
    return;
  }
  const tags = (document.getElementById("kpTags")?.value || "")
    .split(/[,，]/)
    .map((tag) => tag.trim())
    .filter(Boolean);
  const button = modalRoot.querySelector("[data-action='save-kp']");
  button.disabled = true;
  try {
    state.data = await invoke("create_knowledge_point", {
      request: {
        nodeId: node.id,
        canonicalName,
        definition,
        kpType: document.getElementById("kpType").value,
        difficulty: Number(document.getElementById("kpDifficulty").value),
        tags,
        quote: document.getElementById("kpQuote")?.value.trim() || null,
      },
    });
    state.selectedNodeId = node.id;
    closeModal();
    renderAll();
    showToast("知识点已创建并加入复习队列", "success");
  } catch (error) {
    button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function handleFiles(fileList) {
  const files = [...(fileList || [])];
  if (!files.length) return;
  for (const file of files) {
    const limit = file.name.toLowerCase().endsWith(".json") ? 50 : 30;
    if (file.size > limit * 1024 * 1024) {
      showToast(`${file.name} 超过 ${limit} MB，已跳过`, "error");
      continue;
    }
    showToast(`正在本地解析 ${file.name}…`);
    try {
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      const preview = await invoke("parse_file", {
        request: {
          name: file.name,
          bytes,
          contentType: file.type || null,
          sourceKind: "LocalFile",
        },
      });
      await refresh(true);
      state.view = "inbox";
      renderContent();
      openPreview(preview.id);
      showToast(`《${preview.title}》解析完成`, "success");
    } catch (error) {
      showToast(formatError(error), "error");
    }
  }
}

async function removePreview(previewId) {
  try {
    state.data = await invoke("dismiss_preview", { previewId });
    renderAll();
    showToast("已从收件箱移除");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function openPreview(previewId) {
  const preview = state.data.previews.find((item) => item.id === previewId);
  if (!preview) return;
  if (state.workbuddySuggestedPreviewId !== previewId) {
    state.workbuddySuggestedNodes = [];
    state.workbuddySuggestedPreviewId = previewId;
  }
  const preferredNodeId =
    state.data.nodes.find((node) => node.id === preview.targetNodeId)?.id ||
    state.data.nodes.find((node) => node.id === state.selectedNodeId)?.id ||
    state.data.nodes[0]?.id ||
    "";
  const options = state.data.nodes
    .map(
      (node) =>
        `<option value="${escapeHtml(node.id)}" ${node.id === preferredNodeId ? "selected" : ""}>${"　".repeat(Math.max(0, node.depth - 1))}${escapeHtml(node.title)}</option>`,
    )
    .join("");
  const modelOptions = state.workbuddy.connected && state.workbuddyModels.length
    ? state.workbuddyModels
        .map(
          (model) =>
            `<option value="${escapeHtml(model.id)}" ${model.id === state.workbuddy.model ? "selected" : ""}>${escapeHtml(model.name)}${
              Number.isFinite(model.creditMultiplier)
                ? ` · x${Number(model.creditMultiplier).toFixed(2)}`
                : ""
            }</option>`,
        )
        .join("")
    : state.llm.configured
      ? `<option value="${escapeHtml(state.llm.model)}">兼容 API · ${escapeHtml(state.llm.model)}</option>`
      : `<option value="">${state.workbuddy.connected ? "正在读取可用模型…" : "请先配置模型"}</option>`;
  const verifiedCount = preview.candidates.filter(
    candidateReady,
  ).length;
  const reviewCount = preview.candidates.length - verifiedCount;
  const modelReady = state.modelHealth?.status === "ready";
  const analysisPanel = modelReady
    ? `<div class="workbuddy-analysis-panel">
        <div class="section-bar" style="margin-top:0">
          <div>
            <h2>模型识别与资料分析</h2>
            <p>首次打开会自动提取知识点；WorkBuddy 调用会使用账号额度，兼容 API 会使用你的模型额度。</p>
          </div>
        </div>
        <div class="workbuddy-analysis-controls">
          <div class="form-field">
            <label for="workbuddyMaterialModel">分析模型</label>
            <select id="workbuddyMaterialModel" data-global-workbuddy-model>${modelOptions}</select>
          </div>
          <button class="button" type="button" data-action="extract-workbuddy-knowledge"
            data-preview-id="${escapeHtml(preview.id)}">${icon("refresh")}重新识别知识点</button>
          ${modelReady && state.workbuddy.connected ? `<button class="button primary" type="button" data-action="analyze-workbuddy-material"
            data-preview-id="${escapeHtml(preview.id)}">${icon("sparkles")}分析资料</button>` : ""}
        </div>
        <label class="workbuddy-auto-extract">
          <input type="checkbox" data-auto-workbuddy-extract
            data-preview-id="${escapeHtml(preview.id)}"
            ${localStorage.getItem("sc.workbuddyAutoExtract") === "0" ? "" : "checked"}>
          上传到这里后自动用所选模型识别知识点（会产生模型额度消耗）
        </label>
        <p id="workbuddyExtractionStatus" class="source-excerpt">${escapeHtml(
          state.workbuddyExtractionBusy ? "正在识别知识点…" : "模型只生成候选知识点，不会擅自修改知识树。",
        )}</p>
        ${
          state.workbuddySuggestedNodes.length
            ? `<div class="workbuddy-node-suggestions">
                <strong>模型建议的知识树名称（仅供参考，由你决定是否采用）</strong>
                <div>${state.workbuddySuggestedNodes
                  .map(
                    (node) =>
                      `<button class="chip workbuddy-node-suggestion" type="button"
                        data-action="use-workbuddy-suggested-node" data-title="${escapeHtml(node.name)}"
                        title="${escapeHtml(node.reason || "用这个名称创建子节点，创建前可继续编辑")}">${escapeHtml(node.name)}</button>`,
                  )
                  .join("")}</div>
              </div>`
            : ""
        }
        <div id="workbuddyMaterialResult" class="workbuddy-analysis-output"></div>
      </div>`
    : `<div class="gap-banner">
        <span>${icon("alert-circle")}</span>
        <div><strong>${escapeHtml(modelHealthLabel())}</strong><p>${escapeHtml(formatError(state.modelHealth?.errorMessage || "连接 WorkBuddy 或配置兼容 API 后，可对资料进行语义知识点提取。"))}</p></div>
      </div>`;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal" role="dialog" aria-modal="true" aria-labelledby="previewTitle">
        <header class="modal-head">
          <div>
            <h2 id="previewTitle">${escapeHtml(preview.title)}</h2>
            <p>${escapeHtml(preview.fileName)} · 直接入库会立即挂载；留在收件箱后可交给 Agent 整理</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="preview-meta">
            <span class="chip">${escapeHtml(preview.format)}</span>
            <span class="chip ${Number(preview.confidence) > 0 ? "success" : ""}">${confidenceText(preview.confidence)}</span>
            <span class="chip">${preview.blockCount} 个正文块</span>
            <span class="chip">${preview.charCount.toLocaleString()} 字符</span>
            <span class="chip">${escapeHtml(preview.language)}</span>
          </div>
          <div class="block-preview">
            ${preview.blocks.map((block) => `<p>${escapeHtml(truncate(block, 220))}</p>`).join("")}
          </div>
          ${renderOcrReview(preview)}
          ${
            preview.warnings.length
              ? `<div class="gap-banner"><span>${icon("alert-circle")}</span><div><strong>解析提示</strong><p>${preview.warnings.map(escapeHtml).join(" · ")}</p></div></div>`
              : ""
          }
          <div class="section-bar" style="margin-top:0">
            <div>
              <h2>候选知识点</h2>
              <p>${verifiedCount} 条高质量 · ${reviewCount} 条待修正或低质量 · 仅高质量候选默认勾选</p>
            </div>
          </div>
          <div class="candidate-list">
            ${
              preview.candidates.length
                ? preview.candidates
                    .map(
                      (candidate) => {
                        const quality = candidateQualityMeta(candidate);
                        return `
                        <div class="candidate-item ${candidateReady(candidate) ? "" : "draft"}">
                          <input type="checkbox" name="candidate" value="${escapeHtml(candidate.id)}" ${candidateReady(candidate) ? "checked" : ""}>
                          <span>
                            <span class="candidate-heading">
                              <strong>${typeMeta(candidate.kpType).label} · ${escapeHtml(candidate.canonicalName)}</strong>
                              <em class="candidate-quality ${candidateReady(candidate) ? "" : quality.className}">${quality.label} · ${Number(candidate.qualityScore ?? candidate.confidence ?? 0)} 分</em>
                              ${(candidate.signals || []).includes("near_duplicate_merged") ? `<em class="candidate-quality">近义候选已合并</em>` : ""}
                            </span>
                            <p>${escapeHtml(candidate.definition)}</p>
                            <small>依据：${escapeHtml(truncate(candidate.quote, 180))}</small>
                            ${candidate.validationIssues?.length ? `<small class="candidate-issues">需处理：${candidate.validationIssues.map(escapeHtml).join("；")}</small>` : ""}
                            <button class="button compact" type="button" data-action="edit-candidate"
                              data-preview-id="${escapeHtml(preview.id)}" data-candidate-id="${escapeHtml(candidate.id)}">编辑候选</button>
                          </span>
                        </div>
                      `;
                      },
                    )
                    .join("")
                : `<div class="tree-empty">未发现足够可信的候选知识点。来源仍可单独入库；建议配置模型后重新提取，系统不会用文章标题伪造知识点。</div>`
            }
          </div>
          ${analysisPanel}
          <div class="form-field">
            <label for="previewNode">挂载到节点</label>
            <select id="previewNode" data-preview-id="${escapeHtml(preview.id)}">${options}</select>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button ghost" type="button" data-action="close-modal">留在收件箱</button>
          <button class="button primary" type="button" data-action="commit-preview" data-preview-id="${escapeHtml(preview.id)}">${icon("check")}确认并直接入库</button>
        </footer>
      </section>
    </div>
  `;
  if (modelReady) {
    if (!state.workbuddyModels.length) {
      if (state.workbuddy.connected) void loadWorkBuddyModels(preview.id);
      else void maybeAutoExtractKnowledge(preview.id);
    } else {
      void maybeAutoExtractKnowledge(preview.id);
    }
  }
  hydrateOcrPageImages();
}

function openCandidateEditor(previewId, candidateId) {
  const preview = state.data.previews.find((item) => item.id === previewId);
  const candidate = preview?.candidates.find((item) => item.id === candidateId);
  if (!preview || !candidate) return;
  const tags = (candidate.signals || []).filter(
    (signal) => !["WorkBuddy", "OpenAICompatible", "rule", "manual-edit"].includes(signal),
  );
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="candidateEditTitle">
        <header class="modal-head">
          <div>
            <h2 id="candidateEditTitle">编辑候选知识点</h2>
            <p>保存后会重新执行质量校验；未通过的内容不会自动勾选。</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="form-field">
            <label for="candidateEditName">名称</label>
            <input id="candidateEditName" type="text" maxlength="200" value="${escapeHtml(candidate.canonicalName)}">
          </div>
          <div class="detail-grid">
            <div class="form-field">
              <label for="candidateEditType">类型</label>
              <select id="candidateEditType">
                ${["Concept", "Method", "Case", "Tool"].map((type) => `<option value="${type}" ${candidate.kpType === type ? "selected" : ""}>${typeMeta(type).label}</option>`).join("")}
              </select>
            </div>
            <div class="form-field">
              <label for="candidateEditDifficulty">难度</label>
              <select id="candidateEditDifficulty">
                ${[1, 2, 3, 4, 5].map((value) => `<option value="${value}" ${Number(candidate.difficulty) === value ? "selected" : ""}>${difficultyLabel(value)}</option>`).join("")}
              </select>
            </div>
          </div>
          <div class="form-field">
            <label for="candidateEditDefinition">独立定义</label>
            <textarea id="candidateEditDefinition" rows="5">${escapeHtml(candidate.definition)}</textarea>
          </div>
          <div class="form-field">
            <label for="candidateEditQuote">原文依据</label>
            <textarea id="candidateEditQuote" rows="4">${escapeHtml(candidate.quote)}</textarea>
          </div>
          <div class="form-field">
            <label for="candidateEditTags">标签（逗号分隔）</label>
            <input id="candidateEditTags" type="text" value="${escapeHtml(tags.join(", "))}">
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="save-candidate"
            data-preview-id="${escapeHtml(previewId)}" data-candidate-id="${escapeHtml(candidateId)}">保存并重新校验</button>
        </footer>
      </section>
    </div>
  `;
}

async function saveCandidateEditor() {
  const button = modalRoot.querySelector("[data-action='save-candidate']");
  const previewId = button?.dataset.previewId || "";
  const candidateId = button?.dataset.candidateId || "";
  if (button) button.disabled = true;
  try {
    state.data = await invoke("update_preview_candidate", {
      request: {
        previewId,
        candidateId,
        canonicalName: document.getElementById("candidateEditName")?.value.trim() || "",
        definition: document.getElementById("candidateEditDefinition")?.value.trim() || "",
        kpType: document.getElementById("candidateEditType")?.value || "Concept",
        difficulty: Number(document.getElementById("candidateEditDifficulty")?.value || 2),
        quote: document.getElementById("candidateEditQuote")?.value.trim() || "",
        tags: (document.getElementById("candidateEditTags")?.value || "")
          .split(/[,，]/)
          .map((value) => value.trim())
          .filter(Boolean),
        aliases: [],
      },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    renderAll();
    openPreview(previewId);
    showToast("候选已保存并重新校验", "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function saveOcrBlock(previewId, blockId) {
  const input = modalRoot.querySelector(
    `textarea[data-preview-id="${CSS.escape(previewId)}"][data-ocr-block-id="${CSS.escape(blockId)}"]`,
  );
  try {
    state.data = await invoke("update_ocr_block", {
      request: {
        previewId,
        blockId,
        text: input?.value.trim() || "",
        verified: true,
      },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    renderAll();
    openPreview(previewId);
    showToast("OCR 文本已保存并标记为已校对", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function verifyOcrPage(previewId, pageNumber, verified) {
  try {
    state.data = await invoke("verify_ocr_page", {
      request: { previewId, pageNumber, verified },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    renderAll();
    openPreview(previewId);
    showToast(verified ? "本页 OCR 已标记为已校对" : "本页已恢复待校对", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function retryOcr(previewId) {
  try {
    showToast("正在重新执行本地 OCR，请稍候…");
    state.data = await invoke("retry_preview_ocr", {
      request: { previewId },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    renderAll();
    openPreview(previewId);
    showToast("OCR 已重新识别，请检查新的待校对结果", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function loadWorkBuddyModels(previewId) {
  const select = document.getElementById("workbuddyMaterialModel");
  try {
    state.workbuddyModels = await invoke("workbuddy_models");
    if (!select || !modalRoot.querySelector(`[data-preview-id="${CSS.escape(previewId)}"]`)) {
      return;
    }
    select.innerHTML = state.workbuddyModels.length
      ? state.workbuddyModels
          .map(
            (model) =>
              `<option value="${escapeHtml(model.id)}" ${model.id === state.workbuddy.model ? "selected" : ""}>${escapeHtml(model.name)}${
                Number.isFinite(model.creditMultiplier)
                  ? ` · x${Number(model.creditMultiplier).toFixed(2)}`
                  : ""
              }</option>`,
          )
          .join("")
      : `<option value="">账号没有可用文本模型</option>`;
    const savedModel = state.workbuddy.model || localStorage.getItem("sc.workbuddyModel");
    if (
      savedModel &&
      state.workbuddyModels.some((model) => model.id === savedModel)
    ) {
      select.value = savedModel;
    }
    if (state.workbuddyModels.length) {
      if (!state.workbuddy.model && select.value) {
        await saveWorkBuddyGlobalModel(select.value, select);
      }
      void maybeAutoExtractKnowledge(previewId);
    }
  } catch (error) {
    if (select) {
      select.innerHTML = `<option value="">模型读取失败：${escapeHtml(formatError(error))}</option>`;
    }
  }
}

async function saveWorkBuddyGlobalModel(model, select) {
  if (!model) return;
  if (select) select.disabled = true;
  try {
    state.workbuddy = await invoke("workbuddy_model_save", {
      request: { model },
    });
    localStorage.setItem("sc.workbuddyModel", model);
    await refreshModelHealth();
    renderAll();
    showToast("系统 WorkBuddy 模型已更新", "success");
  } catch (error) {
    showToast(formatError(error), "error");
    if (select) select.value = state.workbuddy.model || "";
  } finally {
    if (select) select.disabled = false;
  }
}

async function maybeAutoExtractKnowledge(previewId) {
  if (state.workbuddyExtractionBusy) return;
  if (localStorage.getItem("sc.workbuddyAutoExtract") === "0") return;
  const preview = state.data?.previews.find((item) => item.id === previewId);
  if (!preview) return;
  if (
    preview.candidates.some(
      (candidate) => candidate.origin === "workbuddy" || candidate.origin === "openai",
    )
  ) {
    return;
  }
  await extractPreviewKnowledge(previewId, true);
}

async function extractPreviewKnowledge(previewId, automatic) {
  if (state.workbuddyExtractionBusy) return;
  const select = document.getElementById("workbuddyMaterialModel");
  const status = document.getElementById("workbuddyExtractionStatus");
  const buttons = modalRoot.querySelectorAll(
    "[data-action='extract-workbuddy-knowledge'], [data-action='analyze-workbuddy-material']",
  );
  const model = select?.value.trim() || "";
  if (!model) {
    if (!automatic) showToast("请选择用于识别知识点的模型", "error");
    return;
  }
  state.workbuddyExtractionBusy = true;
  buttons.forEach((button) => {
    button.disabled = true;
  });
  if (status) {
    status.textContent = "正在让模型识别知识点。识别会消耗 WorkBuddy 账号额度…";
  }
  try {
    localStorage.setItem("sc.workbuddyModel", model);
    const result = await invoke("workbuddy_extract_knowledge", {
      request: { previewId },
    });
    state.data = result.snapshot;
    state.workbuddySuggestedNodes = result.suggestedNodes || [];
    state.workbuddySuggestedPreviewId = previewId;
    state.workbuddyExtractionBusy = false;
    await openPreview(previewId);
    showToast(`模型已识别 ${result.addedCount} 个候选知识点`, "success");
  } catch (error) {
    if (status) status.textContent = `知识点识别失败：${formatError(error)}`;
    if (!automatic) showToast(formatError(error), "error");
  } finally {
    state.workbuddyExtractionBusy = false;
    buttons.forEach((button) => {
      button.disabled = false;
    });
  }
}

async function analyzePreviewWithWorkBuddy(previewId) {
  const select = document.getElementById("workbuddyMaterialModel");
  const result = document.getElementById("workbuddyMaterialResult");
  const button = modalRoot.querySelector("[data-action='analyze-workbuddy-material']");
  const model = select?.value.trim() || "";
  if (!model) {
    showToast("请选择可用的 WorkBuddy 模型", "error");
    return;
  }
  if (button) {
    button.disabled = true;
    button.textContent = "正在分析，请稍候…";
  }
  if (result) {
    result.classList.remove("error");
    result.textContent = "正在调用 WorkBuddy 模型分析资料。本次调用会消耗账号额度，请勿重复点击…";
  }
  try {
    const answer = await invoke("workbuddy_analyze_material", {
      request: { materialId: previewId, instruction: null },
    });
    if (result) {
      result.textContent = answer.text || "模型没有返回可显示内容";
    }
    showToast("资料分析完成", "success");
  } catch (error) {
    if (result) {
      result.classList.add("error");
      result.textContent = `分析失败：${formatError(error)}`;
    }
    showToast(formatError(error), "error");
  } finally {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("sparkles")}开始分析资料`;
    }
  }
}

async function commitPreview(previewId) {
  const modal = modalRoot.querySelector(".modal");
  if (!modal) return;
  const nodeId = modal.querySelector("#previewNode").value;
  const candidateIds = [...modal.querySelectorAll('input[name="candidate"]:checked')].map((input) => input.value);
  if (!candidateIds.length) {
    showToast("请至少选择一个候选知识点；若只保存来源，可先取消整个预览", "error");
    return;
  }
  const button = modal.querySelector("[data-action='commit-preview']");
  button.disabled = true;
  button.textContent = "正在入库…";
  try {
    state.data = await invoke("commit_preview", {
      request: { previewId, nodeId, candidateIds },
    });
    state.selectedNodeId = nodeId;
    state.view = "knowledge";
    closeModal();
    renderAll();
    document.getElementById("contentPane").scrollTop = 0;
    state.messages.push({
      role: "assistant",
      initial: true,
      summary: `已将 ${candidateIds.length} 个知识点直接挂到「${nodeById(nodeId)?.title || "当前节点"}」。内容已经进入知识树，收件箱不会保留；如需继续整理已有知识，请点击右上角“分析已有知识”。`,
    });
    renderAgentMessages();
    showToast(`已直接入库 ${candidateIds.length} 个知识点`, "success");
  } catch (error) {
    button.disabled = false;
    button.textContent = "确认并直接入库";
    showToast(formatError(error), "error");
  }
}

function openKnowledgeDetail(kpId) {
  const kp = kpById(kpId);
  if (!kp) return;
  const type = typeMeta(kp.kpType);
  const source = sourceForKnowledge(kp);
  const linkedSources = sourcesForKnowledge(kp);
  const sourceRows = linkedSources
    .map((item) => {
      const link = (state.data.kpSources || []).find(
        (candidate) => candidate.kpId === kp.id && candidate.sourceId === item.id,
      );
      return `<button class="knowledge-source-row" type="button" data-action="open-source" data-source-id="${escapeHtml(item.id)}">
        <span>${icon("link", 14)} ${escapeHtml(item.title)}</span>
        <small>${escapeHtml(truncate(link?.quote || kp.quote, 140))}</small>
      </button>`;
    })
    .join("");
  const node = nodeById(kp.nodeId);
  const revisions = (state.data.knowledgeRevisions || [])
    .filter((revision) => revision.knowledgeId === kp.id)
    .sort((a, b) => Number(b.revisionNumber) - Number(a.revisionNumber));
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="detailTitle">
        <header class="modal-head">
          <div>
            <div class="detail-type">${type.symbol} ${type.label} · ${difficultyLabel(kp.difficulty)}</div>
            <h2 id="detailTitle" class="detail-title">${escapeHtml(kp.canonicalName)}</h2>
            <p>${escapeHtml(node?.title || "未挂载")} · ${escapeHtml(source?.title || "本地知识")}</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <p>${escapeHtml(kp.definition)}</p>
          <blockquote class="quote-block">
            <div class="metric-label">${icon("quote", 12)} 原文引用</div>
            <p>${escapeHtml(kp.quote)}</p>
          </blockquote>
          ${linkedSources.length ? `<div class="knowledge-source-list"><div class="metric-label">${icon("link", 12)} ${linkedSources.length} 个可追溯来源</div>${sourceRows}</div>` : ""}
          <div class="detail-grid">
            <div class="detail-cell"><span>来源</span><strong>${escapeHtml(source?.title || "本地知识")}</strong></div>
            <div class="detail-cell"><span>来源位置</span><strong>${escapeHtml(source?.location || "本地")}</strong></div>
            <div class="detail-cell"><span>来源数量</span><strong>${linkedSources.length || 1}</strong></div>
            <div class="detail-cell"><span>别名</span><strong>${escapeHtml(kp.aliases?.join("、") || "无")}</strong></div>
            <div class="detail-cell"><span>标签</span><strong>${escapeHtml(kp.tags?.join("、") || "无")}</strong></div>
          </div>
          <div class="section-bar" style="margin-top:16px">
            <div><h2>修订历史</h2><p>共 ${revisions.length} 条</p></div>
          </div>
          <div class="revision-list">
            ${revisions.length ? revisions.map((revision) => `
              <div class="revision-item">
                <strong>#${revision.revisionNumber} · ${escapeHtml(revision.operation)}</strong>
                <small>${new Date(revision.createdAtMs).toLocaleString()} · ${escapeHtml(revision.reason || "未填写原因")}</small>
                <div><button class="button compact" type="button" data-action="restore-kp-revision" data-revision-id="${escapeHtml(revision.id)}">恢复此版本</button></div>
              </div>
            `).join("") : `<p class="source-excerpt">暂无修订记录。</p>`}
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button ghost" type="button" data-action="mark-kp-invalid" data-kp-id="${escapeHtml(kp.id)}" ${kp.status === "invalid" ? "disabled" : ""}>标记错误</button>
          <button class="button ghost" type="button" data-action="merge-kp" data-kp-id="${escapeHtml(kp.id)}">合并</button>
          <button class="button ghost" type="button" data-action="split-kp" data-kp-id="${escapeHtml(kp.id)}">拆分</button>
          <button class="button" type="button" data-action="edit-kp" data-kp-id="${escapeHtml(kp.id)}">编辑知识点</button>
          <button class="button" type="button" data-action="close-modal">关闭</button>
          <button class="button primary" type="button" data-action="open-node" data-node-id="${escapeHtml(kp.nodeId)}">${icon("folder-tree")}查看所在节点</button>
        </footer>
      </section>
    </div>
  `;
}

function openKnowledgeEditor(kpId, markInvalid = false) {
  const kp = kpById(kpId);
  if (!kp) return;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="kpEditTitle">
        <header class="modal-head">
          <div>
            <h2 id="kpEditTitle">编辑知识点</h2>
            <p>保存后会创建一条修订记录，来源引用保持不变。</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="form-field">
            <label for="kpEditName">名称</label>
            <input id="kpEditName" type="text" maxlength="200" value="${escapeHtml(kp.canonicalName)}">
          </div>
          <div class="detail-grid">
            <div class="form-field">
              <label for="kpEditType">类型</label>
              <select id="kpEditType">
                ${["Concept", "Method", "Case", "Tool"].map((type) => `<option value="${type}" ${kp.kpType === type ? "selected" : ""}>${typeMeta(type).label}</option>`).join("")}
              </select>
            </div>
            <div class="form-field">
              <label for="kpEditDifficulty">难度</label>
              <select id="kpEditDifficulty">
                ${[1, 2, 3, 4, 5].map((value) => `<option value="${value}" ${Number(kp.difficulty) === value ? "selected" : ""}>${difficultyLabel(value)}</option>`).join("")}
              </select>
            </div>
          </div>
          <div class="form-field">
            <label for="kpEditNode">挂载节点</label>
            <select id="kpEditNode">
              ${state.data.nodes.map((node) => `<option value="${escapeHtml(node.id)}" ${node.id === kp.nodeId ? "selected" : ""}>${"　".repeat(Math.max(0, node.depth - 1))}${escapeHtml(node.title)}</option>`).join("")}
            </select>
          </div>
          <div class="form-field">
            <label for="kpEditDefinition">定义</label>
            <textarea id="kpEditDefinition" rows="6">${escapeHtml(kp.definition)}</textarea>
          </div>
          <div class="form-field">
            <label for="kpEditQuote">原文依据</label>
            <textarea id="kpEditQuote" rows="4">${escapeHtml(kp.quote)}</textarea>
          </div>
          <div class="form-field">
            <label for="kpEditTags">标签（逗号分隔）</label>
            <input id="kpEditTags" type="text" value="${escapeHtml((kp.tags || []).join(", "))}">
          </div>
          <div class="form-field">
            <label for="kpEditAliases">别名（逗号分隔）</label>
            <input id="kpEditAliases" type="text" value="${escapeHtml((kp.aliases || []).join(", "))}">
          </div>
          <div class="form-field">
            <label for="kpEditReason">修订原因</label>
            <input id="kpEditReason" type="text" maxlength="120" value="${markInvalid ? "标记为错误内容" : ""}" placeholder="可选">
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="save-kp-edit"
            data-kp-id="${escapeHtml(kpId)}" data-status="${markInvalid ? "invalid" : kp.status || "stable"}">保存修订</button>
        </footer>
      </section>
    </div>
  `;
}

async function saveKnowledgeEditor() {
  const button = modalRoot.querySelector("[data-action='save-kp-edit']");
  const kpId = button?.dataset.kpId || "";
  const status = button?.dataset.status || "stable";
  if (button) button.disabled = true;
  const splitValues = (value) =>
    value.split(/[,，]/).map((item) => item.trim()).filter(Boolean);
  try {
    state.data = await invoke("update_knowledge_point", {
      request: {
        kpId,
        nodeId: document.getElementById("kpEditNode")?.value || "",
        canonicalName: document.getElementById("kpEditName")?.value.trim() || "",
        definition: document.getElementById("kpEditDefinition")?.value.trim() || "",
        kpType: document.getElementById("kpEditType")?.value || "Concept",
        difficulty: Number(document.getElementById("kpEditDifficulty")?.value || 2),
        tags: splitValues(document.getElementById("kpEditTags")?.value || ""),
        aliases: splitValues(document.getElementById("kpEditAliases")?.value || ""),
        quote: document.getElementById("kpEditQuote")?.value.trim() || "",
        status,
        reason: document.getElementById("kpEditReason")?.value.trim() || "",
      },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    renderAll();
    openKnowledgeDetail(kpId);
    showToast("知识点修订已保存", "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function restoreKnowledgeRevision(revisionId) {
  try {
    const result = await invoke("restore_knowledge_revision", {
      request: { revisionId },
    });
    state.data = result.snapshot;
    state.selectedNodeId = state.data.selectedNodeId;
    renderAll();
    openKnowledgeDetail(result.knowledgeId);
    showToast("历史修订已恢复，并生成新的恢复记录", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function splitPartMarkup(index, source = {}) {
  return `
    <fieldset class="split-part" data-split-index="${index}">
      <legend>拆分结果 ${index + 1}</legend>
      <div class="form-field">
        <label>名称</label>
        <input data-split-field="name" type="text" maxlength="200" value="${escapeHtml(source.canonicalName || "")}">
      </div>
      <div class="detail-grid">
        <div class="form-field">
          <label>类型</label>
          <select data-split-field="type">
            ${["Concept", "Method", "Case", "Tool"].map((type) => `<option value="${type}" ${(source.kpType || "Concept") === type ? "selected" : ""}>${typeMeta(type).label}</option>`).join("")}
          </select>
        </div>
        <div class="form-field">
          <label>难度</label>
          <select data-split-field="difficulty">
            ${[1, 2, 3, 4, 5].map((value) => `<option value="${value}" ${Number(source.difficulty || 2) === value ? "selected" : ""}>${difficultyLabel(value)}</option>`).join("")}
          </select>
        </div>
      </div>
      <div class="form-field"><label>独立定义</label><textarea data-split-field="definition" rows="3">${escapeHtml(source.definition || "")}</textarea></div>
      <div class="form-field"><label>原文依据</label><textarea data-split-field="quote" rows="2">${escapeHtml(source.quote || "")}</textarea></div>
      <div class="form-field"><label>标签（逗号分隔）</label><input data-split-field="tags" type="text" value="${escapeHtml((source.tags || []).join(", "))}"></div>
    </fieldset>
  `;
}

function openSplitKnowledgePoint(kpId) {
  const kp = kpById(kpId);
  if (!kp) return;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal" role="dialog" aria-modal="true" aria-labelledby="splitTitle">
        <header class="modal-head">
          <div><h2 id="splitTitle">拆分知识点</h2><p>原卡将被 ${2} 个独立知识点替换；原复习历史不会复制。</p></div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="gap-banner"><span>${icon("alert-circle")}</span><div><strong>${escapeHtml(kp.canonicalName)}</strong><p>${escapeHtml(kp.definition)}</p></div></div>
          <div id="splitParts">${splitPartMarkup(0, kp)}${splitPartMarkup(1, kp)}</div>
          <button class="button compact" type="button" data-action="add-split-part">添加拆分项</button>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="save-split-kp"
            data-kp-id="${escapeHtml(kp.id)}" data-node-id="${escapeHtml(kp.nodeId)}">确认拆分</button>
        </footer>
      </section>
    </div>
  `;
}

function addSplitPart() {
  const root = document.getElementById("splitParts");
  if (!root || root.querySelectorAll(".split-part").length >= 10) return;
  root.insertAdjacentHTML("beforeend", splitPartMarkup(root.querySelectorAll(".split-part").length));
}

async function saveSplitKnowledgePoint() {
  const button = modalRoot.querySelector("[data-action='save-split-kp']");
  const kpId = button?.dataset.kpId || "";
  const nodeId = button?.dataset.nodeId || "";
  const splitValues = (value) => value.split(/[,，]/).map((item) => item.trim()).filter(Boolean);
  const parts = [...modalRoot.querySelectorAll(".split-part")].map((part) => ({
    canonicalName: part.querySelector("[data-split-field='name']")?.value.trim() || "",
    definition: part.querySelector("[data-split-field='definition']")?.value.trim() || "",
    kpType: part.querySelector("[data-split-field='type']")?.value || "Concept",
    difficulty: Number(part.querySelector("[data-split-field='difficulty']")?.value || 2),
    quote: part.querySelector("[data-split-field='quote']")?.value.trim() || "",
    tags: splitValues(part.querySelector("[data-split-field='tags']")?.value || ""),
    aliases: [],
  })).filter((part) => part.canonicalName && part.definition && part.quote);
  if (parts.length < 2) {
    showToast("至少填写两个完整的拆分结果", "error");
    return;
  }
  if (button) button.disabled = true;
  try {
    state.data = await invoke("split_knowledge_point", {
      request: { kpId, nodeId, parts },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    closeModal();
    renderAll();
    showToast("知识点已拆分并建立新的复习卡", "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

function openMergeKnowledgePoint(kpId) {
  const kp = kpById(kpId);
  if (!kp) return;
  const candidates = state.data.knowledgePoints.filter(
    (item) => item.id !== kp.id && item.nodeId === kp.nodeId,
  );
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="mergeTitle">
        <header class="modal-head">
          <div><h2 id="mergeTitle">合并到「${escapeHtml(kp.canonicalName)}」</h2><p>被合并的知识点和其复习卡会被删除；来源引用会转挂到当前卡。</p></div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          ${candidates.length ? `<div class="candidate-list">${candidates.map((item) => `
            <label class="candidate-item">
              <input type="checkbox" data-merge-kp-id="${escapeHtml(item.id)}">
              <span><strong>${escapeHtml(item.canonicalName)}</strong><p>${escapeHtml(item.definition)}</p><small>${escapeHtml(nodeById(item.nodeId)?.title || "未挂载")}</small></span>
            </label>
          `).join("")}</div>` : `<p class="source-excerpt">当前节点没有可合并的其他知识点。</p>`}
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="save-merge-kp" data-kp-id="${escapeHtml(kp.id)}" ${candidates.length ? "" : "disabled"}>确认合并并删除所选卡</button>
        </footer>
      </section>
    </div>
  `;
}

async function saveMergeKnowledgePoint() {
  const button = modalRoot.querySelector("[data-action='save-merge-kp']");
  const sourceKpIds = [...modalRoot.querySelectorAll("[data-merge-kp-id]:checked")].map(
    (input) => input.dataset.mergeKpId,
  );
  if (!sourceKpIds.length) {
    showToast("请选择至少一个要合并的知识点", "error");
    return;
  }
  if (button) button.disabled = true;
  try {
    state.data = await invoke("merge_knowledge_points", {
      request: { targetKpId: button?.dataset.kpId || "", sourceKpIds },
    });
    state.selectedNodeId = state.data.selectedNodeId;
    closeModal();
    renderAll();
    showToast("知识点已合并，来源与修订记录已保留", "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

function openSourceDetail(sourceId) {
  const source = sourceById(sourceId);
  if (!source) return;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="sourceTitle">
        <header class="modal-head">
          <div>
            <span class="chip">${escapeHtml(source.format)}</span>
            <h2 id="sourceTitle" style="margin-top:8px">${escapeHtml(source.title)}</h2>
            <p>${escapeHtml(source.platform)} · ${escapeHtml(source.author)} · ${escapeHtml(source.addedAt)}</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="preview-meta">
            <span class="chip success">解析置信度 ${source.confidence}%</span>
            <span class="chip">${source.charCount.toLocaleString()} 字符</span>
          </div>
          <blockquote class="quote-block">
            <div class="metric-label">${icon("quote", 12)} 正文摘录</div>
            <p>${escapeHtml(source.excerpt)}</p>
          </blockquote>
          <div class="detail-grid">
            <div class="detail-cell"><span>原始位置</span><strong>${escapeHtml(source.location)}</strong></div>
            <div class="detail-cell"><span>来源平台</span><strong>${escapeHtml(source.platform)}</strong></div>
          </div>
        </div>
        <footer class="modal-actions"><button class="button" type="button" data-action="close-modal">关闭</button></footer>
      </section>
    </div>
  `;
}

async function submitAgent(event) {
  event.preventDefault();
  const text = agentInput.value.trim();
  if (!text || state.agentBusy) return;
  const selected = selectedNode();
  if (!selected) return;
  const modeSelect = document.getElementById("agentMode");
  const intent = state.agentIntent;
  state.agentIntent = "";
  const inboxWrite =
    intent === "organize_inbox" ||
    (!intent && isInboxWriteIntent(text));
  if (inboxWrite && modeSelect) modeSelect.value = "local";
  state.messages.push({ role: "user", text });
  agentInput.value = "";
  agentInput.style.height = "";
  if (inboxWrite && !state.data.previews.length) {
    state.messages.push({
      role: "assistant",
      result: {
        runId: "local-empty-inbox",
        state: "done",
        termination: "GoalReached",
        summary:
          "收件箱为空，无需整理。请先点击左下角「采集收件箱」导入 PDF、Word、Markdown、HTML 或 JSON；导入成功后再执行整理。",
        plan: [],
        steps: [],
        canApply: false,
        applyLabel: "",
        mode: "local",
        warnings: ["整理收件箱属于本地写操作，不会调用在线多 Agent。"],
      },
    });
    renderAgentMessages();
    showToast("收件箱为空，没有需要整理的内容", "success");
    return;
  }
  state.agentBusy = true;
  startAgentProgress();
  renderAgentMessages();
  try {
    const result = await invoke("run_agent", {
      request: {
        goal: text,
        selectedNodeId: selected.id,
        mode: modeSelect?.value || "auto",
        intent: intent || null,
      },
    });
    state.messages.push({ role: "assistant", result });
  } catch (error) {
    state.messages.push({
      role: "assistant",
      result: {
        summary: `执行失败：${formatError(error)}`,
        plan: [],
        steps: [],
        canApply: false,
      },
    });
  } finally {
    stopAgentProgress();
    state.agentBusy = false;
    renderAgentMessages();
  }
}

function startAgentProgress() {
  stopAgentProgress();
  state.agentRun = {
    runId: "pending",
    phase: "starting",
    role: "协调员",
    label: "正在启动 Agent 任务",
    elapsedMs: 0,
    startedAtMs: Date.now(),
    cancelRequested: false,
  };
  state.agentProgressTimer = window.setInterval(() => {
    if (!state.agentRun) return;
    state.agentRun.elapsedMs = Date.now() - state.agentRun.startedAtMs;
    renderAgentMessages();
  }, 500);
}

function stopAgentProgress() {
  if (state.agentProgressTimer) {
    window.clearInterval(state.agentProgressTimer);
    state.agentProgressTimer = null;
  }
  state.agentRun = null;
}

async function cancelAgentRun() {
  const runId = state.agentRun?.runId;
  if (!runId || runId === "pending" || state.agentRun?.cancelRequested) return;
  state.agentRun.cancelRequested = true;
  state.agentRun.label = "正在停止任务，等待后端确认…";
  renderAgentMessages();
  try {
    const cancelled = await invoke("agent_cancel", {
      request: { runId },
    });
    if (!cancelled) showToast("该 Agent 任务已经结束");
  } catch (error) {
    state.agentRun.cancelRequested = false;
    state.agentRun.label = "停止请求失败，任务仍在运行";
    renderAgentMessages();
    showToast(formatError(error), "error");
  }
}

function isInboxWriteIntent(text) {
  const compact = text.replace(/\s+/g, "");
  return (
    compact.includes("收件箱") &&
    ["整理", "挂载", "入库", "合并", "分类"].some((action) =>
      compact.includes(action),
    )
  );
}

function startExistingKnowledgeAnalysis() {
  const node = selectedNode();
  if (!node) return;
  if (!(state.workbuddy.connected && state.workbuddy.model) && !state.llm.configured) {
    showToast("请先选择 WorkBuddy 系统模型", "error");
    void openLlmSettings();
    return;
  }
  const knowledgeCount = knowledgeForNode(node.id).length;
  if (!knowledgeCount) {
    showToast("当前分支没有可分析的知识点，请先采集或新建知识点", "error");
    return;
  }
  const modeSelect = document.getElementById("agentMode");
  if (modeSelect) modeSelect.value = "multi";
  agentInput.value = `请整理当前「${node.title}」分支已有的 ${knowledgeCount} 个知识点：先识别重复、冲突和资料缺口，再按清晰主题提出 3–6 个子节点，并列出每个知识点应归属的节点、理由和需要保留的来源。输出一份可审核的知识树重组方案，不要声称已经修改知识树。`;
  state.agentOpen = true;
  applyPanelState();
  document.getElementById("agentForm").requestSubmit();
}

function openApplyConfirmation() {
  const verifiedPreviews = state.data.previews.filter((preview) =>
      preview.candidates.some(candidateReady),
  );
  const candidateCount = verifiedPreviews.reduce(
    (sum, preview) =>
      sum + preview.candidates.filter(candidateReady).length,
    0,
  );
  const draftCount = state.data.previews.reduce(
    (sum, preview) =>
      sum + preview.candidates.filter((candidate) => !candidateReady(candidate)).length,
    0,
  );
  const node = selectedNode();
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="applyTitle">
        <header class="modal-head">
          <div>
            <h2 id="applyTitle">确认把收件箱整理到「${escapeHtml(node?.title || "")}」</h2>
            <p>将写入 ${verifiedPreviews.length} 个来源与 ${candidateCount} 个高质量知识点</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="gap-banner">
            <span>${icon("shield")}</span>
            <div>
              <strong>本次只做本地挂载</strong>
              <p>不会调用云模型，也不会执行不可逆的知识点合并。${draftCount ? `另有 ${draftCount} 条待修正或低质量候选会继续留在收件箱，需逐条核对。` : "所有写入都保留来源引用，可继续在知识树中检查。"}</p>
            </div>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button ghost" type="button" data-action="close-modal">先不改</button>
          <button class="button primary" type="button" data-action="commit-all" ${candidateCount ? "" : "disabled"}>${icon("check")}批准并执行</button>
        </footer>
      </section>
    </div>
  `;
}

async function commitAllPreviews() {
  const node = selectedNode();
  if (!node) return;
  const button = modalRoot.querySelector("[data-action='commit-all']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在整理…";
  }
  try {
    state.data = await invoke("commit_all_previews", { request: { nodeId: node.id } });
    state.selectedNodeId = node.id;
    state.view = "knowledge";
    closeModal();
    renderAll();
    state.messages.push({
      role: "assistant",
      initial: true,
      summary: `整理已完成，内容已挂到「${node.title}」。建议打开来源核对引用，再进行知识点纠错或合并。`,
    });
    renderAgentMessages();
    showToast("收件箱整理完成", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.textContent = "批准并执行";
    }
    showToast(formatError(error), "error");
  }
}

async function rateReview(rating) {
  const review = state.data.reviews.find((item) => item.due);
  if (!review) return;
  try {
    state.data = await invoke("rate_review", {
      request: { kpId: review.kpId, rating },
    });
    state.showReviewAnswer = false;
    renderAll();
    showToast("复习记录已保存", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function maybeOpenStyleOnboarding() {
  if (
    !state.data ||
    state.data.responseStyle?.completed ||
    sessionStorage.getItem("sc.styleDeferred") === "1" ||
    modalRoot.innerHTML
  ) {
    return;
  }
  try {
    await openResponseStyleQuiz(false);
  } catch (error) {
    showToast(`对话风格问卷暂时无法加载：${formatError(error)}`, "error");
  }
}

async function ensureResponseStyleQuestionnaire() {
  if (!state.responseStyleQuestionnaire) {
    state.responseStyleQuestionnaire = await invoke("response_style_questionnaire");
  }
  return state.responseStyleQuestionnaire;
}

async function openResponseStyleQuiz(returnToSettings = false) {
  await ensureResponseStyleQuestionnaire();
  state.styleQuiz = {
    index: 0,
    answers: {},
    result: null,
    returnToSettings,
    saving: false,
  };
  renderResponseStyleQuiz();
}

function renderResponseStyleQuiz() {
  const questionnaire = state.responseStyleQuestionnaire;
  if (!questionnaire?.questions?.length) return;
  const result = state.styleQuiz.result;
  if (result) {
    renderResponseStyleResult(result);
    return;
  }
  const question = questionnaire.questions[state.styleQuiz.index];
  const selected = state.styleQuiz.answers[question.id];
  const progress = ((state.styleQuiz.index + 1) / questionnaire.questions.length) * 100;
  const isLast = state.styleQuiz.index === questionnaire.questions.length - 1;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow style-modal" data-style-quiz="1" role="dialog" aria-modal="true" aria-labelledby="styleQuizTitle">
        <header class="modal-head">
          <div>
            <p class="style-step-label">对话偏好 · ${state.styleQuiz.index + 1} / ${questionnaire.questions.length}</p>
            <h2 id="styleQuizTitle">让回答更符合你的思考方式</h2>
            <p>这不是心理诊断；它只决定回答的语气、结构和建议方式。</p>
          </div>
          <button class="icon-button" type="button" data-action="style-skip" aria-label="稍后设置">${icon("x")}</button>
        </header>
        <div class="style-progress" aria-label="问卷进度 ${Math.round(progress)}%">
          <span style="--progress:${progress}%"></span>
        </div>
        <div class="modal-body">
          <div class="style-question-meta">${escapeHtml(question.dimension)}</div>
          <h3 class="style-question">${escapeHtml(question.prompt)}</h3>
          <div class="style-choices" role="radiogroup" aria-labelledby="styleQuizTitle">
            ${question.options
              .map(
                (option, index) => `
                  <button class="style-choice ${selected === option.id ? "selected" : ""}"
                    type="button" role="radio" aria-checked="${selected === option.id}"
                    data-action="style-answer" data-option-id="${escapeHtml(option.id)}">
                    <span class="style-choice-number">${index + 1}</span>
                    <span>${escapeHtml(option.label)}</span>
                    <span class="style-choice-check">${selected === option.id ? icon("check", 16) : ""}</span>
                  </button>
                `,
              )
              .join("")}
          </div>
          <p class="style-keyboard-hint">可按数字键 1 / 2 选择。随时可以稍后设置。</p>
        </div>
        <footer class="modal-actions style-quiz-actions">
          <button class="button ghost" type="button" data-action="style-skip">稍后设置</button>
          <div class="style-action-group">
            <button class="button" type="button" data-action="style-back" ${state.styleQuiz.index === 0 ? "disabled" : ""}>上一题</button>
            <button class="button primary" type="button" data-action="style-next" ${selected ? "" : "disabled"}>
              ${isLast ? "保存并查看结果" : "下一题"}
            </button>
          </div>
        </footer>
      </section>
    </div>
  `;
  window.setTimeout(
    () =>
      modalRoot
        .querySelector(selected ? ".style-choice.selected" : ".style-choice")
        ?.focus(),
    0,
  );
}

function selectStyleAnswer(optionId) {
  const question = state.responseStyleQuestionnaire?.questions?.[state.styleQuiz.index];
  if (!question || !question.options.some((option) => option.id === optionId)) return;
  state.styleQuiz.answers[question.id] = optionId;
  renderResponseStyleQuiz();
}

function previousStyleQuestion() {
  if (state.styleQuiz.index === 0) return;
  state.styleQuiz.index -= 1;
  renderResponseStyleQuiz();
}

function nextStyleQuestion() {
  const questionnaire = state.responseStyleQuestionnaire;
  const question = questionnaire?.questions?.[state.styleQuiz.index];
  if (!question || !state.styleQuiz.answers[question.id]) return;
  if (state.styleQuiz.index < questionnaire.questions.length - 1) {
    state.styleQuiz.index += 1;
    renderResponseStyleQuiz();
    return;
  }
  void saveResponseStyleAnswers();
}

async function saveResponseStyleAnswers() {
  if (state.styleQuiz.saving) return;
  const questionnaire = state.responseStyleQuestionnaire;
  const answers = questionnaire.questions.map((question) => ({
    questionId: question.id,
    optionId: state.styleQuiz.answers[question.id],
  }));
  if (answers.some((answer) => !answer.optionId)) {
    showToast("请先完成全部题目", "error");
    return;
  }
  state.styleQuiz.saving = true;
  const button = modalRoot.querySelector("[data-action='style-next']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在生成结果…";
  }
  try {
    state.data = await invoke("save_response_style", { request: { answers, manualType: null } });
    state.styleQuiz.result = state.data.responseStyle;
    renderAll();
    renderResponseStyleQuiz();
  } catch (error) {
    state.styleQuiz.saving = false;
    const current = modalRoot.querySelector("[data-action='style-next']");
    if (current) {
      current.disabled = false;
      current.textContent = "保存并查看结果";
    }
    showToast(formatError(error), "error");
  }
}

function renderResponseStyleResult(profile) {
  const scores = profile.scores || {};
  const dimensions = [
    ["energy", "表达与互动", "I", "E"],
    ["information", "信息偏好", "N", "S"],
    ["decisions", "建议方式", "F", "T"],
    ["lifestyle", "推进节奏", "P", "J"],
  ]
    .map(([key, label, low, high]) => {
      const score = Number(scores[key] || 0);
      const pole = score >= 0 ? high : low;
      return `<div class="style-score">
        <span>${label}</span>
        <strong>${pole}</strong>
        <span class="style-score-scale"><i style="--score:${Math.abs(score) / 3}"></i></span>
      </div>`;
    })
    .join("");
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow style-modal" data-style-quiz="1" role="dialog" aria-modal="true" aria-labelledby="styleResultTitle">
        <header class="modal-head">
          <div>
            <p class="style-step-label">问卷已完成</p>
            <h2 id="styleResultTitle">你的默认对话风格</h2>
            <p>结果用于调整表达方式，不改变事实核查、隐私与写入确认。</p>
          </div>
          <button class="icon-button" type="button" data-action="style-finish" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body" aria-live="polite">
          <div class="style-result-card">
            <span class="style-result-kicker">${escapeHtml(profile.group)}</span>
            <div class="style-result-title">
              <strong>${escapeHtml(profile.personalityType)}</strong>
              <span>${escapeHtml(profile.name)}</span>
            </div>
            <p>${escapeHtml(styleTypeSummary(profile.personalityType))}</p>
          </div>
          <div class="style-scores">${dimensions}</div>
          <div class="gap-banner style-policy">
            <span>${icon("shield")}</span>
            <div>
              <strong>风格不会覆盖安全边界</strong>
              <p>风险、不确定性、来源和需要确认的操作仍会明确说明。你可以在设置中随时重测或手动选择。</p>
            </div>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button ghost" type="button" data-action="style-restart">重新测试</button>
          <button class="button primary" type="button" data-action="style-finish">使用这个风格</button>
        </footer>
      </section>
    </div>
  `;
  window.setTimeout(() => modalRoot.querySelector("[data-action='style-finish']")?.focus(), 0);
}

function styleTypeSummary(personalityType) {
  return (
    state.responseStyleQuestionnaire?.types?.find(
      (type) => type.personalityType === personalityType,
    )?.summary || "仅调整回答的语气、结构和建议方式。"
  );
}

function skipResponseStyleQuiz() {
  const returnToSettings = state.styleQuiz.returnToSettings;
  sessionStorage.setItem("sc.styleDeferred", "1");
  if (returnToSettings) void openLlmSettings();
  else closeModal();
}

function closeResponseStyleQuiz() {
  if (state.styleQuiz.returnToSettings) {
    void openLlmSettings();
  } else {
    closeModal();
    showToast(`对话风格已设为 ${state.data.responseStyle.personalityType}`, "success");
  }
}

function renderResponseStyleSetting() {
  const profile = state.data.responseStyle;
  const types = state.responseStyleQuestionnaire?.types || [];
  const groups = ["分析家", "守护者", "理想家", "探险家"];
  const options = groups
    .map((group) => {
      const items = types
        .filter((type) => type.group === group)
        .map(
          (type) =>
            `<option value="${escapeHtml(type.personalityType)}" ${profile.personalityType === type.personalityType ? "selected" : ""}>${escapeHtml(type.personalityType)} · ${escapeHtml(type.name)}</option>`,
        )
        .join("");
      return `<optgroup label="${escapeHtml(group)}">${items}</optgroup>`;
    })
    .join("");
  return `
    <div class="section-bar" style="margin-top:18px">
      <div>
        <h2>对话风格</h2>
        <p>根据偏好调整语气、回答结构和建议方式；不会替代事实与安全判断。</p>
      </div>
    </div>
    <div class="style-setting-card">
      <div class="style-setting-copy">
        <span class="style-setting-icon">${icon("bot", 20)}</span>
        <div>
          <strong>${profile.completed ? `${escapeHtml(profile.personalityType)} · ${escapeHtml(profile.name)}` : "尚未设置，当前使用中性表达"}</strong>
          <p>${profile.completed ? `${escapeHtml(profile.group)} · ${profile.source === "manual" ? "手动选择" : "问卷结果"}` : "完成 12 道选择题，获得更贴近你的默认回答风格。"}</p>
        </div>
      </div>
      <button class="button compact" type="button" data-action="style-settings-open">${profile.completed ? "重新测试" : "开始问卷"}</button>
    </div>
    <div class="style-manual-row">
      <label for="responseStyleManual">直接选择类型</label>
      <select id="responseStyleManual">${options}</select>
      <button class="button compact" type="button" data-action="style-manual-save">保存选择</button>
    </div>
  `;
}

async function saveManualResponseStyle() {
  const select = modalRoot.querySelector("#responseStyleManual");
  const manualType = select?.value;
  if (!manualType) return;
  const button = modalRoot.querySelector("[data-action='style-manual-save']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在保存…";
  }
  try {
    state.data = await invoke("save_response_style", {
      request: { answers: [], manualType },
    });
    renderAll();
    await openLlmSettings();
    showToast("对话风格已更新", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.textContent = "保存选择";
    }
    showToast(formatError(error), "error");
  }
}

async function openLlmSettings() {
  let config = state.llm;
  let agents = [];
  let workbuddy = state.workbuddy;
  let workbuddyModels = state.workbuddyModels;
  try {
    await ensureResponseStyleQuestionnaire();
    config = await invoke("llm_config_get");
    state.llm = config;
    agents = await invoke("external_agent_status");
    workbuddy = await invoke("workbuddy_status");
    state.workbuddy = workbuddy;
  } catch (error) {
    showToast(formatError(error), "error");
  }
  if (workbuddy.connected) {
    try {
      workbuddyModels = await invoke("workbuddy_models");
      state.workbuddyModels = workbuddyModels;
      if (!workbuddy.model && workbuddyModels.length) {
        workbuddy = await invoke("workbuddy_model_save", {
          request: { model: workbuddyModels[0].id },
        });
        state.workbuddy = workbuddy;
      }
    } catch (error) {
      showToast(`WorkBuddy 模型目录读取失败：${formatError(error)}`, "error");
    }
  }
  if (workbuddy.connected && !state.workbuddyProfile) {
    try {
      state.workbuddyProfile = await invoke("workbuddy_profile");
    } catch (error) {
      showToast(`WorkBuddy 账号信息读取失败：${formatError(error)}`, "error");
      await refreshWorkBuddyStatus();
      workbuddy = state.workbuddy;
    }
  }
  const agentCards = agents.length
    ? agents
        .map(
          (agent) => `
            <div class="status-item ${agent.ready ? "" : "offline"}">
              <span class="status-item-icon">${icon(agent.synced ? "check-circle" : "bot")}</span>
              <div>
                <strong>${escapeHtml(agent.name)}</strong>
                <span>${agent.ready
                  ? agent.synced
                    ? "已写入星际学伴知识块"
                    : "已检测到安装，尚未同步"
                  : escapeHtml(agent.error || "未检测到安装")}</span>
              </div>
              <button class="button compact ${agent.synced ? "ghost" : ""}" type="button"
                data-action="${agent.synced ? "clear-external" : "sync-external"}"
                data-agent-id="${escapeHtml(agent.agentId)}" ${agent.ready ? "" : "disabled"}>
                ${agent.synced ? "清理" : "同步"}
              </button>
            </div>`,
        )
        .join("")
    : `<p class="source-excerpt">没有检测到可同步的外部 Agent。内部 Agent 不依赖这些目录。</p>`;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal" role="dialog" aria-modal="true" aria-labelledby="llmTitle">
        <header class="modal-head">
          <div>
            <h2 id="llmTitle">模型与 Agent 设置</h2>
            <p>WorkBuddy 是系统统一模型通道；兼容 API 仅作为备用。</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="gap-banner">
            <span>${icon(state.modelHealth?.status === "ready" ? "check-circle" : "alert-circle")}</span>
            <div>
              <strong>统一模型状态：${escapeHtml(modelHealthLabel())}</strong>
              <p>${escapeHtml(formatError(state.modelHealth?.errorMessage || "资料识别、资料分析和右侧 Agent 对话框共用这一个模型通道。"))}</p>
            </div>
          </div>
          ${renderResponseStyleSetting()}
          ${renderWorkBuddySettings()}
          <div class="section-bar" style="margin-top:18px">
            <div>
              <h2>兼容 API 备用通道</h2>
              <p>仅在 WorkBuddy 未连接时使用。API Key 保存到系统凭据库。</p>
            </div>
          </div>
          <div class="detail-grid">
            <div class="form-field">
              <label for="llmBaseUrl">Base URL</label>
              <input id="llmBaseUrl" type="url" value="${escapeHtml(config.baseUrl || "https://api.deepseek.com/v1")}" placeholder="https://api.deepseek.com/v1">
            </div>
            <div class="form-field">
              <label for="llmModel">模型名称</label>
              <input id="llmModel" type="text" value="${escapeHtml(config.model || "deepseek-chat")}" placeholder="deepseek-chat">
            </div>
          </div>
          <div class="form-field">
            <label for="llmApiKey">API Key ${config.configured ? "（已保存，留空则不修改）" : ""}</label>
            <input id="llmApiKey" type="password" autocomplete="off" placeholder="${config.configured ? "••••••••••••" : "输入 API Key"}">
          </div>
          <div class="provider-presets">
            <button type="button" data-action="preset-llm" data-provider="deepseek">DeepSeek</button>
            <button type="button" data-action="preset-llm" data-provider="openai">OpenAI</button>
            <button type="button" data-action="preset-llm" data-provider="qwen">通义千问</button>
          </div>
          <div class="llm-actions">
            <button class="button primary" type="button" data-action="save-llm">${icon("check")}保存配置</button>
            <button class="button" type="button" data-action="test-llm">${icon("link")}测试连接</button>
            ${config.configured ? `<button class="button ghost" type="button" data-action="clear-llm-key">清除 Key</button>` : ""}
          </div>
          <div class="section-bar" style="margin-top:18px">
            <div>
              <h2>外部 Agent 兼容同步</h2>
              <p>可选功能；内部 Agent 直接读取本地知识，不需要这些同步。</p>
            </div>
          </div>
          <div class="status-list">${agentCards}</div>
          <div class="llm-actions" style="margin-top:12px">
            <button class="button" type="button" data-action="export-capsule">${icon("download")}导出知识胶囊</button>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button primary" type="button" data-action="close-modal">完成</button>
        </footer>
      </section>
    </div>
  `;
}

function renderWorkBuddySettings() {
  const account = state.workbuddy || {};
  const profile = state.workbuddyProfile;
  const taskAvailable = Boolean(account.capabilities?.tasks?.available);
  const nickname =
    profile?.nickname ||
    profile?.data?.nickname ||
    profile?.user?.nickname ||
    (account.connected ? "WorkBuddy 账号已连接" : "尚未连接账号");
  const result = state.workbuddyResult
    ? `<div class="workbuddy-result">${escapeHtml(
        formatWorkBuddyResult(state.workbuddyResult),
      )}</div>`
    : "";
  const qr = state.workbuddyQr;
  const qrPanel =
    qr && !account.connected
      ? `<div class="workbuddy-qr-card">
          ${renderWorkBuddyQr(qr.modules)}
          <div>
            <strong>使用手机微信扫一扫</strong>
            <p>扫描后按 WorkBuddy 页面提示完成授权，电脑端会自动接入，无需在手机打开本机地址。</p>
            <span data-workbuddy-qr-status>${escapeHtml(state.workbuddyQrStatus || "等待手机扫码…")}</span>
            <button class="copy-button" type="button" data-action="check-workbuddy-login">我已授权，检查结果</button>
            <button class="copy-button" type="button" data-action="copy-workbuddy-qr-link"
              data-copy-value="${escapeHtml(qr.qrUrl)}">复制扫码链接</button>
          </div>
        </div>`
      : "";
  return `
    <div class="section-bar" style="margin-top:18px">
      <div>
        <h2>WorkBuddy 账号与云端任务</h2>
        <p>账号密钥只保存在 Broker 服务端；桌面端仅保存短期 Broker 会话。</p>
      </div>
    </div>
    <p class="source-excerpt">登录服务由应用自动配置。点击登录后会直接生成二维码，无需填写服务地址。</p>
    <div class="gap-banner">
      <span>${icon(account.connected ? "check-circle" : "alert-circle")}</span>
      <div>
        <strong>${escapeHtml(nickname)}</strong>
        <p>${escapeHtml(account.message || "")}</p>
      </div>
    </div>
    ${renderWorkBuddyCapabilities(account)}
    ${
      account.connected
        ? `<div class="form-field">
            <label for="workbuddyGlobalModel">系统全局模型</label>
            <select id="workbuddyGlobalModel" data-global-workbuddy-model>
              ${
                state.workbuddyModels.length
                  ? state.workbuddyModels
                      .map(
                        (model) =>
                          `<option value="${escapeHtml(model.id)}" ${model.id === account.model ? "selected" : ""}>${escapeHtml(model.name)}${
                            Number.isFinite(model.creditMultiplier)
                              ? ` · x${Number(model.creditMultiplier).toFixed(2)}`
                              : ""
                          }</option>`,
                      )
                      .join("")
                  : `<option value="">正在读取可用模型…</option>`
              }
            </select>
            <p class="source-excerpt">资料识别、资料分析和 Agent 对话框都使用此模型。</p>
          </div>`
        : ""
    }
    <div class="llm-actions">
      ${
        account.connected
          ? `<button class="button" type="button" data-action="refresh-workbuddy-profile">${icon("refresh")}刷新账号</button>
             <button class="button ghost" type="button" data-action="disconnect-workbuddy">断开账号</button>`
          : qr
            ? `<button class="button ghost" type="button" data-action="cancel-workbuddy-qr">取消扫码</button>`
            : `<button class="button primary" type="button" data-action="scan-workbuddy">${icon("link")}登录 WorkBuddy 并生成二维码</button>
               <button class="button" type="button" data-action="connect-workbuddy">使用电脑浏览器登录</button>`
      }
    </div>
    ${qrPanel}
    <p class="source-excerpt">公开 Open API 不提供实时积分余额或消费流水。积分余额请在 WorkBuddy 官方账户查看；这里的兑换码操作只会向当前账号发放积分。</p>
    ${
      account.connected
        ? `
          <div class="workbuddy-panel">
            <div class="form-field">
              <label for="workbuddyTaskName">云端任务名称（可选）</label>
              <input id="workbuddyTaskName" type="text" maxlength="120" placeholder="例如：整理本周学习材料">
            </div>
            <div class="form-field">
              <label for="workbuddyTaskPrompt">云端任务指令</label>
              <textarea id="workbuddyTaskPrompt" maxlength="12000" placeholder="描述要交给 WorkBuddy 云端执行的任务。任务费用由 WorkBuddy 账户按其规则结算。"></textarea>
            </div>
            <div class="llm-actions">
              <button class="button primary" type="button" data-action="create-workbuddy-task" ${taskAvailable ? "" : "disabled"}>${icon("sparkles")}创建云端任务</button>
              <button class="button" type="button" data-action="list-workbuddy-tasks" ${taskAvailable ? "" : "disabled"}>${icon("refresh")}刷新任务列表</button>
            </div>
            <div class="workbuddy-inline">
              <div class="form-field">
                <label for="workbuddyTaskId">任务 ID</label>
                <input id="workbuddyTaskId" type="text" inputmode="numeric" placeholder="输入列表中的任务 ID">
              </div>
              <button class="button" type="button" data-action="get-workbuddy-task" ${taskAvailable ? "" : "disabled"}>${icon("search")}查询任务</button>
            </div>
            <div class="workbuddy-inline">
              <div class="form-field">
                <label for="workbuddyRedeemCode">兑换码</label>
                <input id="workbuddyRedeemCode" type="password" autocomplete="off" placeholder="一次性兑换码">
              </div>
              <button class="button" type="button" data-action="redeem-workbuddy-code">${icon("star")}发放积分</button>
            </div>
            ${result}
          </div>
        `
        : ""
    }
  `;
}

function renderWorkBuddyCapabilities(account) {
  const capabilities = account.capabilities || {};
  const items = [
    ["chat", "模型对话", capabilities.chat],
    ["material", "资料提取", capabilities.material],
    ["tasks", "云端任务", capabilities.tasks],
    ["credits", "积分操作", capabilities.credits],
  ];
  return `<div class="workbuddy-capabilities" aria-label="WorkBuddy 能力状态">
    ${items
      .map(([key, label, capability]) => {
        const stateLabel = capability?.available
          ? "可用"
          : capability?.status === "limited"
            ? "部分可用"
            : capability?.status === "requires_login"
              ? "需登录"
              : "不可用";
        return `<article class="workbuddy-capability ${capability?.available ? "available" : ""}" data-capability="${key}">
          <div><strong>${label}</strong><span>${stateLabel}</span></div>
          <p>${escapeHtml(capability?.message || "等待能力检查")}</p>
        </article>`;
      })
      .join("")}
  </div>`;
}

function formatWorkBuddyResult(value) {
  if (!value || typeof value !== "object") return String(value || "");
  const task = value.task || value.data?.task || value.data || {};
  const taskId = task.id || task.taskId || value.taskId || value.task_id;
  const status = task.status || value.status;
  const message = value.message || value.data?.message;
  return [
    message,
    taskId ? `任务 ID：${taskId}` : "",
    status ? `状态：${status}` : "",
  ].filter(Boolean).join(" · ") || "WorkBuddy 请求已完成，请刷新列表查看最新状态。";
}

function renderWorkBuddyQr(modules) {
  if (!Array.isArray(modules) || !modules.length) return "";
  const size = modules.length;
  const quiet = 4;
  const total = size + quiet * 2;
  const cells = [];
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      if (modules[y]?.[x]) {
        cells.push(`<i class="dark" style="grid-column:${x + quiet + 1};grid-row:${y + quiet + 1}"></i>`);
      }
    }
  }
  return `<div class="workbuddy-qr" id="workbuddyQrCode" role="img"
    aria-label="WorkBuddy 手机微信扫码登录二维码"
    style="grid-template-columns:repeat(${total},1fr);grid-template-rows:repeat(${total},1fr);width:min(100%,${total * 6}px)">
    ${cells.join("")}
  </div>`;
}

function clearWorkBuddyQrTimer() {
  if (state.workbuddyQrTimer != null) {
    window.clearTimeout(state.workbuddyQrTimer);
    state.workbuddyQrTimer = null;
  }
}

function scheduleWorkBuddyQrPoll(delay) {
  clearWorkBuddyQrTimer();
  if (!state.workbuddyQr) return;
  state.workbuddyQrTimer = window.setTimeout(
    pollWorkBuddyQrLogin,
    Math.max(750, Math.min(Number(delay) || 1500, 5000)),
  );
}

function updateWorkBuddyQrStatus(message) {
  state.workbuddyQrStatus = message;
  const element = modalRoot.querySelector("[data-workbuddy-qr-status]");
  if (element) element.textContent = message;
}

async function startWorkBuddyQrLogin() {
  const button = modalRoot.querySelector("[data-action='scan-workbuddy']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在生成二维码…";
  }
  clearWorkBuddyQrTimer();
  state.workbuddyQr = null;
  state.workbuddyQrStatus = "正在生成二维码…";
  try {
    const qr = await invoke("workbuddy_qr_start");
    state.workbuddyQr = {
      ...qr,
      expiresAt: Date.now() + Number(qr.expiresIn || 300) * 1000,
    };
    state.workbuddyQrStatus = "等待手机微信扫码…";
    await openLlmSettings();
    scheduleWorkBuddyQrPoll(qr.pollAfterMs);
    showToast("请使用手机微信扫描桌面二维码", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("link")}登录 WorkBuddy 并生成二维码`;
    }
    showToast(formatError(error), "error");
  }
}

async function pollWorkBuddyQrLogin() {
  clearWorkBuddyQrTimer();
  if (!state.workbuddyQr || state.workbuddyQrBusy) return;
  const settingsOpen = Boolean(modalRoot.innerHTML);
  if (Date.now() >= state.workbuddyQr.expiresAt) {
    state.workbuddyQr = null;
    state.workbuddyQrStatus = "";
    if (settingsOpen) await openLlmSettings();
    showToast("二维码已过期，请重新生成", "error");
    return;
  }
  state.workbuddyQrBusy = true;
  try {
    const result = await invoke("workbuddy_qr_poll");
    updateWorkBuddyQrStatus(result.message || "等待手机微信扫码…");
    if (result.status === "ready") {
      state.workbuddyProfile = result.profile || null;
      state.workbuddyModels = [];
      state.workbuddyQr = null;
      state.workbuddyQrStatus = "";
      await refreshWorkBuddyStatus();
      await refreshModelHealth();
      if (settingsOpen) await openLlmSettings();
      else if (state.data) renderAll();
      if (state.workbuddy.connected) {
        showToast("手机扫码登录成功，WorkBuddy 账号已接入", "success");
      } else {
        showToast(result.message || "授权已完成，但账号验证失败", "error");
      }
      return;
    }
    if (result.status === "pending") {
      scheduleWorkBuddyQrPoll(result.retryAfterMs);
      return;
    }
    state.workbuddyQr = null;
    await refreshWorkBuddyStatus();
    if (settingsOpen) await openLlmSettings();
    else if (state.data) renderAll();
    showToast(result.message || "扫码登录失败", "error");
  } catch (error) {
    updateWorkBuddyQrStatus(`查询登录状态失败，正在重试：${formatError(error)}`);
    scheduleWorkBuddyQrPoll(3000);
  } finally {
    state.workbuddyQrBusy = false;
  }
}

async function cancelWorkBuddyQrLogin() {
  clearWorkBuddyQrTimer();
  try {
    await invoke("workbuddy_qr_cancel");
    state.workbuddyQr = null;
    state.workbuddyQrStatus = "";
    await openLlmSettings();
    showToast("已取消手机扫码登录", "success");
  } catch (error) {
    scheduleWorkBuddyQrPoll(3000);
    showToast(formatError(error), "error");
  }
}

async function connectWorkBuddy() {
  const button = modalRoot.querySelector("[data-action='connect-workbuddy']");
  clearWorkBuddyQrTimer();
  state.workbuddyQr = null;
  state.workbuddyQrStatus = "";
  invoke("workbuddy_qr_cancel").catch(() => {});
  if (button) {
    button.disabled = true;
    button.textContent = "等待浏览器授权…";
  }
  try {
    showToast("请在浏览器中完成 WorkBuddy 授权", "success");
    state.workbuddyProfile = await invoke("workbuddy_login");
    state.workbuddyModels = [];
    await refreshWorkBuddyStatus();
    await refreshModelHealth();
    showToast("WorkBuddy 账号已连接", "success");
    await openLlmSettings();
  } catch (error) {
    await refreshWorkBuddyStatus();
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("link")}连接 WorkBuddy 账号`;
    }
    showToast(formatError(error), "error");
  }
}

async function disconnectWorkBuddy() {
  const button = modalRoot.querySelector("[data-action='disconnect-workbuddy']");
  clearWorkBuddyQrTimer();
  state.workbuddyQr = null;
  if (button) button.disabled = true;
  try {
    state.workbuddy = await invoke("workbuddy_logout");
    await refreshModelHealth();
    state.workbuddyProfile = null;
    state.workbuddyModels = [];
    state.workbuddyResult = null;
    showToast("WorkBuddy 账号已断开", "success");
    await openLlmSettings();
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function refreshWorkBuddyProfile() {
  const button = modalRoot.querySelector("[data-action='refresh-workbuddy-profile']");
  if (button) button.disabled = true;
  try {
    state.workbuddyProfile = await invoke("workbuddy_profile");
    await refreshModelHealth();
    await openLlmSettings();
    showToast("WorkBuddy 账号信息已刷新", "success");
  } catch (error) {
    if (button) button.disabled = false;
    await refreshWorkBuddyStatus();
    showToast(formatError(error), "error");
  }
}

function ensureWorkBuddyTasksAvailable() {
  const capability = state.workbuddy?.capabilities?.tasks;
  if (capability?.available) return true;
  showToast(
    capability?.message || "当前 WorkBuddy 授权不支持云端任务，请重新授权后重试",
    "error",
  );
  return false;
}

async function createWorkBuddyTask() {
  if (!ensureWorkBuddyTasksAvailable()) return;
  const button = modalRoot.querySelector("[data-action='create-workbuddy-task']");
  const prompt = document.getElementById("workbuddyTaskPrompt")?.value.trim() || "";
  const name = document.getElementById("workbuddyTaskName")?.value.trim() || null;
  if (!prompt) {
    showToast("请输入 WorkBuddy 云端任务指令", "error");
    return;
  }
  if (button) {
    button.disabled = true;
    button.textContent = "正在创建…";
  }
  try {
    state.workbuddyResult = await invoke("workbuddy_create_task", {
      request: { prompt, name },
    });
    await openLlmSettings();
    showToast("WorkBuddy 云端任务已创建", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("sparkles")}创建云端任务`;
    }
    showToast(formatError(error), "error");
  }
}

async function listWorkBuddyTasks() {
  if (!ensureWorkBuddyTasksAvailable()) return;
  const button = modalRoot.querySelector("[data-action='list-workbuddy-tasks']");
  if (button) button.disabled = true;
  try {
    state.workbuddyResult = await invoke("workbuddy_list_tasks", {
      page: 1,
      size: 20,
    });
    await openLlmSettings();
    showToast("WorkBuddy 任务列表已刷新", "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function getWorkBuddyTask() {
  if (!ensureWorkBuddyTasksAvailable()) return;
  const button = modalRoot.querySelector("[data-action='get-workbuddy-task']");
  const taskId = document.getElementById("workbuddyTaskId")?.value.trim() || "";
  if (!taskId) {
    showToast("请输入任务 ID", "error");
    return;
  }
  if (button) button.disabled = true;
  try {
    state.workbuddyResult = await invoke("workbuddy_get_task", { taskId });
    await openLlmSettings();
    showToast("WorkBuddy 任务详情已更新", "success");
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function redeemWorkBuddyCode() {
  const button = modalRoot.querySelector("[data-action='redeem-workbuddy-code']");
  const code = document.getElementById("workbuddyRedeemCode")?.value.trim() || "";
  if (!code) {
    showToast("请输入 WorkBuddy 兑换码", "error");
    return;
  }
  if (button) {
    button.disabled = true;
    button.textContent = "正在发放…";
  }
  try {
    state.workbuddyResult = await invoke("workbuddy_redeem", {
      request: { code },
    });
    await openLlmSettings();
    showToast("兑换请求已完成，请以 WorkBuddy 官方账户记录为准", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("star")}发放积分`;
    }
    showToast(formatError(error), "error");
  }
}

function llmFormRequest() {
  return {
    baseUrl: document.getElementById("llmBaseUrl")?.value.trim() || "",
    model: document.getElementById("llmModel")?.value.trim() || "",
    apiKey: document.getElementById("llmApiKey")?.value.trim() || null,
  };
}

async function saveLlmSettings() {
  const button = modalRoot.querySelector("[data-action='save-llm']");
  if (button) button.disabled = true;
  try {
    state.llm = await invoke("llm_config_save", { request: llmFormRequest() });
    renderAll();
    showToast("模型配置已保存", "success");
    await openLlmSettings();
  } catch (error) {
    if (button) button.disabled = false;
    showToast(formatError(error), "error");
  }
}

async function testLlmSettings() {
  const button = modalRoot.querySelector("[data-action='test-llm']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在测试…";
  }
  try {
    const result = await invoke("llm_test_connection", { request: llmFormRequest() });
    try {
      state.llm = await invoke("llm_config_save", { request: llmFormRequest() });
      renderAll();
      await openLlmSettings();
      showToast(`连接成功，配置已保存：${truncate(result, 60)}`, "success");
    } catch (saveError) {
      showToast(`连接成功，但保存配置失败：${formatError(saveError)}`, "error");
    }
  } catch (error) {
    showToast(`连接失败：${formatError(error)}`, "error");
  } finally {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("link")}测试连接`;
    }
  }
}

async function clearLlmKey() {
  try {
    state.llm = await invoke("llm_config_clear_key");
    renderAll();
    showToast("API Key 已从系统凭据库删除", "success");
    await openLlmSettings();
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function applyLlmPreset(provider) {
  const presets = {
    deepseek: ["https://api.deepseek.com/v1", "deepseek-chat"],
    openai: ["https://api.openai.com/v1", "gpt-4o-mini"],
    qwen: [
      "https://dashscope.aliyuncs.com/compatible-mode/v1",
      "qwen-plus",
    ],
  };
  const preset = presets[provider];
  if (!preset) return;
  document.getElementById("llmBaseUrl").value = preset[0];
  document.getElementById("llmModel").value = preset[1];
  showToast(`已填入 ${provider} 预设，请补充 API Key`, "success");
}

async function syncExternalAgent(agentId) {
  try {
    await invoke("sync_external_agent", { request: { agentId } });
    showToast("外部 Agent 知识已同步", "success");
    await openLlmSettings();
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function clearExternalAgent(agentId) {
  try {
    await invoke("clear_external_agent", { request: { agentId } });
    showToast("外部 Agent 知识标记已清理", "success");
    await openLlmSettings();
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

function openStorageRecovery() {
  const storage = state.storage || {};
  const canRestore = Number(storage.backupCount || 0) > 0;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="storageRecoveryTitle">
        <header class="modal-head">
          <div>
            <h2 id="storageRecoveryTitle">本地数据需要恢复</h2>
            <p>系统已暂停写入，避免覆盖仍然可恢复的数据。</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="暂不处理">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="gap-banner">
            <span>${icon("alert-circle")}</span>
            <div>
              <strong>没有自动创建空知识库</strong>
              <p>${escapeHtml(storage.error || "本地主库无法读取，请从最近一次有效备份恢复。")}</p>
            </div>
          </div>
          <div class="detail-grid" style="margin-top:14px">
            <div class="detail-cell"><span>主库</span><strong>${escapeHtml(storage.databasePath || "未知")}</strong></div>
            <div class="detail-cell"><span>有效备份</span><strong>${Number(storage.backupCount || 0)} 份</strong></div>
            <div class="detail-cell"><span>当前修订</span><strong>${escapeHtml(storage.revision ?? "不可读取")}</strong></div>
            <div class="detail-cell"><span>恢复策略</span><strong>${canRestore ? "使用最近有效备份" : "需要手工检查"}</strong></div>
          </div>
          <p class="source-excerpt" style="margin-top:14px">恢复会先保留不可打开的数据库文件，再将最近一次通过校验的备份提交为新的主库修订。原始 JSON 数据文件不会被删除。</p>
        </div>
        <footer class="modal-actions">
          <button class="button ghost" type="button" data-action="close-modal">暂不处理</button>
          <button class="button primary" type="button" data-action="restore-storage-backup" ${canRestore ? "" : "disabled"}>
            ${icon("refresh")}从最近备份恢复
          </button>
        </footer>
      </section>
    </div>
  `;
}

async function restoreStorageBackup() {
  const button = modalRoot.querySelector("[data-action='restore-storage-backup']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在校验并恢复…";
  }
  try {
    state.data = await invoke("restore_storage_backup");
    state.selectedNodeId = state.data.selectedNodeId;
    await refreshStorageStatus();
    closeModal();
    renderAll();
    showToast("已从最近一次有效备份恢复", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("refresh")}从最近备份恢复`;
    }
    await refreshStorageStatus();
    showToast(formatError(error), "error");
  }
}

function openStatus() {
  const service = state.data.service;
  const ingest = state.ingest || {};
  const storage = state.storage || {};
  const health = state.modelHealth || {};
  const channel =
    ingest.ready && ingest.port
      ? `<div class="ingest-channel">
          <p>在浏览器扩展中填入以下通道。端口在本机回环地址上随机分配，令牌只允许消费一次。</p>
          <div class="channel-row">
            <span>端口</span>
            <code>${escapeHtml(String(ingest.port))}</code>
            <button class="copy-button" type="button" data-action="copy-ingest" data-copy-value="${escapeHtml(String(ingest.port))}">复制</button>
          </div>
          <div class="channel-row">
            <span>${ingest.tokenActive ? "一次性令牌" : "令牌状态"}</span>
            <code title="${escapeHtml(ingest.tokenActive ? ingest.token || "" : "")}">${escapeHtml(ingest.tokenActive ? ingest.token || "" : "已使用，请重新生成通道")}</code>
            <button class="copy-button" type="button" data-action="copy-ingest" data-copy-value="${escapeHtml(ingest.tokenActive ? ingest.token || "" : "")}" ${ingest.tokenActive ? "" : "disabled"}>复制</button>
          </div>
          <p>来源白名单：chrome-extension://kkehkpdlfdjmcihdcmneohiphhgpckhl</p>
        </div>`
      : `<div class="gap-banner">
          <span>${icon("alert-circle")}</span>
          <div><strong>浏览器采集通道未就绪</strong><p>${escapeHtml(ingest.lastError || "未能启动本地接收服务，请重新生成通道。")}</p></div>
        </div>`;
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="statusTitle">
        <header class="modal-head">
          <div>
            <h2 id="statusTitle">连接与运行状态</h2>
            <p>桌面端 v${escapeHtml(service.version)} · 数据仅保存在本机</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="status-list">
            <div class="status-item">
              <span class="status-item-icon">${icon("check-circle")}</span>
              <div><strong>Rust 解析器</strong><span>HTML / Markdown / PDF / DOCX 已接通</span></div>
            </div>
            <div class="status-item ${storage.ready ? "" : "offline"}">
              <span class="status-item-icon">${icon(storage.ready ? "database" : "alert-circle")}</span>
              <div>
                <strong>本地事务数据库</strong>
                <span>${storage.ready
                  ? `SQLite · 修订 ${escapeHtml(storage.revision ?? 0)} · ${Number(storage.backupCount || 0)} 份滚动备份`
                  : escapeHtml(storage.error || "不可用，写入已暂停")}</span>
              </div>
              ${storage.ready ? "" : `<button class="button compact" type="button" data-action="storage-recovery">恢复</button>`}
            </div>
            <div class="status-item">
              <span class="status-item-icon">${icon("git-branch")}</span>
              <div><strong>Agent 状态机</strong><span>计划、工具轨迹和确认门禁已接入</span></div>
            </div>
            <div class="status-item ${ingest.ready ? "" : "offline"}">
              <span class="status-item-icon">${icon("link")}</span>
              <div><strong>浏览器采集</strong><span>${ingest.ready ? `运行中 · 127.0.0.1:${ingest.port} · 已接收 ${ingest.received || 0} 次` : "未运行"}</span></div>
            </div>
            <div class="status-item ${health.status === "ready" ? "" : "offline"}">
              <span class="status-item-icon">${icon(health.status === "ready" ? "check-circle" : "bot")}</span>
              <div><strong>系统模型通道</strong><span>${escapeHtml(modelHealthLabel(health))}</span>${health.errorMessage ? `<small>${escapeHtml(formatError(health.errorMessage))}</small>` : ""}</div>
              <button class="button compact" type="button" data-action="llm-settings">配置</button>
            </div>
            <div class="status-item ${health.sessionValid ? "" : "offline"}">
              <span class="status-item-icon">${icon(health.sessionValid ? "check-circle" : "link")}</span>
              <div><strong>WorkBuddy 账号</strong><span>${health.sessionValid ? `会话有效 · ${escapeHtml(health.model || "尚未选择全局模型")}` : "未连接或会话失效 · 余额需在 WorkBuddy 官方账户查看"}</span></div>
              <button class="button compact" type="button" data-action="llm-settings">配置</button>
            </div>
          </div>
          <p class="source-excerpt" style="margin-top:14px">${escapeHtml(service.message)}</p>
          ${channel}
        </div>
        <footer class="modal-actions">
          <button class="button ghost" type="button" data-action="open-undo" ${storage.backupCount > 0 && !storage.writeBlocked ? "" : "disabled"}>${icon("refresh")}撤销上次变更</button>
          <button class="button ghost" type="button" data-action="open-reset">重置本地数据</button>
          <button class="button" type="button" data-action="export-capsule">${icon("download")}导出知识胶囊</button>
          <button class="button" type="button" data-action="restart-ingest">${icon("refresh")}重新生成通道</button>
          <button class="button primary" type="button" data-action="close-modal">知道了</button>
        </footer>
      </section>
    </div>
  `;
}

function openUndoConfirmation() {
  const storage = state.storage || {};
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="undoTitle">
        <header class="modal-head">
          <div>
            <h2 id="undoTitle">撤销上次本地变更？</h2>
            <p>系统会恢复最近一次外部校验备份，并保留当前修订。</p>
          </div>
          <button class="icon-button" type="button" data-action="close-modal" aria-label="关闭">${icon("x")}</button>
        </header>
        <div class="modal-body">
          <div class="gap-banner">
            <span>${icon("refresh")}</span>
            <div>
              <strong>恢复到修订 ${escapeHtml(Math.max(0, Number(storage.revision || 1) - 1))}</strong>
              <p>当前状态会先进入备份，因此再次执行该操作可以切回当前修订。跨多次历史选择尚未开放。</p>
            </div>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button primary" type="button" data-action="undo-last-change">${icon("refresh")}恢复上次修订</button>
        </footer>
      </section>
    </div>
  `;
}

async function undoLastChange() {
  const button = modalRoot.querySelector("[data-action='undo-last-change']");
  if (button) {
    button.disabled = true;
    button.textContent = "正在恢复…";
  }
  try {
    state.data = await invoke("undo_last_change");
    state.selectedNodeId = state.data.selectedNodeId;
    await refreshStorageStatus();
    closeModal();
    renderAll();
    showToast("已恢复上次本地修订", "success");
  } catch (error) {
    if (button) {
      button.disabled = false;
      button.innerHTML = `${icon("refresh")}恢复上次修订`;
    }
    showToast(formatError(error), "error");
  }
}

function openResetConfirmation() {
  modalRoot.innerHTML = `
    <div class="modal-backdrop">
      <section class="modal narrow" role="dialog" aria-modal="true" aria-labelledby="resetTitle">
        <header class="modal-head">
          <div>
            <h2 id="resetTitle">重置全部本地数据？</h2>
            <p>导入的来源、知识点、预览与复习记录都会被删除</p>
          </div>
        </header>
        <div class="modal-body">
          <div class="gap-banner">
            <span>${icon("alert-circle")}</span>
            <div><strong>这个操作不可撤销</strong><p>只影响星际学伴桌面端应用数据目录；外部测试样本和仓库文件不会被修改。</p></div>
          </div>
        </div>
        <footer class="modal-actions">
          <button class="button" type="button" data-action="close-modal">取消</button>
          <button class="button danger" type="button" data-action="reset-data">确认重置</button>
        </footer>
      </section>
    </div>
  `;
}

async function resetData() {
  try {
    state.data = await invoke("reset_data");
    state.selectedNodeId = state.data.selectedNodeId;
    state.view = "knowledge";
    state.messages = state.messages.slice(0, 1);
    closeModal();
    renderAll();
    showToast("本地数据已重置", "success");
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function restartIngest() {
  try {
    state.ingest = await invoke("restart_ingest");
    showToast("浏览器采集通道已重新生成", "success");
    openStatus();
  } catch (error) {
    showToast(formatError(error), "error");
  }
}

async function copyIngestValue(value) {
  if (!value) return;
  try {
    await navigator.clipboard.writeText(value);
    showToast("已复制", "success");
  } catch {
    showToast("复制失败，请手动选择文本", "error");
  }
}

function closeModal() {
  modalRoot.innerHTML = "";
  for (const url of pendingOcrObjectUrls) URL.revokeObjectURL(url);
  pendingOcrObjectUrls.clear();
}

function showToast(message, type = "") {
  const root = document.getElementById("toastRoot");
  const toast = document.createElement("div");
  toast.className = `toast ${type}`;
  const iconName = type === "error" ? "alert-circle" : type === "success" ? "check-circle" : "info";
  toast.innerHTML = `${icon(iconName, 16)}<span>${escapeHtml(message)}</span>`;
  root.appendChild(toast);
  window.setTimeout(() => {
    toast.style.opacity = "0";
    window.setTimeout(() => toast.remove(), 180);
  }, type === "error" ? 4800 : 2800);
}

function formatError(error) {
  const raw =
    typeof error === "string"
      ? error
      : error?.message || "操作失败，请稍后重试";
  const mappings = [
    ["parse.no_content", "未能从文件中提取有效内容"],
    ["ocr.file_corrupt", "文件损坏，无法读取页面，请检查原文件"],
    ["ocr.pdf_encrypted", "PDF 受密码保护，请提供有权限访问的文件"],
    ["ocr.page_render_failed", "PDF 页面渲染失败，请重试或降低分辨率"],
    ["ocr.image_decode_failed", "图片无法解码，请检查图片是否完整"],
    ["ocr.language_model_missing", "缺少系统 OCR 语言包，请先在 Windows 设置中安装"],
    ["ocr.engine_unavailable", "本地 OCR 引擎暂不可用"],
    ["ocr.resource_limit", "文件或页面过大，请拆分后重试"],
    ["ocr.low_confidence", "部分文字识别可信度较低，需要人工校对"],
    ["broker.version_incompatible", "当前模型服务版本过低，请更新后重试"],
    ["WorkBuddy Broker 版本过旧", "当前 WorkBuddy 服务版本过低，请更新后重试"],
    ["model.catalog.unavailable", "暂时无法获取可用模型列表"],
    ["AuthorMissing", "未能识别资料作者"],
  ];
  let friendly = raw;
  for (const [code, message] of mappings) {
    if (friendly.includes(code)) {
      friendly = friendly.split(code).join(message);
    }
  }
  return friendly;
}

boot();
