// Recording overlay: a minimal always-on-top window driven by pipeline events.
// It shows a status pill — with a live input-level meter while recording so a
// dead or muted microphone is immediately visible — and, when a result cannot
// be pasted into the focused app, a fallback card presenting the text with
// Copy and Dismiss actions. The Rust side shows, hides, and resizes the window.

const STATES = {
  recording: ["Recording", "rec"],
  transcribing: ["Transcribing", "work"],
  transforming: ["Polishing", "work"],
  pasting: ["Inserting", "work"],
  error: ["Error", "err"],
  idle: ["Ready", "idle"],
};

// Per-bar height multipliers, so the meter reads as a meter rather than one
// solid block. The middle bar is tallest.
const BAR_SHAPE = [0.5, 0.8, 1.0, 0.8, 0.5];
const BAR_MIN_PX = 2;
const BAR_MAX_PX = 14;

const pill = document.getElementById("pill");
const dot = document.getElementById("dot");
const meter = document.getElementById("meter");
const label = document.getElementById("label");
const bars = Array.from(meter.children);

const recActions = document.getElementById("rec-actions");
const submitBtn = document.getElementById("submit-btn");
const cancelBtn = document.getElementById("cancel-btn");

const card = document.getElementById("card");
const cardText = document.getElementById("card-text");
const copyBtn = document.getElementById("copy-btn");
const dismissBtn = document.getElementById("dismiss-btn");

// While true the fallback card is showing; status events are held off so the
// card stays put until the user dismisses it or a new request starts.
let resultMode = false;

function renderStatus(status) {
  // A new or ongoing request supersedes a lingering result card.
  if (resultMode && status !== "idle") exitResult();
  if (resultMode) return;

  const [text, state] = STATES[status] || STATES.idle;
  label.textContent = text;
  dot.dataset.state = state;

  const recording = status === "recording";
  dot.hidden = recording;
  meter.hidden = !recording;
  // Submit / Cancel are only actionable while a recording is in progress.
  recActions.hidden = !recording;
  if (!recording) setLevel(0);
}

function setLevel(level) {
  // Speech peaks sit low on a linear scale, so apply a perceptual curve.
  const clamped = Math.max(0, Math.min(100, level));
  const scaled = Math.sqrt(clamped / 100);
  for (let i = 0; i < bars.length; i++) {
    const height = BAR_MIN_PX + scaled * BAR_SHAPE[i] * (BAR_MAX_PX - BAR_MIN_PX);
    bars[i].style.height = height.toFixed(1) + "px";
  }
}

function showResult(text) {
  resultMode = true;
  cardText.textContent = text;
  cardText.scrollTop = 0;
  copyBtn.textContent = "Copy";
  pill.hidden = true;
  card.hidden = false;
}

function exitResult() {
  resultMode = false;
  card.hidden = true;
  pill.hidden = false;
}

const tauri = window.__TAURI__;
if (tauri && tauri.event) {
  tauri.event.listen("pipeline-status", (event) => renderStatus(event.payload));
  tauri.event.listen("pipeline-error", () => renderStatus("error"));
  tauri.event.listen("recording-level", (event) => setLevel(event.payload));
  tauri.event.listen("overlay-result", (event) => showResult(event.payload));

  copyBtn.addEventListener("click", () => {
    tauri.event.emit("overlay-copy");
    copyBtn.textContent = "Copied";
  });
  dismissBtn.addEventListener("click", () => {
    tauri.event.emit("overlay-dismiss");
    exitResult();
  });

  // Recording controls. The Rust side resolves which recording is active and
  // either runs it through the pipeline or discards it.
  submitBtn.addEventListener("click", () => tauri.event.emit("overlay-submit"));
  cancelBtn.addEventListener("click", () => tauri.event.emit("overlay-cancel"));
}
