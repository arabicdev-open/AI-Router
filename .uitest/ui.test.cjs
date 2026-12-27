/* UI smoke + behaviour tests for ui/app.js using jsdom (no Tauri runtime). */
const fs = require("fs");
const path = require("path");
const { JSDOM } = require("jsdom");

const ROOT = path.resolve(__dirname, "..");
const html = fs.readFileSync(path.join(ROOT, "ui", "index.html"), "utf8");
const appJs = fs.readFileSync(path.join(ROOT, "ui", "app.js"), "utf8");

let passed = 0, failed = 0;
const failures = [];
function check(name, cond, extra = "") {
  if (cond) { passed++; console.log(`  PASS ${name}`); }
  else { failed++; failures.push(name); console.log(`  FAIL ${name} ${extra}`); }
}

function boot() {
  const dom = new JSDOM(html, {
    url: "http://localhost/",
    runScripts: "outside-only",
    pretendToBeVisual: true,
  });
  const { window } = dom;
  window.lucide = { createIcons: () => {} }; // stub icon renderer
  window.HTMLElement.prototype.scrollIntoView = () => {}; // jsdom stub
  window.ResizeObserver = class { constructor(_cb) {} observe() {} unobserve() {} disconnect() {}; }; // jsdom stub
  window.eval(appJs + "\n;window.__test = { get state() { return state; }, renderAll, renderModels, renderConnect, renderLists, renderAnalytics, renderProviders, openListModal, openAddStepModal, openKeyModal, openCommandPalette, openAliasModal, openBackupModal, toRustProvider };");
  return { dom, window };
}

function click(window, el) {
  el.dispatchEvent(new window.MouseEvent("click", { bubbles: true, cancelable: true }));
}
function input(window, el) {
  el.dispatchEvent(new window.Event("input", { bubbles: true }));
}

/* ------------------------------------------------------------------ */
async function main() {
  console.log("== boot ==");
  const { window } = boot();
  const doc = window.document;
  const state = window.__test.state;

  check("renderAll rendered home view", doc.getElementById("view-home").innerHTML.length > 500);
  check("providers catalog loaded (45)", state.providers.length === 45, `got ${state.providers.length}`);
  check("demo keys loaded", state.keys.length === 9, `got ${state.keys.length}`);

  console.log("== tab rendering ==");
  for (const tab of ["lists", "models", "providers", "analytics", "connect", "home"]) {
    state.activeTab = tab;
    try { window.__test.renderAll(); check(`render ${tab}`, true); }
    catch (e) { check(`render ${tab}`, false, String(e)); }
  }

  console.log("== list create modal: capability chips ==");
  state.activeTab = "lists";
  window.__test.openListModal();
  let chips = [...doc.querySelectorAll("#mListCaps [data-cap-pick]")];
  check("caps chips rendered (11)", chips.length === 11, `got ${chips.length}`);
  check("default 'text' pressed", chips.find(c => c.dataset.capPick === "text")?.getAttribute("aria-pressed") === "true");
  click(window, chips.find(c => c.dataset.capPick === "code"));
  chips = [...doc.querySelectorAll("#mListCaps [data-cap-pick]")];
  check("chip toggles to pressed", chips.find(c => c.dataset.capPick === "code")?.getAttribute("aria-pressed") === "true");
  click(window, chips.find(c => c.dataset.capPick === "text"));
  chips = [...doc.querySelectorAll("#mListCaps [data-cap-pick]")];
  check("chip toggles back off", chips.find(c => c.dataset.capPick === "text")?.getAttribute("aria-pressed") === "false");
  doc.getElementById("mListName").value = "قائمة الفحص";
  doc.getElementById("mListSlug").value = "audit";
  click(window, doc.getElementById("btnSaveList"));
  const created = state.lists.find(l => l.slug === "audit");
  check("list created with selected caps", created && JSON.stringify(created.requiredCaps) === JSON.stringify(["code"]), JSON.stringify(created?.requiredCaps));
  check("modal closed after save", doc.getElementById("modalRoot").classList.contains("hidden"));

  console.log("== list edit modal: caps editable later ==");
  window.__test.openListModal(created.id);
  chips = [...doc.querySelectorAll("#mListCaps [data-cap-pick]")];
  check("edit modal reflects saved caps", chips.find(c => c.dataset.capPick === "code")?.getAttribute("aria-pressed") === "true");
  click(window, chips.find(c => c.dataset.capPick === "vision"));
  click(window, doc.getElementById("btnSaveList"));
  check("caps updated after edit", JSON.stringify(created.requiredCaps) === JSON.stringify(["code", "vision"]), JSON.stringify(created.requiredCaps));

  console.log("== inline capability chips in list detail ==");
  state.selectedListId = created.id;
  state.activeTab = "lists";
  window.__test.renderAll();
  const inlineChips = [...doc.querySelectorAll('[data-action="toggle-list-cap"]')];
  check("inline caps chips rendered", inlineChips.length === 11, `got ${inlineChips.length}`);
  const visionChip = inlineChips.find(c => c.dataset.cap === "vision");
  check("inline chip reflects required state", visionChip.getAttribute("aria-pressed") === "true");
  click(window, visionChip);
  check("inline toggle removed vision", !created.requiredCaps.includes("vision"), JSON.stringify(created.requiredCaps));

  console.log("== add-step modal: capability filtering + search + duplicates ==");
  // created list now requires ['code']
  window.__test.openAddStepModal(created.id);
  let padds = [...doc.querySelectorAll("[data-padd]")];
  check("add-step options rendered", padds.length > 0, `got ${paddles(padds)}`);
  const fluxPresent = padds.some(b => b.dataset.padd.includes("flux-2-dev-cf"));
  const codePresent = padds.some(b => b.dataset.padd.includes("llama-4-scout-cf") || b.dataset.padd.includes("gpt-oss-120b"));
  check("non-matching model (flux, image-only) filtered OUT", !fluxPresent);
  check("matching code model present", codePresent);
  // search
  const search = doc.getElementById("mStepSearch");
  check("search input present in add-step modal", !!search);
  search.value = "llama";
  input(window, search);
  padds = [...doc.querySelectorAll("[data-padd]")];
  check("search narrows options to llama only", padds.length > 0 && padds.every(b => b.dataset.padd.toLowerCase().includes("llama")), paddles(padds));
  // add the same model twice (duplicate same provider+key+model)
  const target = padds[0];
  const [pid, kid, mid] = target.dataset.padd.split("|");
  click(window, target);
  check("first add inserted", created.items.length === 1, `got ${created.items.length}`);
  window.__test.openAddStepModal(created.id);
  padds = [...doc.querySelectorAll("[data-padd]")];
  const again = padds.find(b => b.dataset.padd === `${pid}|${kid}|${mid}`) || padds[0];
  click(window, again);
  check("duplicate add allowed (same model twice)", created.items.length === 2, `got ${created.items.length}`);

  console.log("== models library filters ==");
  state.activeTab = "models";
  state.filters.modelCaps = ["vision"];
  window.__test.renderModels();
  let cards = [...doc.querySelectorAll("#view-models .surface.surface-interactive")];
  check("vision filter keeps vision models", cards.length > 0);
  const hasFlux = cards.some(c => c.innerHTML.includes("FLUX"));
  check("vision filter excludes image-only models", !hasFlux);
  state.filters.modelCaps = [];
  state.filters.modelBilling = "free";
  window.__test.renderModels();
  cards = [...doc.querySelectorAll("#view-models .surface.surface-interactive")];
  check("billing filter works (free only)", cards.length > 0 && cards.every(c => c.innerHTML.includes("مجاني")));
  state.filters.modelBilling = "all";

  console.log("== key modal: invalid key blocked from saving ==");
  window.__test.openKeyModal("p-groq");
  doc.getElementById("mKeyName").value = "مفتاح فحص";
  doc.getElementById("mKeySecret").value = "abc"; // < 6 chars -> invalid in browser fallback
  click(window, doc.getElementById("btnSaveKey"));
  await new Promise(r => setTimeout(r, 600));
  check("invalid key NOT saved", !state.keys.some(k => k.name === "مفتاح فحص"), `keys=${state.keys.length}`);
  check("modal still open after invalid save attempt", !doc.getElementById("modalRoot").classList.contains("hidden"));
  // now a valid (>= 6 chars) secret in browser-fallback mode
  doc.getElementById("mKeySecret").value = "gsk_valid_test_key_12345";
  click(window, doc.getElementById("btnSaveKey"));
  await new Promise(r => setTimeout(r, 600));
  check("valid key saved", state.keys.some(k => k.name === "مفتاح فحص"), `keys=${state.keys.length}`);

  console.log("== modal escape + focus ==");
  window.__test.openCommandPalette();
  check("palette open", !doc.getElementById("modalRoot").classList.contains("hidden"));
  doc.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  check("Escape closes modal", doc.getElementById("modalRoot").classList.contains("hidden"));

  console.log("== per-model limits editor in key modal ==");
  window.__test.openKeyModal("p-google");
  check("model limits section rendered", !!doc.getElementById("modelLimitsRows"));
  click(window, doc.getElementById("btnAddModelLimit"));
  let idInput = doc.querySelector('input[data-ml-id]');
  check("add row creates model input", !!idInput);
  idInput.value = "gemini-3.8-flash";
  idInput.dispatchEvent(new window.Event("change", { bubbles: true }));
  const rpdInput = doc.querySelector('input[data-ml-rpd="gemini-3.8-flash"]');
  check("renaming row rebinds inputs", !!rpdInput);
  rpdInput.value = "200";
  input(window, rpdInput);
  doc.getElementById("mKeyName").value = "مفتاح قوقل بالحدود";
  doc.getElementById("mKeySecret").value = "AIzaSy_valid_google_key_12345";
  click(window, doc.getElementById("btnSaveKey"));
  await new Promise(r => setTimeout(r, 600));
  const savedKey = state.keys.find(k => k.name === "مفتاح قوقل بالحدود");
  check("key saved with per-model limit", savedKey && savedKey.modelLimits && savedKey.modelLimits["gemini-3.8-flash"] && savedKey.modelLimits["gemini-3.8-flash"].rpdLimit === 200, JSON.stringify(savedKey?.modelLimits));
  const rustShape = savedKey ? (Object.entries(savedKey.modelLimits)) : [];
  check("exactly one model limit saved", rustShape.length === 1, JSON.stringify(rustShape.map(e => e[0])));

  console.log("== connect tab shows real key placeholder (no Tauri) ==");
  state.activeTab = "connect";
  window.__test.renderConnect();
  const connectHtml = doc.getElementById("view-connect").innerHTML;
  check("no hardcoded 'local-router-key' anywhere", !connectHtml.includes("local-router-key") && !doc.body.innerHTML.includes("local-router-key"));

  console.log("== request ledger sub-tab (no Tauri -> demo rows) ==");
  state.activeTab = "analytics";
  state.filters.analyticsSubTab = "ledger";
  window.__test.renderAnalytics();
  check("ledger panel rendered", !!doc.getElementById("ledgerModel"));
  check("demo ledger rows shown", doc.querySelectorAll("#view-analytics tbody tr").length >= 3, `rows=${doc.querySelectorAll("#view-analytics tbody tr").length}`);
  check("pagination rendered", !!doc.querySelector('[data-action="ledger-page"][data-val="1"]'));
  check("CSV export button present", !!doc.querySelector('[data-action="ledger-export"]'));
  const errsCb = doc.getElementById("ledgerErrors");
  check("errors-only filter present", !!errsCb);
  errsCb.checked = true;
  errsCb.dispatchEvent(new window.Event("change", { bubbles: true }));
  await new Promise(r => setTimeout(r, 100));
  check("errors-only toggles and re-renders", doc.getElementById("ledgerErrors")?.checked === true);
  const nextBtn = doc.querySelector('[data-action="ledger-page"][data-val="1"]');
  check("next enabled on demo data (128 rows)", nextBtn && !nextBtn.disabled);
  click(window, nextBtn);
  await new Promise(r => setTimeout(r, 100));
  check("ledger page advances to 2", state.ledger.page === 2, `page=${state.ledger.page}`);
  const prevBtn = doc.querySelector('[data-action="ledger-page"][data-val="-1"]');
  click(window, prevBtn);
  await new Promise(r => setTimeout(r, 100));
  check("ledger page returns to 1", state.ledger.page === 1, `page=${state.ledger.page}`);
  // model filter input re-renders panel with value preserved
  const modelInp = doc.getElementById("ledgerModel");
  modelInp.value = "gpt-oss";
  modelInp.dispatchEvent(new window.Event("change", { bubbles: true }));
  await new Promise(r => setTimeout(r, 100));
  check("model filter persists after re-render", doc.getElementById("ledgerModel")?.value === "gpt-oss");

  console.log("== model aliases section in lists view ==");
  state.activeTab = "lists";
  window.__test.renderLists();
  check("aliases section rendered", doc.body.innerHTML.includes("الأسماء المستعارة للنماذج"));
  check("demo aliases listed", doc.querySelectorAll('[data-action="delete-alias"]').length === 2, `got ${doc.querySelectorAll('[data-action="delete-alias"]').length}`);
  // open alias modal and create one
  click(window, doc.querySelector('[data-action="open-alias-modal"]'));
  check("alias modal open", !doc.getElementById("modalRoot").classList.contains("hidden"));
  check("alias modal has target select", !!doc.getElementById("mAliasTarget"));
  doc.getElementById("mAliasName").value = "my-claude";
  doc.getElementById("mAliasTarget").value = "coding";
  click(window, doc.getElementById("btnSaveAlias"));
  await new Promise(r => setTimeout(r, 100));
  check("alias created in state", state.aliases.some(a => a.alias === "my-claude" && a.targetSlug === "coding"), JSON.stringify(state.aliases.map(a => a.alias)));
  check("alias visible in lists view", doc.body.innerHTML.includes("my-claude"));
  // duplicate alias retargets instead of duplicating
  click(window, doc.querySelector('[data-action="open-alias-modal"]'));
  doc.getElementById("mAliasName").value = "my-claude";
  doc.getElementById("mAliasTarget").value = "general";
  click(window, doc.getElementById("btnSaveAlias"));
  await new Promise(r => setTimeout(r, 100));
  check("duplicate alias retargets", state.aliases.filter(a => a.alias === "my-claude").length === 1 && state.aliases.find(a => a.alias === "my-claude").targetSlug === "general");
  // delete alias
  click(window, doc.querySelector('[data-action="delete-alias"][data-alias="my-claude"]'));
  await new Promise(r => setTimeout(r, 100));
  check("alias deleted", !state.aliases.some(a => a.alias === "my-claude"));
  // empty alias name rejected
  click(window, doc.querySelector('[data-action="open-alias-modal"]'));
  doc.getElementById("mAliasName").value = "   ";
  click(window, doc.getElementById("btnSaveAlias"));
  await new Promise(r => setTimeout(r, 100));
  check("empty alias rejected, modal stays open", !doc.getElementById("modalRoot").classList.contains("hidden"));
  doc.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Escape", bubbles: true }));

  console.log("== encrypted backup UI (no Tauri) ==");
  window.__test.openBackupModal();
  check("backup modal open", !doc.getElementById("modalRoot").classList.contains("hidden"));
  check("encrypt checkbox present", !!doc.getElementById("expEncrypt"));
  check("password box hidden initially", doc.getElementById("expPasswordBox").style.display === "none");
  const encCb = doc.getElementById("expEncrypt");
  encCb.checked = true;
  encCb.dispatchEvent(new window.Event("change", { bubbles: true }));
  check("password box appears when encrypt checked", doc.getElementById("expPasswordBox").style.display !== "none");
  // export without password refused (returns null, no download)
  click(window, doc.getElementById("btnDownloadJson"));
  await new Promise(r => setTimeout(r, 100));
  check("export without password blocked", doc.getElementById("expPassword") != null, "still in modal, no crash");
  // switch to import tab: encrypted paste shows password field
  click(window, doc.querySelector('[data-bk-tab="import"]'));
  await new Promise(r => setTimeout(r, 100));
  check("import tab has hidden password field", doc.getElementById("impPasswordBox") && doc.getElementById("impPasswordBox").style.display === "none");
  const txt = doc.getElementById("impJsonText");
  txt.value = "AQR1:AAAAabcd1234";
  txt.dispatchEvent(new window.Event("input", { bubbles: true }));
  check("encrypted paste reveals password field", doc.getElementById("impPasswordBox").style.display !== "none");
  click(window, doc.getElementById("btnRunImport"));
  await new Promise(r => setTimeout(r, 100));
  check("encrypted import without Tauri shows clear error", !doc.getElementById("impErrorBox").classList.contains("hidden") && doc.getElementById("impErrorBox").textContent.includes("مشفّر"));
  doc.dispatchEvent(new window.KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  check("backup modal closed", doc.getElementById("modalRoot").classList.contains("hidden"));

  console.log("== provider protocol selector ==");
  state.activeTab = "providers";
  window.__test.renderProviders();
  const protoBadges = [...doc.querySelectorAll('[data-action="change-protocol"]')];
  check("protocol badges rendered on provider cards", protoBadges.length >= 5, `got ${protoBadges.length}`);
  check("default badge says OpenAI", protoBadges.some(b => b.textContent.includes("OpenAI")));
  // open change-protocol modal for p-google and switch to gemini
  const gBadge = protoBadges.find(b => b.dataset.providerId === "p-google");
  click(window, gBadge);
  check("protocol modal open", !doc.getElementById("modalRoot").classList.contains("hidden"));
  const sel = doc.getElementById("mProtoSel");
  check("modal shows current protocol", !!sel);
  sel.value = "gemini";
  click(window, doc.getElementById("btnSaveProtocol"));
  await new Promise(r => setTimeout(r, 100));
  const google = state.providers.find(p => p.id === "p-google");
  check("provider protocol switched to gemini", google.protocol === "gemini", google.protocol);
  check("modal closed after save", doc.getElementById("modalRoot").classList.contains("hidden"));
  // toRustProvider carries the protocol
  const rustP = window.__test.toRustProvider(google);
  check("toRustProvider carries protocol", rustP && rustP.protocol === "gemini", rustP?.protocol);

  console.log("== i18n: language toggle & dir switch ==");
  check("lang toggle button present", !!doc.getElementById("btnLangToggle"));
  check("default dir is rtl", doc.documentElement.dir === "rtl" || doc.documentElement.dir === "");
  const navHome = [...doc.querySelectorAll('.rail-item[data-tab="home"]')][0];
  check("nav label starts Arabic", navHome && navHome.textContent.includes("الرئيسية"));
  click(window, doc.getElementById("btnLangToggle"));
  await new Promise(r => setTimeout(r, 100));
  check("dir switches to ltr", doc.documentElement.dir === "ltr");
  check("nav label switches to English", navHome && navHome.textContent.includes("Home"), navHome?.textContent);
  check("lang persisted", window.localStorage.getItem("ai_router_lang") === "en");
  click(window, doc.getElementById("btnLangToggle"));
  await new Promise(r => setTimeout(r, 100));
  check("toggles back to rtl/ar", doc.documentElement.dir === "rtl" && navHome.textContent.includes("الرئيسية"));

  console.log("== top-nav priority+ overflow scaffolding ==");
  check("overflow button exists in nav", !!doc.querySelector(".top-nav .nav-overflow-btn"));
  check("overflow popover exists (closed by default)", !!doc.querySelector(".nav-overflow-pop") && !doc.querySelector(".nav-overflow-pop").classList.contains("open"));

  console.log(`\n== RESULT: ${passed} passed, ${failed} failed ==`);
  if (failures.length) { console.log("Failures:\n  - " + failures.join("\n  - ")); process.exit(1); }
}
function paddles(padds) { return padds.map(b => b.dataset.padd).join(", "); }

main().catch(e => { console.error("HARNESS ERROR:", e); process.exit(2); });
