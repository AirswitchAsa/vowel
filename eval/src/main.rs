//! Vowel — live OpenAI API test and evaluation harness.
//!
//! Standalone from the Tauri app (it never pulls the GUI dependency tree). It
//! exercises the same OpenAI endpoints, models, and prompts the app uses, then
//! scores the results: word error rate for transcription, and an LLM-as-judge
//! rubric for transform (Dictate cleanup) and command quality.
//!
//! Usage:
//!   OPENAI_API_KEY=sk-... cargo run                  # run every section
//!   OPENAI_API_KEY=sk-... cargo run -- transcribe    # one section only
//!   cargo run -- transform | command
//!
//! If `OPENAI_API_KEY` is unset, the harness falls back to the same macOS
//! Keychain entry the Vowel app stores its key in (service
//! "app.vowel.desktop.openai", account "api-key"). Transcription audio is
//! generated once via TTS into `eval/fixtures/audio/` and reused on later runs.

mod openai;
mod prompts;
mod wer;

use std::path::PathBuf;
use std::process::ExitCode;

use openai::OpenAi;

// Models — mirror src-tauri/src/engines + src-tauri/src/settings.
const TRANSCRIPTION_MODEL: &str = "gpt-4o-mini-transcribe";
const TRANSFORM_MODEL: &str = "gpt-5.4-nano";
const COMMAND_MODEL: &str = "gpt-5.4-mini";
const JUDGE_MODEL: &str = "gpt-5.4-mini";
const TTS_MODEL: &str = "gpt-4o-mini-tts";

/// Command mode ships with web grounding on by default, so the eval drives the
/// `web_search` tool path too.
const COMMAND_WEB_GROUNDING: bool = true;

/// Transcription fixtures: `(name, reference text)`. The harness speaks the
/// reference with TTS, transcribes it back, and measures word error rate.
const TRANSCRIPTION_FIXTURES: &[(&str, &str)] = &[
    (
        "greeting",
        "Hi there, I just wanted to check in about the meeting we scheduled for tomorrow afternoon.",
    ),
    (
        "numbers",
        "The invoice total comes to four hundred and twenty seven dollars and fifty cents.",
    ),
    (
        "technical",
        "Please restart the server and clear the cache before running the deployment script again.",
    ),
    (
        "question",
        "Could you let me know whether the report is ready, and if not, when you expect to finish it?",
    ),
];

/// Transform fixtures: `(name, raw transcript)` — messy spoken text the Dictate
/// prompt should clean up.
const TRANSFORM_FIXTURES: &[(&str, &str)] = &[
    (
        "filler_heavy",
        "um so yeah i was thinking like maybe we could uh you know move the meeting to uh thursday because friday is is kind of packed for me",
    ),
    (
        "list_dictation",
        "okay so for the trip we need to pack sunscreen and uh towels and also we should book the hotel and rent a car",
    ),
    (
        "rambly_message",
        "hey just wanted to say thanks so much for helping out yesterday it really uh it really meant a lot and yeah let me know if you ever need anything",
    ),
];

/// Command fixtures: `(name, selected text, spoken instruction)`.
const COMMAND_FIXTURES: &[(&str, &str, &str)] = &[
    (
        "make_formal",
        "hey can u send me that file when u get a sec thx",
        "Rewrite this more formally and professionally.",
    ),
    (
        "fix_grammar",
        "their going to the store and they forgot they're list",
        "Fix the grammar mistakes.",
    ),
    (
        "summarize",
        "The quarterly results showed strong growth in the enterprise segment, with revenue up eighteen percent year over year, though consumer sales declined slightly because of seasonal factors.",
        "Summarize this in one short sentence.",
    ),
];

const TRANSFORM_RUBRIC: &str = "You are evaluating a speech-to-text cleanup feature. You receive a JSON object with `raw` (a raw spoken transcript) and `output` (the cleaned-up text the feature produced). Score how well `output` cleans `raw`: it must preserve meaning and the original language, remove filler words and false starts, fix punctuation and capitalization, and must NOT add facts that were not in `raw`. Respond with ONLY a JSON object of the form {\"score\": <integer 1-5>, \"reasoning\": \"<one short sentence>\"}, where 5 is excellent and 1 is poor.";

const COMMAND_RUBRIC: &str = "You are evaluating a voice command feature. You receive a JSON object with `selected` (the user's selected text), `instruction` (a spoken instruction), and `output` (what the feature produced). Score how well `output` carries out `instruction` applied to `selected`, with no unrelated additions and no explanatory preamble. Respond with ONLY a JSON object of the form {\"score\": <integer 1-5>, \"reasoning\": \"<one short sentence>\"}, where 5 is excellent and 1 is poor.";

fn main() -> ExitCode {
    let section = std::env::args().nth(1);
    let run = |name: &str| section.as_deref().map(|s| s == name).unwrap_or(true);

    let api_key = match resolve_api_key() {
        Ok(key) => key,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let client = match OpenAi::new(api_key) {
        Ok(client) => client,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("Vowel — live OpenAI evaluation");
    println!(
        "Models: transcription={TRANSCRIPTION_MODEL}  transform={TRANSFORM_MODEL}  command={COMMAND_MODEL}\n"
    );

    let mut failures = 0usize;
    if run("transcribe") {
        failures += run_transcription(&client);
    }
    if run("transform") {
        failures += run_transform(&client);
    }
    if run("command") {
        failures += run_command(&client);
    }

    if failures == 0 {
        println!("Summary: all API calls succeeded.");
        ExitCode::SUCCESS
    } else {
        println!("Summary: {failures} API call(s) failed — see errors above.");
        ExitCode::FAILURE
    }
}

/// Prefer `OPENAI_API_KEY`; fall back to the Vowel app's macOS Keychain entry.
fn resolve_api_key() -> Result<String, String> {
    if let Ok(key) = std::env::var("OPENAI_API_KEY") {
        if !key.trim().is_empty() {
            return Ok(key);
        }
    }
    // Mirrors src-tauri storage::keychain_service: the app namespaces its
    // Keychain service under its bundle id.
    match keyring::Entry::new("app.vowel.desktop.openai", "api-key") {
        Ok(entry) => match entry.get_password() {
            Ok(key) if !key.trim().is_empty() => Ok(key),
            _ => Err("No API key. Set OPENAI_API_KEY or configure a key in the Vowel app.".into()),
        },
        Err(e) => Err(format!(
            "No API key. Set OPENAI_API_KEY (Keychain unavailable: {e})."
        )),
    }
}

fn audio_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("audio")
}

fn run_transcription(client: &OpenAi) -> usize {
    println!("== Transcription — word error rate ==");
    let dir = audio_dir();
    let mut failures = 0;
    let mut rates = Vec::new();

    for (name, reference) in TRANSCRIPTION_FIXTURES {
        let path = dir.join(format!("{name}.wav"));
        if !path.exists() {
            print!("  {name:<14} generating audio… ");
            match client.tts(TTS_MODEL, reference, &path) {
                Ok(()) => println!("done"),
                Err(e) => {
                    println!("FAILED");
                    println!("    tts error: {e}");
                    failures += 1;
                    continue;
                }
            }
        }
        match client.transcribe(&path, TRANSCRIPTION_MODEL) {
            Ok(hypothesis) => {
                let rate = wer::word_error_rate(reference, &hypothesis);
                rates.push(rate);
                println!("  {name:<14} WER {:>6.1}%", rate * 100.0);
            }
            Err(e) => {
                println!("  {name:<14} FAILED");
                println!("    {e}");
                failures += 1;
            }
        }
    }

    if rates.is_empty() {
        println!();
    } else {
        let avg = rates.iter().sum::<f64>() / rates.len() as f64;
        println!(
            "  -> average WER {:.1}%   ({}/{} transcribed)\n",
            avg * 100.0,
            rates.len(),
            TRANSCRIPTION_FIXTURES.len()
        );
    }
    failures
}

fn run_transform(client: &OpenAi) -> usize {
    println!("== Transform — Dictate cleanup quality (1-5) ==");
    let mut failures = 0;
    let mut scores = Vec::new();

    for (name, raw) in TRANSFORM_FIXTURES {
        match client.respond(TRANSFORM_MODEL, prompts::dictation_system_prompt(), raw, false) {
            Ok(output) => {
                let payload = serde_json::json!({ "raw": raw, "output": output }).to_string();
                match judge(client, TRANSFORM_RUBRIC, &payload) {
                    Ok((score, reasoning)) => {
                        scores.push(score);
                        println!("  {name:<14} {score}/5   {reasoning}");
                    }
                    Err(e) => {
                        println!("  {name:<14} call ok, judge FAILED");
                        println!("    {e}");
                        failures += 1;
                    }
                }
            }
            Err(e) => {
                println!("  {name:<14} FAILED");
                println!("    {e}");
                failures += 1;
            }
        }
    }

    print_score_average(&scores, TRANSFORM_FIXTURES.len());
    failures
}

fn run_command(client: &OpenAi) -> usize {
    println!("== Command — instruction-following quality (1-5) ==");
    let mut failures = 0;
    let mut scores = Vec::new();

    for (name, selected, instruction) in COMMAND_FIXTURES {
        // The pipeline assembles command input as "Selected text: …\n\nTranscript: …".
        let input = format!("Selected text: {selected}\n\nTranscript: {instruction}");
        match client.respond(
            COMMAND_MODEL,
            prompts::command_system_prompt(),
            &input,
            COMMAND_WEB_GROUNDING,
        ) {
            Ok(output) => {
                let payload = serde_json::json!({
                    "selected": selected,
                    "instruction": instruction,
                    "output": output,
                })
                .to_string();
                match judge(client, COMMAND_RUBRIC, &payload) {
                    Ok((score, reasoning)) => {
                        scores.push(score);
                        println!("  {name:<14} {score}/5   {reasoning}");
                    }
                    Err(e) => {
                        println!("  {name:<14} call ok, judge FAILED");
                        println!("    {e}");
                        failures += 1;
                    }
                }
            }
            Err(e) => {
                println!("  {name:<14} FAILED");
                println!("    {e}");
                failures += 1;
            }
        }
    }

    print_score_average(&scores, COMMAND_FIXTURES.len());
    failures
}

fn print_score_average(scores: &[u8], total: usize) {
    if scores.is_empty() {
        println!();
        return;
    }
    let avg = scores.iter().map(|&s| s as f64).sum::<f64>() / scores.len() as f64;
    println!(
        "  -> average score {:.1}/5   ({}/{} scored)\n",
        avg,
        scores.len(),
        total
    );
}

/// Score one case with an LLM judge. Returns `(score 1-5, one-line reasoning)`.
fn judge(client: &OpenAi, rubric: &str, payload: &str) -> Result<(u8, String), String> {
    let raw = client.respond(JUDGE_MODEL, rubric, payload, false)?;
    let slice = extract_json_object(&raw)
        .ok_or_else(|| format!("judge did not return a JSON object: {raw}"))?;
    let value: serde_json::Value =
        serde_json::from_str(slice).map_err(|e| format!("judge JSON parse failed: {e}"))?;

    let score = value["score"]
        .as_u64()
        .or_else(|| value["score"].as_f64().map(|f| f.round() as u64))
        .ok_or_else(|| format!("judge response had no numeric score: {raw}"))?;
    let reasoning = value["reasoning"].as_str().unwrap_or("").trim().to_string();

    Ok((score.clamp(1, 5) as u8, reasoning))
}

/// Extract the first `{ … }` span, tolerating code fences or stray prose.
fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then(|| &text[start..=end])
}
