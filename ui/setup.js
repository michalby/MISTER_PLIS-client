// The page this app shows while MISTER PLIS is prepared (src-tauri/src/lib.rs): the mode and the channel at the first
// start, then
// what is happening, or what went wrong. Once MISTER PLIS answers, the window opens its pages instead of this one.
(function () {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const $ = (s) => document.querySelector(s);
  // only the Mac window has no title bar (tauri.conf.json: titleBarStyle Overlay); Windows keeps its own
  if (/Mac/.test(navigator.platform)) document.documentElement.classList.add("mac");

  function show(id) {
    for (const s of ["channel", "work", "error"]) $("#" + s).hidden = s !== id;
  }

  listen("progress", (e) => {
    show("work");
    const text = e.payload.text;
    $("#line").textContent = text;
    const li = document.createElement("li");
    li.textContent = text;
    $("#steps").append(li);
  });
  listen("failed", (e) => {
    show("error");
    $("#error-text").textContent = e.payload.text;
  });
  // the first start, or again when the version chosen can't run in the mode chosen (with why, and that choice kept)
  listen("need-channel", (e) => {
    const text = e.payload && e.payload.text;
    $("#notice").hidden = !text;
    $("#notice").textContent = text || "";
    if (text) {
      invoke("shell_info").then((info) => {
        pick("mode", info.mode || "connected");
        pick("channel", "beta");
      });
    }
    show("channel");
  });

  // two groups of choices (data-mode, data-channel), one chosen in each; Start sends both
  const pick = (key, value) => {
    for (const o of document.querySelectorAll(`[data-${key}]`)) o.setAttribute("aria-checked", String(o.dataset[key] === value));
  };
  const chosen = (key) => document.querySelector(`[data-${key}][aria-checked="true"]`).dataset[key];
  for (const key of ["mode", "channel"]) {
    for (const b of document.querySelectorAll(`[data-${key}]`)) {
      b.addEventListener("click", () => {
        for (const o of document.querySelectorAll(`[data-${key}]`)) o.setAttribute("aria-checked", String(o === b));
      });
    }
  }
  $("#start").addEventListener("click", async () => {
    show("work");
    try { await invoke("choose_channel", { channel: chosen("channel"), mode: chosen("mode") }); }
    catch (err) { show("error"); $("#error-text").textContent = String(err); }
  });
  $("#retry").addEventListener("click", () => { show("work"); $("#steps").replaceChildren(); invoke("boot"); });
  $("#logs").addEventListener("click", () => invoke("open_folder"));

  invoke("shell_info").then((info) => {
    if (!info.channel) show("channel");
    else invoke("boot");
  });
})();
