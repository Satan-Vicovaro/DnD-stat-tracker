// ==UserScript==
// @name         Giera Kajzera – Roll20 rolls bridge
// @namespace    giera-kajzera
// @version      0.1.0
// @description  Reads dice rolls from the Roll20 chat and sends them to the Giera Kajzera server.
// @match        https://app.roll20.net/editor*
// @grant        GM_xmlhttpRequest
// @connect      *
// @run-at       document-idle
// ==/UserScript==

(() => {
  "use strict";

  // ---- CONFIG: edit these two lines ----
  const SERVER_URL = "http://localhost:2137"; // your Giera Kajzera server (no trailing slash)
  const ROLL_TOKEN = "change_me";             // must equal ROLL20_TOKEN in the server .env
  // --------------------------------------

  const MAX_ROLLS_PER_POST = 20;
  const SCAN_DEBOUNCE_MS = 400;
  const LOG = (...a) => console.log("[GK rolls]", ...a);

  const CHAT_SELECTOR = '#textchat .content, div.content[role="log"]';

  const sentIds = new Set();
  let scanTimer = null;
  let chatEl = null;

  /** Roll20 omits `.by` on consecutive messages from the same sender – walk back to find it. */
  function findSender(msgEl) {
    for (let el = msgEl; el; el = el.previousElementSibling) {
      const by = el.querySelector(":scope > .by");
      if (by) return by.textContent.replace(/:\s*$/, "").trim();
    }
    return "?";
  }

  function parseRoll(msgEl) {
    const id = msgEl.dataset.messageid;
    const totalText = msgEl.querySelector(".rolled")?.textContent.trim();
    const total = Number(totalText);
    if (!id || totalText === "" || !Number.isFinite(total)) return null; // not ready yet (3D dice)

    const formulaEl = msgEl.querySelector(":scope > .formula:not(.formattedformula)");
    const formula = (formulaEl?.textContent || "").replace(/^\s*rolling\s+/i, "").trim();

    const dice = [...msgEl.querySelectorAll(".diceroll")].map((d) => ({
      sides: Number((d.className.match(/\bd(\d+)\b/) || [])[1]) || 0,
      value: Number(d.querySelector(".didroll")?.textContent) || 0,
      crit_success: d.classList.contains("critsuccess"),
      crit_fail: d.classList.contains("critfail"),
    }));

    return { id, who: findSender(msgEl), formula, total, dice };
  }

  function post(rolls) {
    GM_xmlhttpRequest({
      method: "POST",
      url: `${SERVER_URL}/api/rolls`,
      headers: { "Content-Type": "application/json", "X-Roll-Token": ROLL_TOKEN },
      data: JSON.stringify({ rolls }),
      onload: (r) => {
        if (r.status !== 200) {
          LOG("server error", r.status, r.responseText);
          rolls.forEach((x) => sentIds.delete(x.id)); // retry on next scan
        }
      },
      onerror: () => {
        LOG("network error – is SERVER_URL reachable?");
        rolls.forEach((x) => sentIds.delete(x.id));
      },
    });
  }

  function scan() {
    const fresh = [];
    for (const el of chatEl.querySelectorAll(".message.rollresult[data-messageid]")) {
      if (sentIds.has(el.dataset.messageid)) continue;
      const roll = parseRoll(el);
      if (roll) fresh.push(roll);
    }
    if (fresh.length === 0) return;
    const batch = fresh.slice(-MAX_ROLLS_PER_POST); // only the newest when the history loads
    fresh.forEach((r) => sentIds.add(r.id));
    LOG(`sending ${batch.length} roll(s)`);
    post(batch);
  }

  function scheduleScan() {
    clearTimeout(scanTimer);
    scanTimer = setTimeout(scan, SCAN_DEBOUNCE_MS);
  }

  function start() {
    chatEl = document.querySelector(CHAT_SELECTOR);
    if (!chatEl) {
      setTimeout(start, 1000);
      return;
    }
    LOG("watching Roll20 chat →", SERVER_URL);
    new MutationObserver(scheduleScan).observe(chatEl, { childList: true, subtree: true, characterData: true });
    scheduleScan();
  }

  start();
})();
