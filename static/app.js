// Ponte automática: usa IPC nativo do Tauri v2 no APK Android (offline)
// e fetch("/api/...") quando aberto no navegador via servidor Rust.
const IS_TAURI = typeof window !== "undefined" && Boolean(window.__TAURI__ && window.__TAURI__.core);

async function apiFetch(url, options = {}) {
  if (!IS_TAURI) {
    return fetch(url, options);
  }
  const [path, query = ""] = url.split("?");
  const method = (options.method || "GET").toUpperCase();
  const body = options.body || "";
  const raw = await window.__TAURI__.core.invoke("api_request", {
    method,
    path,
    query,
    body,
  });
  return {
    ok: !raw.includes('"error"'),
    json: async () => JSON.parse(raw),
    text: async () => raw,
  };
}

const state = {
  profile: null,
  history: null,
  mealItems: [],
  selectedCategory: "Todas",
  hypoTimer: null,
};

const MOMENT_LABELS = {
  ao_acordar: "Ao acordar",
  antes_cafe: "Antes do café",
  depois_cafe: "Depois do café (2h)",
  antes_almoco: "Antes do almoço",
  depois_almoco: "Depois do almoço (2h)",
  antes_lanche: "Antes do lanche",
  depois_lanche: "Depois do lanche (2h)",
  antes_jantar: "Antes do jantar",
  depois_jantar: "Depois do jantar (2h)",
  antes_ceia: "Antes da ceia",
  depois_ceia: "Depois da ceia (2h)",
  extra: "Hora extra",
};

function todayISO() {
  const d = new Date();
  const off = d.getTimezoneOffset() * 60000;
  return new Date(d.getTime() - off).toISOString().slice(0, 10);
}

function nowHHMM() {
  const d = new Date();
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

function showToast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(showToast._t);
  showToast._t = setTimeout(() => el.classList.add("hidden"), 2600);
}

function switchTab(tabId) {
  document.querySelectorAll(".tab-view").forEach((s) => s.classList.remove("active"));
  document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
  const target = document.getElementById(tabId);
  if (target) target.classList.add("active");
  const nav = document.querySelector(`.nav-btn[data-tab="${tabId}"]`);
  if (nav) nav.classList.add("active");
  if (tabId === "tab-foods") loadFoods();
  if (tabId === "tab-diary" || tabId === "tab-glucose") loadHistory();
}

function showHypoBanner(hypo) {
  const banner = document.getElementById("hypo-banner");
  if (!hypo) {
    banner.classList.add("hidden");
    return;
  }
  document.getElementById("hypo-title").textContent =
    hypo.level === 2 ? "⚠️ Hipoglicemia GRAVE (Nível 2)" : "⚠️ Alerta de Hipoglicemia (Nível 1)";
  document.getElementById("hypo-msg").textContent = hypo.message;
  document.getElementById("hypo-examples").textContent = hypo.examples;
  banner.classList.remove("hidden");
}

function startHypoTimer() {
  let seconds = 15 * 60;
  const display = document.getElementById("hypo-timer-display");
  const btn = document.getElementById("hypo-timer-btn");
  display.classList.remove("hidden");
  btn.textContent = "Reiniciar 15 min";
  clearInterval(state.hypoTimer);
  const tick = () => {
    const m = String(Math.floor(seconds / 60)).padStart(2, "0");
    const s = String(seconds % 60).padStart(2, "0");
    display.textContent = `${m}:${s}`;
    if (seconds <= 0) {
      clearInterval(state.hypoTimer);
      display.textContent = "MEÇA AGORA!";
      showToast("Passaram 15 minutos! Meça sua glicemia novamente.");
    }
    seconds--;
  };
  tick();
  state.hypoTimer = setInterval(tick, 1000);
}

async function loadState() {
  const today = todayISO();
  const res = await apiFetch(`/api/state?today=${today}`);
  const data = await res.json();
  state.profile = data.profile;

  document.getElementById("header-date").textContent = today.split("-").reverse().slice(0, 2).join("/");
  document.getElementById("nph-morning-dose").textContent = data.profile.nph_morning_units;
  document.getElementById("nph-morning-time").textContent = data.profile.nph_morning_time;
  document.getElementById("nph-night-dose").textContent = data.profile.nph_night_units;
  document.getElementById("nph-night-time").textContent = data.profile.nph_night_time;

  const btnM = document.getElementById("btn-nph-morning");
  const btnN = document.getElementById("btn-nph-night");
  btnM.classList.toggle("done", data.nph_morning_done);
  btnN.classList.toggle("done", data.nph_night_done);
  document.getElementById("nph-morning-status").textContent = data.nph_morning_done ? "✓ Registrada hoje" : "Toque para registrar";
  document.getElementById("nph-night-status").textContent = data.nph_night_done ? "✓ Registrada hoje" : "Toque para registrar";

  document.getElementById("stat-avg-today").textContent =
    data.tir_today.total_count > 0 ? Math.round(data.tir_today.average_mg_dl) : "--";
  document.getElementById("stat-cho-today").textContent = Math.round(data.today_cho_total);
  document.getElementById("stat-reg-today").textContent = data.today_regular_total;
  document.getElementById("stat-tir-pct").textContent =
    data.tir_all.total_count > 0 ? `${Math.round(data.tir_all.in_range_pct)}%` : "--";

  document.getElementById("tir-count-label").textContent = `${data.tir_all.total_count} medições`;
  document.getElementById("tir-bar-low").style.width = `${data.tir_all.low_pct}%`;
  document.getElementById("tir-bar-in").style.width = `${data.tir_all.in_range_pct}%`;
  document.getElementById("tir-bar-high").style.width = `${data.tir_all.high_pct}%`;
  document.getElementById("tir-low-pct").textContent = `${data.tir_all.low_pct}%`;
  document.getElementById("tir-in-pct").textContent = `${data.tir_all.in_range_pct}%`;
  document.getElementById("tir-high-pct").textContent = `${data.tir_all.high_pct}%`;
  document.getElementById("b-fs-1800").textContent = data.rule_1800_fs;

  // Populate profile form
  document.getElementById("prof-name").value = data.profile.name;
  document.getElementById("prof-nph-m").value = data.profile.nph_morning_units;
  document.getElementById("prof-nph-m-time").value = data.profile.nph_morning_time;
  document.getElementById("prof-nph-n").value = data.profile.nph_night_units;
  document.getElementById("prof-nph-n-time").value = data.profile.nph_night_time;
  document.getElementById("prof-icr").value = data.profile.carb_ratio;
  document.getElementById("prof-fs").value = data.profile.sensitivity_factor;
  document.getElementById("prof-target").value = data.profile.target_glucose;
  document.getElementById("prof-reg-daily").value = data.profile.typical_regular_daily;
}

async function registerNph(period) {
  if (!state.profile) return;
  const units = period === "manha" ? state.profile.nph_morning_units : state.profile.nph_night_units;
  const res = await apiFetch("/api/insulin", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      date: todayISO(),
      time: nowHHMM(),
      insulin_type: "NPH",
      period,
      units,
      note: period === "manha" ? "NPH da manhã" : "NPH da noite",
    }),
  });
  if (res.ok) {
    showToast(`NPH ${period === "manha" ? "manhã" : "noite"} (${units} UI) registrada!`);
    loadState();
    loadHistory();
  }
}

function glucoseClass(val) {
  const low = state.profile ? state.profile.low_threshold : 70;
  const high = state.profile ? state.profile.high_threshold : 180;
  if (val < low) return "bg-low";
  if (val > high) return "bg-high";
  return "bg-in";
}

async function loadHistory() {
  const res = await apiFetch("/api/history");
  const data = await res.json();
  state.history = data;

  // Últimas glicemias de hoje na aba Glicemia
  const today = todayISO();
  const todayG = data.glucose_entries
    .filter((g) => g.date === today)
    .sort((a, b) => b.time.localeCompare(a.time));
  const gBox = document.getElementById("glucose-today-list");
  if (todayG.length === 0) {
    gBox.innerHTML = `<p class="muted small">Nenhuma medição registrada hoje.</p>`;
  } else {
    gBox.innerHTML = todayG
      .map(
        (g) => `
      <div class="entry-row">
        <div class="entry-info">
          <strong>${MOMENT_LABELS[g.moment] || g.moment} · ${g.time}</strong>
          <small>${g.note || g.date}</small>
        </div>
        <div style="display:flex;align-items:center;gap:6px;">
          <span class="bg-badge ${glucoseClass(g.value_mg_dl)}">${g.value_mg_dl} mg/dL</span>
          <button class="btn-del" onclick="deleteEntry('glucose', ${g.id})" aria-label="Excluir">🗑</button>
        </div>
      </div>`
      )
      .join("");
  }

  renderFilteredHistory();
}

function renderFilteredHistory() {
  if (!state.history) return;
  const filter = document.getElementById("history-filter").value;
  const list = [];

  if (filter === "all" || filter === "glucose") {
    state.history.glucose_entries.forEach((g) =>
      list.push({
        kind: "glucose",
        id: g.id,
        sortKey: `${g.date} ${g.time}`,
        title: `🩸 ${MOMENT_LABELS[g.moment] || g.moment}`,
        sub: `${g.date} às ${g.time}${g.note ? " · " + g.note : ""}`,
        badge: `<span class="bg-badge ${glucoseClass(g.value_mg_dl)}">${g.value_mg_dl} mg/dL</span>`,
      })
    );
  }
  if (filter === "all" || filter === "insulin") {
    state.history.insulin_entries.forEach((i) =>
      list.push({
        kind: "insulin",
        id: i.id,
        sortKey: `${i.date} ${i.time}`,
        title: `💉 ${i.insulin_type} (${i.period})`,
        sub: `${i.date} às ${i.time}${i.note ? " · " + i.note : ""}`,
        badge: `<span class="cho-badge">${i.units} UI</span>`,
      })
    );
  }
  if (filter === "all" || filter === "meal") {
    state.history.meal_entries.forEach((m) => {
      const names = m.items.map((x) => `${x.quantity}x ${x.name}`).join(", ");
      list.push({
        kind: "meal",
        id: m.id,
        sortKey: `${m.date} ${m.time}`,
        title: `🍽️ ${m.meal_type.toUpperCase()} (${m.total_cho_g}g CHO)`,
        sub: `${m.date} às ${m.time} · Regular: ${m.applied_regular_units} UI${names ? " · " + names : ""}`,
        badge: `<span class="cho-badge">${m.total_cho_g}g</span>`,
      });
    });
  }

  list.sort((a, b) => b.sortKey.localeCompare(a.sortKey));
  const box = document.getElementById("history-list");
  if (list.length === 0) {
    box.innerHTML = `<p class="muted small">Sem registros para este filtro.</p>`;
    return;
  }
  box.innerHTML = list
    .map(
      (item) => `
    <div class="entry-row">
      <div class="entry-info">
        <strong>${item.title}</strong>
        <small>${item.sub}</small>
      </div>
      <div style="display:flex;align-items:center;gap:6px;">
        ${item.badge}
        <button class="btn-del" onclick="deleteEntry('${item.kind}', ${item.id})" aria-label="Excluir">🗑</button>
      </div>
    </div>`
    )
    .join("");
}

window.deleteEntry = async (kind, id) => {
  const path = kind === "meal" ? "meals" : kind;
  await apiFetch(`/api/${path}/${id}`, { method: "DELETE" });
  showToast("Registro removido.");
  loadState();
  loadHistory();
};

/* Foods & Meal Builder */
async function loadFoods() {
  const q = encodeURIComponent(document.getElementById("food-search").value.trim());
  const cat = encodeURIComponent(state.selectedCategory);
  const res = await apiFetch(`/api/foods?q=${q}&cat=${cat}`);
  const data = await res.json();

  const catBox = document.getElementById("food-categories");
  catBox.innerHTML = data.categories
    .map(
      (c) =>
        `<button type="button" class="m-chip ${c === state.selectedCategory ? "active" : ""}" data-cat="${c}">${c}</button>`
    )
    .join("");
  catBox.querySelectorAll(".m-chip").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.selectedCategory = btn.dataset.cat;
      loadFoods();
    });
  });

  const listBox = document.getElementById("food-results");
  if (data.foods.length === 0) {
    listBox.innerHTML = `<p class="muted small">Nenhum alimento encontrado.</p>`;
    return;
  }
  listBox.innerHTML = data.foods
    .slice(0, 60)
    .map(
      (f) => `
    <div class="food-row">
      <div class="food-info">
        <strong>${f.name}</strong>
        <small>${f.measure} (${f.weight_g}g) · ${f.kcal} kcal · ${f.category}</small>
      </div>
      <div style="display:flex;align-items:center;gap:6px;">
        <span class="cho-badge">${f.cho_g}g CHO</span>
        <button type="button" class="qty-btn" title="Usar na refeição" onclick='addFoodFromCatalog(${JSON.stringify(f).replace(/'/g, "&#39;")})'>+</button>
      </div>
    </div>`
    )
    .join("");
}

window.addFoodFromCatalog = (food) => {
  addMealItem(food);
  switchTab("tab-meal");
  showToast(`${food.name} adicionado à refeição!`);
};

function addMealItem(food) {
  const existing = state.mealItems.find((i) => i.name === food.name);
  if (existing) {
    existing.quantity += 1;
    existing.cho_g = Math.round(existing.unit_cho * existing.quantity * 10) / 10;
    existing.kcal = Math.round(existing.unit_kcal * existing.quantity * 10) / 10;
  } else {
    state.mealItems.push({
      name: food.name,
      portion_label: food.measure,
      quantity: 1,
      unit_cho: food.cho_g,
      unit_kcal: food.kcal,
      cho_g: food.cho_g,
      kcal: food.kcal,
    });
  }
  renderMealItems();
}

function renderMealItems() {
  const box = document.getElementById("meal-items-list");
  if (state.mealItems.length === 0) {
    box.innerHTML = `<p class="muted small">Adicione alimentos da tabela SBD ou digite os gramas de CHO manualmente abaixo.</p>`;
    return;
  }
  box.innerHTML = state.mealItems
    .map(
      (item, idx) => `
    <div class="meal-line">
      <div>
        <strong>${item.name}</strong>
        <div class="muted small">${item.portion_label} · ${item.cho_g}g CHO</div>
      </div>
      <div class="meal-line-controls">
        <button type="button" class="qty-btn" onclick="changeMealQty(${idx}, -0.5)">−</button>
        <strong>${item.quantity}</strong>
        <button type="button" class="qty-btn" onclick="changeMealQty(${idx}, 0.5)">+</button>
      </div>
    </div>`
    )
    .join("");
  const totalCho = state.mealItems.reduce((acc, i) => acc + i.cho_g, 0);
  document.getElementById("meal-cho-total").value = Math.round(totalCho * 10) / 10;
  recalcBolus();
}

window.changeMealQty = (idx, delta) => {
  const item = state.mealItems[idx];
  item.quantity = Math.round((item.quantity + delta) * 10) / 10;
  if (item.quantity <= 0) {
    state.mealItems.splice(idx, 1);
  } else {
    item.cho_g = Math.round(item.unit_cho * item.quantity * 10) / 10;
    item.kcal = Math.round(item.unit_kcal * item.quantity * 10) / 10;
  }
  renderMealItems();
};

async function recalcBolus() {
  const cho = parseFloat(document.getElementById("meal-cho-total").value) || 0;
  const bgRaw = document.getElementById("meal-glucose").value;
  const bg = bgRaw ? parseFloat(bgRaw) : null;
  const highFat = document.getElementById("meal-high-fat").checked;

  const res = await apiFetch("/api/calc/bolus", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      cho_g: cho,
      glucose_mg_dl: bg,
      high_fat_protein: highFat,
    }),
  });
  const data = await res.json();
  document.getElementById("b-food").textContent = `${data.food_bolus} UI`;
  document.getElementById("b-corr").textContent = `${data.correction_bolus} UI`;
  document.getElementById("b-total").textContent = `${data.total_rounded_unit} UI`;
  document.getElementById("b-exact").textContent = `(exato: ${data.total_exact} UI)`;
  document.getElementById("b-fs-1800").textContent = data.rule_1800_fs;
  document.getElementById("b-fat-note").classList.toggle("hidden", !data.fat_protein_note);

  if (data.hypo) {
    showHypoBanner(data.hypo);
  }
}

async function recalcRule3() {
  const bw = parseFloat(document.getElementById("r3-base-w").value) || 0;
  const bc = parseFloat(document.getElementById("r3-base-c").value) || 0;
  const cw = parseFloat(document.getElementById("r3-cons-w").value) || 0;
  const res = await apiFetch("/api/calc/rule3", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ base_weight_g: bw, base_cho_g: bc, consumed_weight_g: cw }),
  });
  const data = await res.json();
  document.getElementById("r3-result").innerHTML = `Resultado: <strong>${data.cho_g} g CHO</strong>`;
}

async function recalcNetCarbs() {
  const t = parseFloat(document.getElementById("nc-total").value) || 0;
  const f = parseFloat(document.getElementById("nc-fiber").value) || 0;
  const p = parseFloat(document.getElementById("nc-polyols").value) || 0;
  const res = await apiFetch("/api/calc/netcarbs", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ total_cho_g: t, fiber_g: f, polyols_g: p }),
  });
  const data = await res.json();
  document.getElementById("nc-result").innerHTML =
    `CHO Líquido: <strong>${data.net_cho_g} g</strong> (desc. fibras: ${data.fiber_discount_g}g, polióis: ${data.polyols_discount_g}g)`;
}

/* Init */
document.addEventListener("DOMContentLoaded", () => {
  if ("serviceWorker" in navigator) {
    navigator.serviceWorker.register("/sw.js").catch(() => {});
  }

  // Datas e horas iniciais
  document.getElementById("glucose-date").value = todayISO();
  document.getElementById("glucose-time").value = nowHHMM();
  document.getElementById("meal-date").value = todayISO();
  document.getElementById("meal-time").value = nowHHMM();

  // Navegação por abas
  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.dataset.tab));
  });
  document.querySelectorAll("[data-jump]").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.dataset.jump));
  });

  // NPH Check-in
  document.getElementById("btn-nph-morning").addEventListener("click", () => registerNph("manha"));
  document.getElementById("btn-nph-night").addEventListener("click", () => registerNph("noite"));

  // Hypo banner
  document.getElementById("hypo-close").addEventListener("click", () => {
    document.getElementById("hypo-banner").classList.add("hidden");
  });
  document.getElementById("hypo-timer-btn").addEventListener("click", startHypoTimer);

  // Ajuste rápido Regular
  document.getElementById("form-quick-regular").addEventListener("submit", async (e) => {
    e.preventDefault();
    const units = parseFloat(document.getElementById("quick-reg-units").value);
    const note = document.getElementById("quick-reg-note").value || "Ajuste de glicemia";
    const res = await apiFetch("/api/insulin", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        date: todayISO(),
        time: nowHHMM(),
        insulin_type: "Regular",
        period: "ajuste",
        units,
        note,
      }),
    });
    if (res.ok) {
      e.target.reset();
      showToast(`Regular (${units} UI) registrada!`);
      loadState();
    }
  });

  // Moment chips
  document.querySelectorAll("#moment-chips .m-chip").forEach((chip) => {
    chip.addEventListener("click", () => {
      document.querySelectorAll("#moment-chips .m-chip").forEach((c) => c.classList.remove("active"));
      chip.classList.add("active");
      document.getElementById("glucose-moment").value = chip.dataset.moment;
    });
  });

  // Form Glicemia
  document.getElementById("form-glucose").addEventListener("submit", async (e) => {
    e.preventDefault();
    const payload = {
      date: document.getElementById("glucose-date").value,
      time: document.getElementById("glucose-time").value,
      moment: document.getElementById("glucose-moment").value,
      value_mg_dl: parseFloat(document.getElementById("glucose-value").value),
      note: document.getElementById("glucose-note").value.trim(),
    };
    const res = await apiFetch("/api/glucose", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    const data = await res.json();
    if (res.ok) {
      document.getElementById("glucose-value").value = "";
      document.getElementById("glucose-note").value = "";
      showToast(`Glicemia ${payload.value_mg_dl} mg/dL salva!`);
      if (data.hypo) showHypoBanner(data.hypo);
      loadState();
      loadHistory();
    }
  });

  // Busca rápida de alimentos na aba Refeição
  const mealSearch = document.getElementById("meal-food-search");
  const dropdown = document.getElementById("meal-search-results");
  let searchTimer;
  mealSearch.addEventListener("input", () => {
    clearTimeout(searchTimer);
    const q = mealSearch.value.trim();
    if (!q) {
      dropdown.classList.add("hidden");
      return;
    }
    searchTimer = setTimeout(async () => {
      const res = await apiFetch(`/api/foods?q=${encodeURIComponent(q)}&cat=Todas`);
      const data = await res.json();
      if (data.foods.length === 0) {
        dropdown.innerHTML = `<div class="dropdown-item muted">Nenhum alimento encontrado</div>`;
      } else {
        dropdown.innerHTML = data.foods
          .slice(0, 12)
          .map(
            (f) => `
          <div class="dropdown-item" data-food='${JSON.stringify(f).replace(/'/g, "&#39;")}'>
            <span><strong>${f.name}</strong> <small class="muted">(${f.measure})</small></span>
            <strong>${f.cho_g}g</strong>
          </div>`
          )
          .join("");
        dropdown.querySelectorAll("[data-food]").forEach((el) => {
          el.addEventListener("click", () => {
            addMealItem(JSON.parse(el.dataset.food));
            mealSearch.value = "";
            dropdown.classList.add("hidden");
          });
        });
      }
      dropdown.classList.remove("hidden");
    }, 180);
  });

  ["meal-cho-total", "meal-glucose", "meal-high-fat"].forEach((id) => {
    document.getElementById(id).addEventListener("input", recalcBolus);
    document.getElementById(id).addEventListener("change", recalcBolus);
  });

  // Salvar Refeição
  document.getElementById("btn-save-meal").addEventListener("click", async () => {
    const payload = {
      date: document.getElementById("meal-date").value || todayISO(),
      time: document.getElementById("meal-time").value || nowHHMM(),
      meal_type: document.getElementById("meal-type").value,
      items: state.mealItems.map((i) => ({
        name: i.name,
        portion_label: i.portion_label,
        quantity: i.quantity,
        cho_g: i.cho_g,
        kcal: i.kcal,
      })),
      total_cho_g: parseFloat(document.getElementById("meal-cho-total").value) || 0,
      glucose_before: document.getElementById("meal-glucose").value
        ? parseFloat(document.getElementById("meal-glucose").value)
        : null,
      applied_regular_units: parseFloat(document.getElementById("meal-applied-units").value) || 0,
      note: document.getElementById("meal-note").value.trim(),
    };
    const res = await apiFetch("/api/meals", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    if (res.ok) {
      state.mealItems = [];
      renderMealItems();
      document.getElementById("meal-cho-total").value = 0;
      document.getElementById("meal-glucose").value = "";
      document.getElementById("meal-applied-units").value = "";
      document.getElementById("meal-note").value = "";
      recalcBolus();
      showToast("Refeição salva no diário!");
      loadState();
      loadHistory();
    }
  });

  // Aba Alimentos
  document.getElementById("food-search").addEventListener("input", () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(loadFoods, 180);
  });
  document.getElementById("btn-toggle-custom-food").addEventListener("click", () => {
    document.getElementById("custom-food-panel").classList.toggle("hidden");
  });
  document.getElementById("form-custom-food").addEventListener("submit", async (e) => {
    e.preventDefault();
    const res = await apiFetch("/api/foods", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: document.getElementById("cf-name").value.trim(),
        measure: document.getElementById("cf-measure").value.trim(),
        weight_g: parseFloat(document.getElementById("cf-weight").value) || 100,
        cho_g: parseFloat(document.getElementById("cf-cho").value) || 0,
        kcal: parseFloat(document.getElementById("cf-kcal").value) || 0,
        category: "Personalizado",
      }),
    });
    if (res.ok) {
      e.target.reset();
      document.getElementById("custom-food-panel").classList.add("hidden");
      showToast("Alimento personalizado salvo!");
      loadFoods();
    }
  });

  // Calculadoras Regra de 3 e Net Carbs
  ["r3-base-w", "r3-base-c", "r3-cons-w"].forEach((id) =>
    document.getElementById(id).addEventListener("input", recalcRule3)
  );
  ["nc-total", "nc-fiber", "nc-polyols"].forEach((id) =>
    document.getElementById(id).addEventListener("input", recalcNetCarbs)
  );

  // Diário & Perfil
  document.getElementById("history-filter").addEventListener("change", renderFilteredHistory);
  document.getElementById("form-profile").addEventListener("submit", async (e) => {
    e.preventDefault();
    const payload = {
      name: document.getElementById("prof-name").value.trim() || "Meu Perfil DM1",
      nph_morning_units: parseFloat(document.getElementById("prof-nph-m").value) || 12,
      nph_morning_time: document.getElementById("prof-nph-m-time").value || "07:00",
      nph_night_units: parseFloat(document.getElementById("prof-nph-n").value) || 24,
      nph_night_time: document.getElementById("prof-nph-n-time").value || "22:00",
      carb_ratio: parseFloat(document.getElementById("prof-icr").value) || 15,
      sensitivity_factor: parseFloat(document.getElementById("prof-fs").value) || 35,
      target_glucose: parseFloat(document.getElementById("prof-target").value) || 100,
      low_threshold: 70,
      high_threshold: 180,
      typical_regular_daily: parseFloat(document.getElementById("prof-reg-daily").value) || 15,
    };
    const res = await apiFetch("/api/profile", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    if (res.ok) {
      showToast("Configurações salvas!");
      loadState();
    }
  });

  // Load initial data
  loadState();
  loadHistory();
  recalcBolus();
  recalcRule3();
  recalcNetCarbs();
});
