// The page this app shows while MISTER PLIS is prepared (src-tauri/src/lib.rs): the channel at the first start, then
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
  listen("need-channel", () => show("channel"));

  for (const b of document.querySelectorAll("[data-channel]")) {
    b.addEventListener("click", async () => {
      show("work");
      try { await invoke("choose_channel", { channel: b.dataset.channel }); }
      catch (err) { show("error"); $("#error-text").textContent = String(err); }
    });
  }
  $("#retry").addEventListener("click", () => { show("work"); $("#steps").replaceChildren(); invoke("boot"); });
  $("#logs").addEventListener("click", () => invoke("open_folder"));

  invoke("shell_info").then((info) => {
    if (!info.channel) show("channel");
    else invoke("boot");
  });
})();
