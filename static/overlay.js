// Recording overlay: a minimal always-on-top status pill driven entirely by
// pipeline events. The Rust side shows/hides the window; this script only keeps
// the pill's contents in sync with the current pipeline state.

const STATES = {
  recording: ["Recording", "rec"],
  transcribing: ["Transcribing", "work"],
  transforming: ["Polishing", "work"],
  pasting: ["Inserting", "work"],
  error: ["Error", "err"],
  idle: ["Ready", "idle"],
};

const dot = document.getElementById("dot");
const label = document.getElementById("label");

function render(status) {
  const [text, state] = STATES[status] || STATES.idle;
  label.textContent = text;
  dot.dataset.state = state;
}

const tauri = window.__TAURI__;
if (tauri && tauri.event) {
  tauri.event.listen("pipeline-status", (event) => render(event.payload));
  tauri.event.listen("pipeline-error", () => render("error"));
}
