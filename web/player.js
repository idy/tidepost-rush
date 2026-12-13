const canvas = document.querySelector("#canvas");
const shell = document.querySelector(".console");
const status = document.querySelector("#status");
const chinese = /^zh(?:-|$)/i.test(navigator.language);
const failed = chinese ? "载入失败，请刷新重试。" : "The mail boat missed its stop. Reload to retry.";

function showError(error) {
  status.hidden = false;
  status.textContent = failed;
  console.error(error);
}

function fit() {
  if (!document.documentElement.classList.contains("hosted")) {
    const scale = Math.min(document.body.clientWidth / (shell.offsetWidth + 12),
                           document.body.clientHeight / (shell.offsetHeight + 20));
    shell.style.setProperty("--scale", scale);
  }
  const { width, height } = canvas.getBoundingClientRect();
  if (!width || !height) return;
  const pixelRatio = devicePixelRatio || 1;
  const previous = window.gizletViewport;
  if (previous?.width === width && previous.height === height && previous.pixelRatio === pixelRatio) return;
  window.gizletViewport = {
    width, height, pixelRatio, aspectRatio: width / height,
    pixelWidth: Math.max(1, Math.round(width * pixelRatio)),
    pixelHeight: Math.max(1, Math.round(height * pixelRatio)),
  };
  window.dispatchEvent(new CustomEvent("gizlet:resize", { detail: window.gizletViewport }));
}

function watchDensity() {
  matchMedia(`(resolution: ${devicePixelRatio}dppx)`).addEventListener("change", () => {
    fit();
    watchDensity();
  }, { once: true });
}

function controls(input) {
  const toggle = document.querySelector("#keys");
  if (chinese) toggle.querySelector("span").textContent = "键位";
  toggle.addEventListener("click", () => {
    toggle.setAttribute("aria-pressed", shell.classList.toggle("keycaps"));
    canvas.focus({ preventScroll: true });
  });
  const symbols = { ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓", Backspace: "⌫", Enter: "↵", Space: "␣" };
  for (const button of shell.querySelectorAll("[data-button]")) {
    const control = button.dataset.button;
    const codes = input.keysFor(control);
    const legend = document.createElement("kbd");
    legend.textContent = codes.map(code => symbols[code] ?? code.replace(/^Key|^Digit/, "")).join(" ");
    legend.setAttribute("aria-hidden", "true");
    button.title = codes.join(" / ");
    button.append(legend);
    button.addEventListener("pointerdown", event => {
      if (event.button !== 0) return;
      event.preventDefault();
      button.setPointerCapture(event.pointerId);
      input.press(event.pointerId, control);
      button.classList.add("pressed");
      canvas.focus({ preventScroll: true });
    });
    const release = event => {
      input.release(event.pointerId);
      button.classList.remove("pressed");
    };
    for (const name of ["pointerup", "pointercancel", "lostpointercapture"]) {
      button.addEventListener(name, release);
    }
    button.addEventListener("click", event => {
      if (event.detail) return;
      input.press(button, control);
      setTimeout(() => input.release(button), 100);
      canvas.focus({ preventScroll: true });
    });
  }
  canvas.focus({ preventScroll: true });
}

async function start() {
  if (chinese) {
    document.documentElement.lang = "zh-CN";
    document.title = "潮汐快递";
    status.textContent = "正在分拣信件…";
  }
  const { guest } = await import("gizlet-input");
  const input = guest({ target: canvas });
  if (input.hosted) document.documentElement.classList.add("hosted");
  else controls(input);
  fit();
  new ResizeObserver(fit).observe(document.body);
  window.addEventListener("resize", fit);
  watchDensity();
  await input.ready;
  window.Module = {
    canvas,
    onAbort: showError,
    onRuntimeInitialized() { status.hidden = true; },
    locateFile(name) { return name.endsWith(".wasm") ? "./tidepost-rush.wasm" : `./${name}`; },
  };
  for (const file of ["./preload.js", "./tidepost-rush.js"]) {
    const script = document.createElement("script");
    script.src = file;
    script.async = false;
    script.onerror = showError;
    document.body.append(script);
  }
}

window.addEventListener("unhandledrejection", event => showError(event.reason));
canvas.addEventListener("webglcontextlost", showError);
start().catch(showError);
