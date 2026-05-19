<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    ArrowUp,
    Clipboard,
    Command,
    Copy,
    History,
    Keyboard,
    KeyRound,
    Languages,
    LoaderCircle,
    Mic,
    Play,
    Settings,
    Square,
    Trash2,
    Type,
  } from "@lucide/svelte";
  import type { AppSettings, BootstrapState, PermissionSnapshot, PipelineStatus, TargetLanguage } from "$lib/types";

  type SettingsSection = "app" | "history" | "model";

  const targetLanguages: TargetLanguage[] = [
    "English",
    "Spanish",
    "French",
    "German",
    "Italian",
    "Portuguese",
    "Chinese",
    "Japanese",
    "Korean",
  ];

  const fallbackSettings: AppSettings = {
    defaultMode: "dictate",
    targetLanguage: "English",
    hotkeyLabel: "fn",
    translateHotkeyLabel: "Option+fn",
    commandHotkeyLabel: "Shift+fn",
    history: "enabled",
  };

  let settings = $state<AppSettings>(fallbackSettings);
  let status = $state<PipelineStatus>("idle");
  let permissions = $state<PermissionSnapshot>({ microphone: "unknown", accessibility: "unknown", inputMonitoring: "unknown" });
  let apiKeyConfigured = $state(false);
  let activeSection = $state<SettingsSection>("app");
  let recordingShortcut = $state<"dictate" | "translate" | "command" | null>(null);
  let loading = $state(true);
  let error = $state("");
  let runningInTauri = $state(false);

  let waveHeights = $state<number[]>([4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
  let audioCtx: AudioContext | null = null;
  let analyserNode: AnalyserNode | null = null;
  let audioStream: MediaStream | null = null;
  let waveFrame: number | null = null;

  const waveBars = 11;

  let resultText = $state("");
  let showResult = $state(false);

  const settingsSnapshot = $derived(JSON.stringify(settings));
  const sectionTitle = $derived(
    activeSection === "app" ? "App" : activeSection === "history" ? "History" : "Model",
  );

  const allPermissionsReady = $derived(
    permissions.microphone === "granted" && permissions.accessibility === "granted",
  );

  const statusDot = $derived(
    status === "recording" ? "recording"
    : status === "idle" && (!allPermissionsReady || !apiKeyConfigured) ? "pending"
    : status,
  );

  const statusLabel = $derived(
    status === "idle"
      ? (allPermissionsReady
          ? (apiKeyConfigured ? "Ready" : "Pending provider")
          : (apiKeyConfigured ? "Pending permissions" : "Pending"))
      : status === "recording"
        ? "Recording"
        : status === "transcribing"
          ? "Transcribing"
          : status === "transforming"
            ? "Transforming"
            : status === "pasting"
              ? "Pasting"
              : "Needs attention",
  );

  async function loadBootstrap() {
    runningInTauri = isTauriRuntime();
    if (!runningInTauri) {
      loading = false;
      return;
    }

    try {
      const bootstrap = await invoke<BootstrapState>("get_bootstrap_state");
      settings = bootstrap.settings;
      status = bootstrap.status;
      permissions = bootstrap.permissions;
      apiKeyConfigured = bootstrap.apiKeyConfigured ?? false;
    } catch (cause) {
      error = readableError(cause);
    } finally {
      loading = false;
    }
  }

  async function persistSettings(nextSettings: AppSettings) {
    error = "";
    try {
      if (runningInTauri) {
        await invoke<AppSettings>("save_settings", { settings: nextSettings });
      }
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function toggleTestRecording() {
    error = "";
    if (status === "recording") {
      await submitRecording();
      return;
    }
    try {
      if (runningInTauri) {
        status = await invoke<PipelineStatus>("start_test_dictation");
      } else {
        status = "recording";
      }
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function submitRecording() {
    stopAudioCapture();
    try {
      if (runningInTauri) {
        status = await invoke<PipelineStatus>("stop_test_dictation");
      } else {
        status = "transcribing";
      }
    } catch (cause) {
      error = readableError(cause);
      return;
    }

    await delay(1000);
    status = "transforming";
    await delay(700);
    resultText =
      "This is a simulated output. In production, Vowel will show the actual transcribed and polished text here, ready to copy and paste wherever you need it.";
    showResult = true;
    status = "idle";
  }

  async function cancelRecording() {
    stopAudioCapture();
    try {
      if (runningInTauri) {
        status = await invoke<PipelineStatus>("stop_test_dictation");
      } else {
        status = "idle";
      }
    } catch (cause) {
      error = readableError(cause);
    }
  }

  function copyResult() {
    if (typeof navigator !== "undefined" && navigator.clipboard) {
      navigator.clipboard.writeText(resultText);
    }
    showResult = false;
    resultText = "";
  }

  function dismissResult() {
    showResult = false;
    resultText = "";
  }

  function delay(ms: number) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  async function startAudioCapture() {
    stopAudioCapture();
    try {
      audioStream = await navigator.mediaDevices.getUserMedia({ audio: true });
      audioCtx = new AudioContext();
      analyserNode = audioCtx.createAnalyser();
      analyserNode.fftSize = 64;
      analyserNode.smoothingTimeConstant = 0.4;
      const source = audioCtx.createMediaStreamSource(audioStream);
      source.connect(analyserNode);

      const dataArray = new Uint8Array(analyserNode.frequencyBinCount);

      const tick = () => {
        if (!analyserNode) return;
        analyserNode.getByteFrequencyData(dataArray);
        waveHeights = Array.from(dataArray.slice(0, waveBars)).map(
          (v) => Math.max(3, (v / 255) * 22),
        );
        waveFrame = requestAnimationFrame(tick);
      };
      tick();
    } catch {
      // mic not available — keep CSS animation fallback
    }
  }

  function stopAudioCapture() {
    if (waveFrame !== null) {
      cancelAnimationFrame(waveFrame);
      waveFrame = null;
    }
    if (audioCtx) {
      audioCtx.close();
      audioCtx = null;
      analyserNode = null;
    }
    if (audioStream) {
      audioStream.getTracks().forEach((t) => t.stop());
      audioStream = null;
    }
    waveHeights = [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4];
  }

  function readableError(cause: unknown) {
    return cause instanceof Error ? cause.message : String(cause);
  }

  function isTauriRuntime() {
    return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  }

  function shortcutParts(shortcut: string) {
    return shortcut
      .split("+")
      .map((part) => part.trim())
      .filter(Boolean);
  }

  function startShortcutRecording(target: "dictate" | "translate" | "command") {
    recordingShortcut = recordingShortcut === target ? null : target;
  }

  function readableShortcutKey(key: string) {
    const aliases: Record<string, string> = {
      " ": "Space",
      ArrowUp: "Up",
      ArrowRight: "Right",
      ArrowDown: "Down",
      ArrowLeft: "Left",
      Escape: "Esc",
    };

    if (aliases[key]) return aliases[key];
    if (key.length === 1) return key.toUpperCase();
    return key;
  }

  function shortcutFromEvent(event: KeyboardEvent) {
    const keys: string[] = [];
    if (event.metaKey) keys.push("Command");
    if (event.altKey) keys.push("Option");
    if (event.ctrlKey) keys.push("Control");
    if (event.shiftKey) keys.push("Shift");

    if (!["Meta", "Alt", "Control", "Shift"].includes(event.key)) {
      keys.push(readableShortcutKey(event.key));
    }

    return keys.join("+");
  }

  $effect(() => {
    void loadBootstrap();
  });

  $effect(() => {
    if (loading || !runningInTauri) return;

    const nextSettings = JSON.parse(settingsSnapshot) as AppSettings;
    const timeout = window.setTimeout(() => {
      void persistSettings(nextSettings);
    }, 120);

    return () => window.clearTimeout(timeout);
  });

  $effect(() => {
    if (!recordingShortcut || typeof window === "undefined") return;

    let captured = false;

    const onKeyDown = (event: KeyboardEvent) => {
      if (captured) return;

      event.preventDefault();
      event.stopPropagation();

      if (event.key === "Escape") {
        captured = true;
        recordingShortcut = null;
        return;
      }

      const shortcut = shortcutFromEvent(event);
      if (!shortcut || ["Command", "Option", "Control", "Shift"].includes(shortcut)) return;

      captured = true;

      if (recordingShortcut === "dictate") {
        settings.hotkeyLabel = shortcut;
      } else if (recordingShortcut === "translate") {
        settings.translateHotkeyLabel = shortcut;
      } else {
        settings.commandHotkeyLabel = shortcut;
      }
      recordingShortcut = null;
    };

    window.addEventListener("keydown", onKeyDown, { capture: true });
    return () => window.removeEventListener("keydown", onKeyDown, { capture: true });
  });

  $effect(() => {
    const isActive = status === "recording" || status === "transcribing" || status === "transforming" || showResult;
    if (!isActive || typeof window === "undefined") return;

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        if (showResult) {
          dismissResult();
        } else if (status === "recording") {
          void cancelRecording();
        }
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  $effect(() => {
    if (status === "recording") {
      void startAudioCapture();
    } else {
      stopAudioCapture();
    }
  });
</script>

<svelte:head>
  <title>Vowel</title>
</svelte:head>

<main class="vk-app">
  <aside class="vk-sidebar" aria-label="Vowel navigation">
    <div class="vk-brand">
      <span class="vk-brand__mark" aria-hidden="true"></span>
      <span class="vk-brand__name">vowel</span>
    </div>

    <nav class="vk-nav">
      <button
        class="vk-nav__button"
        aria-current={activeSection === "app" ? "page" : undefined}
        onclick={() => (activeSection = "app")}
      >
        <Settings />
        <span>App</span>
      </button>
      <button
        class="vk-nav__button"
        aria-current={activeSection === "history" ? "page" : undefined}
        onclick={() => (activeSection = "history")}
      >
        <History />
        <span>History</span>
      </button>
      <button
        class="vk-nav__button"
        aria-current={activeSection === "model" ? "page" : undefined}
        onclick={() => (activeSection = "model")}
      >
        <KeyRound />
        <span>Model</span>
      </button>
    </nav>
  </aside>

  <div class="vk-status" data-status={statusDot}>
    <span class="vk-status__dot" aria-hidden="true"></span>
    <span class="ds-spec ds-spec--ink">{statusLabel}</span>
  </div>

  <section class="vk-main" aria-label="Vowel settings">
    <header class="vk-topbar">
      <div class="vk-topbar__left">
        <h1 class="vk-title">{sectionTitle}</h1>
      </div>
      <div class="vk-topbar__right">
        <button class="ds-btn ds-btn--icon ds-btn--sm" aria-label="Test recording" onclick={toggleTestRecording}>
          {#if status === "recording"}
            <Square size={14} />
          {:else}
            <Play size={14} />
          {/if}
        </button>
      </div>
    </header>

    <div class="vk-content">
      {#if error}
        <p class="vk-error">{error}</p>
      {/if}

      {#if activeSection === "app"}
        <div id="app-section" aria-label="App settings">
          <section class="vk-section" aria-labelledby="app-heading">
            <div class="vk-section__head">
              <span class="ds-spec">01 / app</span>
              <h2 id="app-heading" class="vk-section__title">General</h2>
            </div>
            <div class="vk-section__body">
              <div class="vk-row">
                <div class="vk-row__label">Default mode</div>
                <div class="vk-row__control">
                  <div class="ds-segmented" role="tablist" aria-label="Default mode">
                    <button
                      type="button"
                      role="tab"
                      aria-selected={settings.defaultMode === "dictate"}
                      onclick={() => (settings.defaultMode = "dictate")}
                    >
                      <Type size={13} />
                      Dictate
                    </button>
                    <button
                      type="button"
                      role="tab"
                      aria-selected={settings.defaultMode === "translate"}
                      onclick={() => (settings.defaultMode = "translate")}
                    >
                      <Languages size={13} />
                      Translate
                    </button>
                    <button
                      type="button"
                      role="tab"
                      aria-selected={settings.defaultMode === "command"}
                      onclick={() => (settings.defaultMode = "command")}
                    >
                      <Command size={13} />
                      Command
                    </button>
                  </div>
                </div>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Translate target</div>
                <label class="vk-row__control vk-select-btn">
                  <Languages size={14} />
                  <select class="vk-select" bind:value={settings.targetLanguage} aria-label="Translate target language">
                    {#each targetLanguages as language}
                      <option value={language}>{language}</option>
                    {/each}
                  </select>
                </label>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Recording</div>
                <div class="vk-row__control">
                  <span class="vk-value">Hold and toggle triggers are both supported</span>
                </div>
              </div>
            </div>
          </section>

          <section class="vk-section" aria-labelledby="shortcuts-heading">
            <div class="vk-section__head">
              <span class="ds-spec">02 / shortcuts</span>
              <h2 id="shortcuts-heading" class="vk-section__title">Triggers</h2>
            </div>
            <div class="vk-section__body">
              <div class="vk-row">
                <div class="vk-row__label">Dictate</div>
                <div class="vk-row__control vk-shortcut-row">
                  <button
                    class={`vk-shortcut-combo ${recordingShortcut === "dictate" ? "vk-shortcut-combo--recording" : ""}`}
                    type="button"
                    aria-label="Record dictate shortcut"
                    aria-pressed={recordingShortcut === "dictate"}
                    onclick={() => startShortcutRecording("dictate")}
                  >
                    {#if recordingShortcut === "dictate"}
                      <span class="vk-shortcut-capture">Press keys</span>
                    {:else}
                      {#each shortcutParts(settings.hotkeyLabel) as key}
                        <span class="vk-keycap">{key}</span>
                      {/each}
                      <span class="vk-shortcut-hover">Click to record</span>
                    {/if}
                  </button>
                </div>
              </div>
              <div class="vk-row">
                <div class="vk-row__label">Translate</div>
                <div class="vk-row__control vk-shortcut-row">
                  <button
                    class={`vk-shortcut-combo ${recordingShortcut === "translate" ? "vk-shortcut-combo--recording" : ""}`}
                    type="button"
                    aria-label="Record translate shortcut"
                    aria-pressed={recordingShortcut === "translate"}
                    onclick={() => startShortcutRecording("translate")}
                  >
                    {#if recordingShortcut === "translate"}
                      <span class="vk-shortcut-capture">Press keys</span>
                    {:else}
                      {#each shortcutParts(settings.translateHotkeyLabel) as key}
                        <span class="vk-keycap">{key}</span>
                      {/each}
                      <span class="vk-shortcut-hover">Click to record</span>
                    {/if}
                  </button>
                </div>
              </div>
              <div class="vk-row">
                <div class="vk-row__label">Command</div>
                <div class="vk-row__control vk-shortcut-row">
                  <button
                    class={`vk-shortcut-combo ${recordingShortcut === "command" ? "vk-shortcut-combo--recording" : ""}`}
                    type="button"
                    aria-label="Record command shortcut"
                    aria-pressed={recordingShortcut === "command"}
                    onclick={() => startShortcutRecording("command")}
                  >
                    {#if recordingShortcut === "command"}
                      <span class="vk-shortcut-capture">Press keys</span>
                    {:else}
                      {#each shortcutParts(settings.commandHotkeyLabel) as key}
                        <span class="vk-keycap">{key}</span>
                      {/each}
                      <span class="vk-shortcut-hover">Click to record</span>
                    {/if}
                  </button>
                </div>
              </div>
            </div>
          </section>

          <section class="vk-section" aria-labelledby="setup-heading">
            <div class="vk-section__head">
              <span class="ds-spec">03 / setup</span>
              <h2 id="setup-heading" class="vk-section__title">Permissions</h2>
            </div>
            <div class="vk-section__body">
              <div class="vk-permission-list">
                <div class="vk-permission">
                  <span class="vk-permission__icon"><Mic size={16} /></span>
                  <div>
                    <div class="vk-permission__label">Microphone</div>
                    <div class="vk-permission__hint">Required for recording.</div>
                  </div>
                  {#if permissions.microphone === "granted"}
                    <span class="ds-tag ds-tag--set">granted</span>
                  {:else}
                    <span class="ds-tag ds-tag--pending">pending</span>
                  {/if}
                </div>
                <div class="vk-permission">
                  <span class="vk-permission__icon"><Clipboard size={16} /></span>
                  <div>
                    <div class="vk-permission__label">Accessibility</div>
                    <div class="vk-permission__hint">Required for paste and selected-text command workflows.</div>
                  </div>
                  {#if permissions.accessibility === "granted"}
                    <span class="ds-tag ds-tag--set">granted</span>
                  {:else}
                    <span class="ds-tag ds-tag--pending">pending</span>
                  {/if}
                </div>
                <div class="vk-permission">
                  <span class="vk-permission__icon"><Keyboard size={16} /></span>
                  <div>
                    <div class="vk-permission__label">Hotkey</div>
                    <div class="vk-permission__hint">Listening for global keyboard shortcut.</div>
                  </div>
                  <span class="ds-tag ds-tag--set">set</span>
                </div>
              </div>
            </div>
          </section>

          <section class="vk-section" aria-labelledby="updates-heading">
            <div class="vk-section__head">
              <span class="ds-spec">04 / app</span>
              <h2 id="updates-heading" class="vk-section__title">Updates</h2>
            </div>
            <div class="vk-section__body">
              <div class="vk-row">
                <div class="vk-row__label">Version</div>
                <div class="vk-row__control">
                  <span class="vk-value">0.1.0</span>
                </div>
              </div>
              <div class="vk-actions">
                <button class="ds-btn ds-btn--sm" type="button" disabled>Check for updates</button>
              </div>
            </div>
          </section>
        </div>
      {:else if activeSection === "history"}
        <div id="history-section" aria-label="History settings">
          <section class="vk-section" aria-labelledby="history-heading">
            <div class="vk-section__head">
              <span class="ds-spec">01 / history</span>
              <h2 id="history-heading" class="vk-section__title">Local</h2>
            </div>
            <div class="vk-section__body">
              <div class="vk-row">
                <div class="vk-row__label">History</div>
                <div class="vk-row__control ds-toggle-row">
                  <span class="ds-body">{settings.history === "enabled" ? "On" : "Off"}</span>
                  <button
                    class="ds-toggle"
                    role="switch"
                    aria-label="History"
                    aria-checked={settings.history === "enabled"}
                    type="button"
                    onclick={() => (settings.history = settings.history === "enabled" ? "disabled" : "enabled")}
                  ></button>
                </div>
              </div>

              {#if settings.history === "enabled"}
              <div class="vk-row">
                <div class="vk-row__label">Storage</div>
                <div class="vk-row__control">
                  <span class="vk-value">Local only</span>
                </div>
              </div>

              <div class="vk-row vk-row--stack">
                <div class="vk-row__label">Entries</div>
                <div class="vk-row__control">
                  <table class="vk-history-table">
                    <thead>
                      <tr>
                        <th scope="col">Time</th>
                        <th scope="col">Mode</th>
                        <th scope="col">Output</th>
                      </tr>
                    </thead>
                    <tbody>
                      <tr>
                        <td colspan="3" style="text-align: center">No history yet</td>
                      </tr>
                    </tbody>
                  </table>
                  <div class="vk-history-actions">
                    <button class="ds-btn ds-btn--sm" type="button" disabled>Clear history</button>
                  </div>
                </div>
              </div>
              {/if}
            </div>
          </section>
        </div>
      {:else}
        <div id="model-section" aria-label="Model settings">
          <section class="vk-section" aria-labelledby="model-heading">
            <div class="vk-section__head">
              <span class="ds-spec">01 / model</span>
              <h2 id="model-heading" class="vk-section__title">OpenAI</h2>
            </div>
            <div class="vk-section__body">
              <div class="vk-row">
                <div class="vk-row__label">API key</div>
                <div class="vk-row__control">
                  <label class="ds-field">
                    <KeyRound size={14} />
                    <input class="ds-input" type="text" value="" placeholder="Stored in macOS Keychain" />
                  </label>
                </div>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Model routing</div>
                <div class="vk-row__control">
                  <span class="vk-value">Automatic</span>
                  <div class="vk-row__hint">Vowel chooses low-cost defaults internally for v0.1.</div>
                </div>
              </div>
            </div>
          </section>
        </div>
      {/if}
    </div>
  </section>

  {#if status !== "idle" && status !== "error"}
    {@const processing = status !== "recording"}
    <div class="vk-overlay" class:vk-overlay--processing={processing}>
      <button
        class="vk-overlay__cancel"
        onclick={cancelRecording}
        disabled={processing}
        aria-label="Cancel recording"
      >
        <Trash2 size={14} />
      </button>
      <div class="vk-overlay__center">
        <div class="vk-overlay__wave" style="visibility: {processing ? 'hidden' : 'visible'}">
          {#each waveHeights as height}
            <span class="vk-wave-bar" style="height: {height}px"></span>
          {/each}
        </div>
        <span class="vk-overlay__label" style="visibility: {processing ? 'visible' : 'hidden'}">{statusLabel}</span>
      </div>
      <button
        class="vk-overlay__submit"
        onclick={submitRecording}
        disabled={processing}
        aria-label="Stop recording"
      >
        {#if processing}
          <LoaderCircle size={14} />
        {:else}
          <ArrowUp size={14} />
        {/if}
      </button>
    </div>
  {/if}

  {#if showResult}
    <div class="vk-result">
      <div class="vk-result__scroll">
        <p class="vk-result__text">{resultText}</p>
      </div>
      <div class="vk-result__actions">
        <button class="ds-btn ds-btn--ink ds-btn--sm" onclick={copyResult}>
          <Copy size={12} />
          Copy
        </button>
        <span class="vk-result__hint">or Esc to dismiss</span>
      </div>
    </div>
  {/if}
</main>
