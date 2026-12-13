let storeState = loadStore();

const uiState = {
  selectedUnits: Object.keys(storeState.units).slice(0, 1),
  sharedSubcatEnabled: {}, // key: lowercased subcat name -> boolean
  extraSubcatEnabled: {},  // key: `${unitId}::${subcat}` -> boolean
  mode: "mcq",             // "mcq" | "reveal"
  direction: "img-to-name" // "img-to-name" | "name-to-img"
};

let session = null;

function shuffle(arr) {
  const copy = [...arr];
  for (let i = copy.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [copy[i], copy[j]] = [copy[j], copy[i]];
  }
  return copy;
}

function insertAtRandomPosition(arr, item, minOffset = 2) {
  const min = Math.min(minOffset, arr.length);
  const idx = min + Math.floor(Math.random() * (arr.length - min + 1));
  arr.splice(idx, 0, item);
}

// Tabs
function showTab(name) {
  document.querySelectorAll(".tab-btn").forEach((b) => b.classList.toggle("active", b.dataset.tab === name));
  document.querySelectorAll(".panel").forEach((p) => p.classList.toggle("active", p.id === `tab-${name}`));
  if (name === "setup") renderSetup();
  if (name === "manage") renderManage();
}
document.querySelectorAll(".tab-btn").forEach((btn) => btn.addEventListener("click", () => showTab(btn.dataset.tab)));

// Compute shared vs non-matching sub-onderdelen across selected units
function analyzeSelectedSubcats() {
  const chosenUnits = uiState.selectedUnits.map((id) => storeState.units[id]).filter(Boolean);
  if (chosenUnits.length === 0) {
    return { shared: [], extra: [] };
  }
  if (chosenUnits.length === 1) {
    const u = chosenUnits[0];
    return {
      shared: u.subcategories.map((s) => ({ key: s.toLowerCase(), label: s, unitIds: [u.id] })),
      extra: []
    };
  }

  // Count how many selected units contain each normalized subcat
  const counts = new Map();
  const labels = new Map();
  for (const u of chosenUnits) {
    const seenInUnit = new Set();
    for (const s of u.subcategories) {
      const k = s.toLowerCase();
      if (!seenInUnit.has(k)) {
        seenInUnit.add(k);
        counts.set(k, (counts.get(k) || 0) + 1);
        if (!labels.has(k)) labels.set(k, s);
      }
    }
  }

  const shared = [];
  const extra = [];
  for (const u of chosenUnits) {
    for (const s of u.subcategories) {
      const k = s.toLowerCase();
      if (counts.get(k) === chosenUnits.length) {
        if (!shared.some((x) => x.key === k)) {
          shared.push({ key: k, label: labels.get(k) });
        }
      } else {
        extra.push({ key: `${u.id}::${s}`, unitId: u.id, unitName: u.name, label: s });
      }
    }
  }
  return { shared, extra };
}

function renderSetup() {
  const unitsWrap = document.getElementById("units-list");
  unitsWrap.innerHTML = "";

  const allUnits = Object.values(storeState.units);
  if (uiState.selectedUnits.length === 0 && allUnits.length > 0) {
    uiState.selectedUnits = [allUnits[0].id];
  }

  for (const u of allUnits) {
    const checked = uiState.selectedUnits.includes(u.id);
    const row = document.createElement("label");
    row.className = "toggle-row";
    row.innerHTML = `<span><strong>${esc(u.name)}</strong> <span class="muted">(${u.items.length} items)</span></span>
      <span class="switch">
        <input type="checkbox" ${checked ? "checked" : ""} data-unit-id="${u.id}" />
        <span class="switch-slider"></span>
      </span>`;
    row.querySelector("input").addEventListener("change", (e) => {
      const id = e.target.dataset.unitId;
      if (e.target.checked) {
        if (!uiState.selectedUnits.includes(id)) uiState.selectedUnits.push(id);
      } else {
        if (uiState.selectedUnits.length > 1) {
          uiState.selectedUnits = uiState.selectedUnits.filter((x) => x !== id);
        } else {
          e.target.checked = true;
        }
      }
      renderSetup();
    });
    unitsWrap.appendChild(row);
  }

  const { shared, extra } = analyzeSelectedSubcats();
  const sharedWrap = document.getElementById("shared-subcats");
  sharedWrap.innerHTML = "";

  for (const item of shared) {
    if (uiState.sharedSubcatEnabled[item.key] === undefined) {
      uiState.sharedSubcatEnabled[item.key] = true;
    }
    const row = document.createElement("label");
    row.className = "toggle-row";
    row.innerHTML = `<span>${esc(item.label)}</span>
      <span class="switch">
        <input type="checkbox" ${uiState.sharedSubcatEnabled[item.key] ? "checked" : ""} />
        <span class="switch-slider"></span>
      </span>`;
    row.querySelector("input").addEventListener("change", (e) => {
      uiState.sharedSubcatEnabled[item.key] = e.target.checked;
      validateStartBtn();
    });
    sharedWrap.appendChild(row);
  }

  const extraSection = document.getElementById("extra-subcats-wrap");
  const extraWrap = document.getElementById("extra-subcats");
  extraWrap.innerHTML = "";
  if (extra.length > 0) {
    extraSection.classList.remove("hidden");
    for (const ex of extra) {
      if (uiState.extraSubcatEnabled[ex.key] === undefined) {
        uiState.extraSubcatEnabled[ex.key] = true;
      }
      const row = document.createElement("label");
      row.className = "toggle-row";
      row.innerHTML = `<span>${esc(ex.label)} <span class="badge">${esc(ex.unitName)}</span></span>
        <span class="switch">
          <input type="checkbox" ${uiState.extraSubcatEnabled[ex.key] ? "checked" : ""} />
          <span class="switch-slider"></span>
        </span>`;
      row.querySelector("input").addEventListener("change", (e) => {
        uiState.extraSubcatEnabled[ex.key] = e.target.checked;
        validateStartBtn();
      });
      extraWrap.appendChild(row);
    }
  } else {
    extraSection.classList.add("hidden");
  }

  validateStartBtn();
}

function getActiveRanksPool() {
  const { shared, extra } = analyzeSelectedSubcats();
  const sharedKeys = new Set(shared.map((s) => s.key));
  const pool = [];

  for (const unitId of uiState.selectedUnits) {
    const unit = storeState.units[unitId];
    if (!unit) continue;
    for (const rank of unit.items) {
      const k = rank.subcat.toLowerCase();
      if (sharedKeys.has(k)) {
        if (uiState.sharedSubcatEnabled[k]) {
          pool.push({ ...rank, unitId: unit.id, unitName: unit.name, bucketKey: `shared::${k}` });
        }
      } else {
        const exKey = `${unit.id}::${rank.subcat}`;
        if (extra.some((e) => e.key === exKey) && uiState.extraSubcatEnabled[exKey]) {
          pool.push({ ...rank, unitId: unit.id, unitName: unit.name, bucketKey: `extra::${exKey}` });
        }
      }
    }
  }
  return pool;
}

function validateStartBtn() {
  const pool = getActiveRanksPool();
  const warn = document.getElementById("setup-warning");
  const startBtn = document.getElementById("start-btn");
  if (pool.length === 0) {
    warn.classList.remove("hidden");
    startBtn.disabled = true;
  } else {
    warn.classList.add("hidden");
    startBtn.disabled = false;
  }
}

document.querySelectorAll("#mode-select .seg-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll("#mode-select .seg-btn").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    uiState.mode = btn.dataset.mode;
  });
});

document.querySelectorAll("#direction-select .seg-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll("#direction-select .seg-btn").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    uiState.direction = btn.dataset.dir;
  });
});

function startPractice() {
  const pool = getActiveRanksPool();
  if (pool.length === 0) return;

  session = {
    pool,
    queue: shuffle(pool),
    current: null,
    correctFirstTryOrDone: 0,
    wrongCount: 0,
    totalUnique: pool.length,
    answeredCurrent: false
  };

  showTab("practice");
  document.getElementById("summary-card").classList.add("hidden");
  document.getElementById("flashcard-stage").classList.remove("hidden");
  nextCard();
}

document.getElementById("start-btn").addEventListener("click", startPractice);
document.getElementById("restart-btn").addEventListener("click", startPractice);
document.getElementById("back-to-setup-btn").addEventListener("click", () => showTab("setup"));
document.getElementById("quit-btn").addEventListener("click", () => showTab("setup"));

function renderRankVisual(rank, altText) {
  const src = getRankImageSrc(rank);
  if (!src) return `<div class="badge">Geen afbeelding gekoppeld</div>`;
  return `<img class="rank-img" src="${esc(src)}" alt="${esc(altText)}" data-missing="${esc(rank.image || "")}" />`;
}

// Replaces images that fail to load with a badge naming the missing file.
document.addEventListener("error", (e) => {
  const img = e.target;
  if (!(img instanceof HTMLImageElement) || !img.classList.contains("rank-img")) return;
  const badge = document.createElement("div");
  badge.className = "badge";
  badge.textContent = `Geen afbeelding gevonden (${img.dataset.missing || "?"})`;
  img.replaceWith(badge);
}, true);

function nextCard() {
  document.getElementById("feedback-bar").classList.add("hidden");
  document.getElementById("next-card-btn").classList.add("hidden");
  document.getElementById("revealed-answer").classList.add("hidden");
  document.getElementById("self-grade-buttons").classList.add("hidden");

  if (session.queue.length === 0) {
    document.getElementById("flashcard-stage").classList.add("hidden");
    const sum = document.getElementById("summary-card");
    sum.classList.remove("hidden");
    document.getElementById("summary-text").textContent =
      `Je hebt alle ${session.totalUnique} unieke rangen voltooid. Totaal aantal keren fout beantwoord: ${session.wrongCount}.`;
    return;
  }

  session.current = session.queue.shift();
  session.answeredCurrent = false;

  document.getElementById("practice-meta").textContent = `${session.current.unitName} · ${session.current.subcat}`;
  document.getElementById("progress-text").textContent = `Resterend in stapel (incl. huidige): ${session.queue.length + 1}`;
  document.getElementById("stat-correct").textContent = session.correctFirstTryOrDone;
  document.getElementById("stat-wrong").textContent = session.wrongCount;

  const promptArea = document.getElementById("prompt-area");
  if (uiState.direction === "img-to-name") {
    promptArea.innerHTML = renderRankVisual(session.current, "Rangonderscheidingsteken");
  } else {
    promptArea.innerHTML = `<div class="rank-prompt-name">${esc(session.current.name)}</div>`;
  }

  const mcqArea = document.getElementById("mcq-area");
  const revealArea = document.getElementById("reveal-area");

  if (uiState.mode === "mcq") {
    revealArea.classList.add("hidden");
    mcqArea.classList.remove("hidden");
    buildMcqOptions();
  } else {
    mcqArea.classList.add("hidden");
    revealArea.classList.remove("hidden");
    document.getElementById("show-answer-btn").classList.remove("hidden");
  }
}

function buildMcqOptions() {
  const mcqArea = document.getElementById("mcq-area");
  mcqArea.innerHTML = "";

  const cur = session.current;
  const sameBucket = session.pool.filter((r) => r.id !== cur.id && r.bucketKey === cur.bucketKey);
  const otherActive = session.pool.filter((r) => r.id !== cur.id && r.bucketKey !== cur.bucketKey);
  const distractors = [...shuffle(sameBucket), ...shuffle(otherActive)].slice(0, 3);
  const options = shuffle([cur, ...distractors]);

  for (const opt of options) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "mcq-btn";
    if (uiState.direction === "img-to-name") {
      btn.textContent = opt.name;
    } else {
      btn.innerHTML = renderRankVisual(opt, opt.name);
    }
    btn.addEventListener("click", () => handleMcqAnswer(btn, opt));
    mcqArea.appendChild(btn);
  }
}

function showFeedback(isRight, rank) {
  const fb = document.getElementById("feedback-bar");
  fb.classList.remove("hidden", "ok", "err");
  fb.classList.add(isRight ? "ok" : "err");
  const sal = rank.salutation ? `<span class="footnote-title">Aanspreektitel: ${esc(rank.salutation)}</span>` : "";
  if (isRight) {
    fb.innerHTML = `<strong>Goed!</strong> ${esc(rank.name)}${sal}`;
  } else {
    fb.innerHTML = `<strong>Fout — deze rang komt later opnieuw in de stapel.</strong> Juist antwoord: <strong>${esc(rank.name)}</strong>${sal}`;
  }
  document.getElementById("next-card-btn").classList.remove("hidden");
}

function handleMcqAnswer(clickedBtn, chosen) {
  if (session.answeredCurrent) return;
  session.answeredCurrent = true;

  const isRight = chosen.id === session.current.id;
  const allBtns = document.querySelectorAll("#mcq-area .mcq-btn");
  allBtns.forEach((b) => (b.disabled = true));

  if (isRight) {
    clickedBtn.classList.add("correct");
    session.correctFirstTryOrDone += 1;
  } else {
    clickedBtn.classList.add("wrong");
    session.wrongCount += 1;
    insertAtRandomPosition(session.queue, session.current);
  }

  document.getElementById("stat-correct").textContent = session.correctFirstTryOrDone;
  document.getElementById("stat-wrong").textContent = session.wrongCount;
  showFeedback(isRight, session.current);
}

document.getElementById("show-answer-btn").addEventListener("click", () => {
  const box = document.getElementById("revealed-answer");
  const sal = session.current.salutation ? `<span class="footnote-title">Aanspreektitel: ${esc(session.current.salutation)}</span>` : "";
  if (uiState.direction === "img-to-name") {
    box.innerHTML = `<div class="revealed-title">${esc(session.current.name)}</div>${sal}`;
  } else {
    box.innerHTML = `${renderRankVisual(session.current, session.current.name)}<div class="revealed-title mt-8">${esc(session.current.name)}</div>${sal}`;
  }
  box.classList.remove("hidden");
  document.getElementById("show-answer-btn").classList.add("hidden");
  document.getElementById("self-grade-buttons").classList.remove("hidden");
});

document.getElementById("grade-right-btn").addEventListener("click", () => {
  if (session.answeredCurrent) return;
  session.answeredCurrent = true;
  session.correctFirstTryOrDone += 1;
  document.getElementById("self-grade-buttons").classList.add("hidden");
  showFeedback(true, session.current);
});

document.getElementById("grade-wrong-btn").addEventListener("click", () => {
  if (session.answeredCurrent) return;
  session.answeredCurrent = true;
  session.wrongCount += 1;
  insertAtRandomPosition(session.queue, session.current);
  document.getElementById("self-grade-buttons").classList.add("hidden");
  showFeedback(false, session.current);
});

document.getElementById("next-card-btn").addEventListener("click", nextCard);

// Beheer
let activeManageUnitId = Object.keys(storeState.units)[0] || "landmacht";

function renderManage() {
  const unitKeys = Object.keys(storeState.units);
  if (!storeState.units[activeManageUnitId] && unitKeys.length > 0) {
    activeManageUnitId = unitKeys[0];
  }

  const sel = document.getElementById("manage-unit-select");
  sel.innerHTML = unitKeys
    .map((id) => `<option value="${esc(id)}" ${id === activeManageUnitId ? "selected" : ""}>${esc(storeState.units[id].name)}</option>`)
    .join("");

  const unit = storeState.units[activeManageUnitId];
  if (!unit) return;
  sel.title = unit.name; // full name on hover when the closed select truncates it
  closeRename();

  const chips = document.getElementById("manage-subcats-chips");
  chips.innerHTML = "";
  unit.subcategories.forEach((sc, idx) => {
    const chip = document.createElement("span");
    chip.className = "chip";
    chip.innerHTML = `${esc(sc)} <button type="button" title="Verwijder">&times;</button>`;
    chip.querySelector("button").addEventListener("click", () => {
      if (unit.subcategories.length <= 1) return;
      const fallback = unit.subcategories.find((_, i) => i !== idx);
      unit.items.forEach((r) => {
        if (r.subcat === sc) r.subcat = fallback;
      });
      unit.subcategories.splice(idx, 1);
      saveStore(storeState);
      renderManage();
    });
    chips.appendChild(chip);
  });

  const list = document.getElementById("ranks-editor-list");
  list.innerHTML = "";
  unit.items.forEach((r) => {
    const row = document.createElement("div");
    row.className = "rank-edit-row";
    const subOptions = unit.subcategories
      .map((s) => `<option value="${esc(s)}" ${s === r.subcat ? "selected" : ""}>${esc(s)}</option>`)
      .join("");

    row.innerHTML = `
      ${getRankImageSrc(r) ? `<img class="rank-thumb" src="${esc(getRankImageSrc(r))}" alt="${esc(r.name)}" />` : `<div class="rank-thumb"></div>`}
      <input class="input rank-name-input" type="text" value="${esc(r.name)}" placeholder="Benaming" />
      <input class="input rank-sal-input" type="text" value="${esc(r.salutation || "")}" placeholder="Aanspreektitel" />
      <select class="input rank-sub-select">${subOptions}</select>
      <label class="btn-secondary btn-sm file-label">
        Kies SVG/afbeelding
        <input type="file" accept=".svg,image/*" hidden />
      </label>
      <button type="button" class="btn-danger btn-sm del-rank-btn">Verwijder</button>
    `;

    row.querySelector(".rank-name-input").addEventListener("input", (e) => {
      r.name = e.target.value;
      saveStore(storeState);
    });
    row.querySelector(".rank-sal-input").addEventListener("input", (e) => {
      r.salutation = e.target.value;
      saveStore(storeState);
    });
    row.querySelector(".rank-sub-select").addEventListener("change", (e) => {
      r.subcat = e.target.value;
      saveStore(storeState);
    });
    row.querySelector('input[type="file"]').addEventListener("change", (e) => {
      const file = e.target.files[0];
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        r.customSrc = reader.result;
        saveStore(storeState);
        renderManage();
      };
      reader.readAsDataURL(file);
    });
    row.querySelector(".del-rank-btn").addEventListener("click", () => {
      unit.items = unit.items.filter((item) => item.id !== r.id);
      saveStore(storeState);
      renderManage();
    });

    list.appendChild(row);
  });
}

document.getElementById("manage-unit-select").addEventListener("change", (e) => {
  activeManageUnitId = e.target.value;
  renderManage();
});

document.getElementById("add-unit-btn").addEventListener("click", () => {
  const input = document.getElementById("new-unit-input");
  const name = input.value.trim();
  if (!name) return;
  const id = `${name.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-${Date.now()}`;
  storeState.units[id] = {
    id,
    name,
    subcategories: ["Manschappen", "Onderofficieren", "Officieren"],
    items: []
  };
  activeManageUnitId = id;
  input.value = "";
  saveStore(storeState);
  renderManage();
});

document.getElementById("add-subcat-btn").addEventListener("click", () => {
  const input = document.getElementById("new-subcat-input");
  const val = input.value.trim();
  const unit = storeState.units[activeManageUnitId];
  if (!val || !unit) return;
  if (!unit.subcategories.some((s) => s.toLowerCase() === val.toLowerCase())) {
    unit.subcategories.push(val);
    saveStore(storeState);
    renderManage();
  }
  input.value = "";
});

document.getElementById("add-rank-btn").addEventListener("click", () => {
  const unit = storeState.units[activeManageUnitId];
  if (!unit) return;
  unit.items.push({
    id: `rank-${Date.now()}`,
    name: "nieuw item",
    salutation: "",
    subcat: unit.subcategories[0] || "Manschappen",
    image: "",
    customSrc: ""
  });
  saveStore(storeState);
  renderManage();
});

document.getElementById("export-json-btn").addEventListener("click", () => {
  const blob = new Blob([JSON.stringify(storeState, null, 2)], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "rangen-trainer-backup.json";
  a.click();
  URL.revokeObjectURL(url);
});

document.getElementById("import-json-input").addEventListener("change", (e) => {
  const file = e.target.files[0];
  if (!file) return;
  const reader = new FileReader();
  reader.onload = () => {
    try {
      const imported = JSON.parse(reader.result);
      if (isValidState(imported)) {
        storeState = migrateState(imported);
        storeState.version = DATA_VERSION; // keep an imported file exactly as-is (no default decks re-added)
        uiState.selectedUnits = Object.keys(storeState.units).slice(0, 1);
        activeManageUnitId = uiState.selectedUnits[0];
        saveStore(storeState);
        renderManage();
        renderSetup();
      } else {
        alert("Ongeldig of onbekend JSON-formaat.");
      }
    } catch {
      alert("Ongeldig JSON-bestand.");
    }
  };
  reader.readAsText(file);
});

document.getElementById("delete-unit-btn").addEventListener("click", () => {
  const unitIds = Object.keys(storeState.units);
  if (unitIds.length <= 1) {
    alert("Je moet minimaal een onderdeel behouden.");
    return;
  }

  const unit = storeState.units[activeManageUnitId];
  if (!unit) return;


  const confirmed = confirm(`Weet je zeker dat je het onderdeel "${unit.name}" en al zijn rangen wilt verwijderen?`);
  if (!confirmed) return;

  delete storeState.units[activeManageUnitId];
  uiState.selectedUnits = uiState.selectedUnits.filter((id) => id !== activeManageUnitId);

  const remainingIds = Object.keys(storeState.units);
  activeManageUnitId = remainingIds[0];
  if (uiState.selectedUnits.length === 0) {
    uiState.selectedUnits = [activeManageUnitId];
  }

  saveStore(storeState);
  renderManage();
  renderSetup();
});

document.getElementById("reset-default-btn").addEventListener("click", () => {
  storeState = createDefaultState();
  uiState.selectedUnits = Object.keys(storeState.units).slice(0, 1);
  activeManageUnitId = uiState.selectedUnits[0];
  saveStore(storeState);
  renderManage();
  renderSetup();
});

// Inline rename: the select row is swapped for an input + Opslaan/Annuleer in the same spot.
function openRename() {
  const unit = storeState.units[activeManageUnitId];
  if (!unit) return;
  const input = document.getElementById("unit-rename-input");
  input.value = unit.name;
  document.getElementById("unit-pick-row").classList.add("hidden");
  document.getElementById("unit-rename-row").classList.remove("hidden");
  input.focus();
  input.select();
}
function closeRename() {
  document.getElementById("unit-rename-row").classList.add("hidden");
  document.getElementById("unit-pick-row").classList.remove("hidden");
}
function saveRename() {
  const unit = storeState.units[activeManageUnitId];
  const input = document.getElementById("unit-rename-input");
  const name = input.value.trim();
  if (!unit || !name) {
    input.focus();
    return;
  }
  unit.name = name;
  saveStore(storeState);
  renderManage();
  renderSetup();
}
document.getElementById("rename-unit-btn").addEventListener("click", openRename);
document.getElementById("save-rename-btn").addEventListener("click", saveRename);
document.getElementById("cancel-rename-btn").addEventListener("click", closeRename);
document.getElementById("unit-rename-input").addEventListener("keydown", (e) => {
  if (e.key === "Enter") saveRename();
  if (e.key === "Escape") closeRename();
});

renderSetup();

// Presets: files in presets/ listed in presets/index.json. Loading a preset replaces all current units.
async function initPresets() {
  const sel = document.getElementById("preset-select");
  const btn = document.getElementById("load-preset-btn");
  try {
    const res = await fetch("presets/index.json");
    if (!res.ok) throw new Error(res.status);
    const list = await res.json();
    sel.innerHTML = '<option value="">Kies een preset...</option>' +
      list.map((p) => `<option value="${esc(p.file)}">${esc(p.name || p.file)}</option>`).join("");
  } catch {
    sel.innerHTML = '<option value="">Presets niet beschikbaar</option>';
    sel.disabled = btn.disabled = true;
    return;
  }
  btn.addEventListener("click", async () => {
    if (!sel.value) return;
    try {
      const res = await fetch(`presets/${sel.value}`);
      if (!res.ok) throw new Error(res.status);
      const preset = await res.json();
      if (!isValidState(preset)) throw new Error("format");
      const incoming = migrateState(preset).units;
      if (!confirm("Alle huidige onderdelen worden vervangen door deze preset. Exporteer eerst een JSON-backup als je je eigen wijzigingen wilt bewaren. Doorgaan?")) return;
      storeState = { version: DATA_VERSION, units: incoming };
      uiState.selectedUnits = Object.keys(incoming).slice(0, 1);
      activeManageUnitId = uiState.selectedUnits[0];
      saveStore(storeState);
      renderManage();
      renderSetup();
    } catch {
      alert("Preset laden mislukt.");
    }
  });
}
initPresets();
