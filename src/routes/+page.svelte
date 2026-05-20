<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import {
    Check,
    Clipboard,
    Command,
    Copy,
    History,
    Keyboard,
    KeyRound,
    Languages,
    Mic,
    Play,
    Settings,
    Square,
    Type,
  } from "@lucide/svelte";
  import type { ApiKeyStatus, AppMode, AppSettings, AudioInputDevice, BootstrapState, HistoryEntry, PermissionSnapshot, PipelineResult, PipelineStatus, TargetLanguage } from "$lib/types";

  type SettingsSection = "app" | "history" | "model";
  type PermissionPane = "microphone" | "accessibility" | "inputMonitoring";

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

  const modelOptions = ["gpt-5.4-nano", "gpt-5.4-mini"];

  const fallbackSettings: AppSettings = {
    defaultMode: "dictate",
    targetLanguage: "English",
    hotkeyLabel: "fn",
    translateHotkeyLabel: "Option+fn",
    commandHotkeyLabel: "Shift+fn",
    microphoneDeviceName: null,
    history: "enabled",
    transcription: { backend: "openai" },
    transform: { backend: "openai", model: "gpt-5.4-nano" },
    command: { backend: "openai", model: "gpt-5.4-mini", webGrounding: true },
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

  let apiKeyEditing = $state(false);
  let apiKeyValue = $state("");
  let apiKeyPlaceholder = $state("Stored in macOS Keychain");
  let historyEntries = $state<HistoryEntry[]>([]);
  let historyLoading = $state(false);
  let audioInputDevices = $state<AudioInputDevice[]>([]);
  let registeredModes = $state<string[]>([]);
  let copiedEntryId = $state<string | null>(null);

  const sectionTitle = $derived(
    activeSection === "app" ? "App" : activeSection === "history" ? "History" : "Model",
  );

  const allPermissionsReady = $derived(
    permissions.microphone === "granted" && permissions.accessibility === "granted",
  );

  const microphoneLabel = $derived(settings.microphoneDeviceName ?? "Auto-detect");

  type SetupIssue = {
    id: string;
    title: string;
    hint: string;
    fixLabel?: string;
    fix?: () => void;
  };

  const setupIssues = $derived.by<SetupIssue[]>(() => {
    if (!runningInTauri) return [];
    const issues: SetupIssue[] = [];
    if (!apiKeyConfigured) {
      issues.push({
        id: "apiKey",
        title: "OpenAI API key not set",
        hint: "Vowel needs your key to transcribe and transform speech.",
        fixLabel: "Add key",
        fix: () => {
          activeSection = "model";
          apiKeyEditing = true;
        },
      });
    }
    if (permissions.microphone !== "granted") {
      issues.push({
        id: "microphone",
        title: "Microphone access not granted",
        hint: "Required to record your voice.",
        fixLabel: "Open settings",
        fix: () => openPermissionSettings("microphone"),
      });
    }
    if (permissions.accessibility !== "granted") {
      issues.push({
        id: "accessibility",
        title: "Accessibility access not granted",
        hint: "Required to paste results into the active app.",
        fixLabel: "Open settings",
        fix: () => openPermissionSettings("accessibility"),
      });
    }
    if (permissions.inputMonitoring !== "granted") {
      issues.push({
        id: "inputMonitoring",
        title: "Input Monitoring access not granted",
        hint: "Required for the fn-key trigger to be detected.",
        fixLabel: "Open settings",
        fix: () => openPermissionSettings("inputMonitoring"),
      });
    }
    if (registeredModes.length > 0 && registeredModes.length < 3) {
      issues.push({
        id: "shortcuts",
        title: "Some triggers could not be registered",
        hint: "Open the Triggers section and pick a supported shortcut.",
      });
    }
    return issues;
  });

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
      await loadApiKey();
      await loadHistory();
      await loadAudioInputDevices();
      await loadRegisteredShortcuts();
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
        registeredModes = await invoke<string[]>("register_shortcuts_command");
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
    if (runningInTauri && permissions.microphone !== "granted") {
      await openPermissionSettings("microphone");
      error = "Microphone permission is required before recording.";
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
    error = "";
    try {
      if (runningInTauri) {
        status = await invoke<PipelineStatus>("finish_and_process", { mode: settings.defaultMode });
      } else {
        status = "transcribing";
        await delay(1000);
        status = "transforming";
        await delay(700);
        status = "idle";
      }
    } catch (cause) {
      error = readableError(cause);
      status = "idle";
    }
  }

  async function cancelRecording() {
    try {
      if (runningInTauri) {
        status = await invoke<PipelineStatus>("cancel_test_dictation");
      } else {
        status = "idle";
      }
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function refreshPermissions() {
    if (!runningInTauri) return;
    error = "";
    try {
      permissions = await invoke<PermissionSnapshot>("check_permissions");
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function openPermissionSettings(pane: PermissionPane) {
    if (!runningInTauri) return;
    error = "";
    try {
      await invoke("open_permission_settings", { pane });
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function loadApiKey() {
    if (!runningInTauri) return;
    try {
      const saved = await invoke<ApiKeyStatus>("get_api_key_status", { providerId: "openai" });
      apiKeyConfigured = saved.configured;
      if (saved.configured && saved.lastFour) {
        apiKeyPlaceholder = "••••••••••••" + saved.lastFour;
      } else {
        apiKeyPlaceholder = "No API key set";
      }
    } catch {
      apiKeyPlaceholder = "Keychain unavailable";
    }
  }

  async function saveApiKey() {
    if (!runningInTauri || !apiKeyValue.trim()) return;
    error = "";
    try {
      await invoke("set_api_key", { providerId: "openai", value: apiKeyValue.trim() });
      apiKeyConfigured = true;
      apiKeyPlaceholder = "••••••••••••" + apiKeyValue.trim().slice(-4);
      apiKeyValue = "";
      apiKeyEditing = false;
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function removeApiKey() {
    if (!runningInTauri) return;
    error = "";
    try {
      await invoke("delete_api_key", { providerId: "openai" });
      apiKeyConfigured = false;
      apiKeyPlaceholder = "No API key set";
      apiKeyEditing = false;
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function loadHistory() {
    if (!runningInTauri || settings.history !== "enabled") return;
    historyLoading = true;
    try {
      historyEntries = await invoke<HistoryEntry[]>("get_history");
    } catch (cause) {
      error = readableError(cause);
    } finally {
      historyLoading = false;
    }
  }

  async function clearHistoryEntries() {
    if (!runningInTauri) return;
    error = "";
    try {
      await invoke("clear_history");
      historyEntries = [];
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function loadAudioInputDevices() {
    if (!runningInTauri) return;
    try {
      audioInputDevices = await invoke<AudioInputDevice[]>("list_audio_input_devices");
    } catch {
      audioInputDevices = [];
    }
  }

  async function loadRegisteredShortcuts() {
    if (!runningInTauri) return;
    try {
      registeredModes = await invoke<string[]>("register_shortcuts_command");
    } catch {
      registeredModes = [];
    }
  }

  async function copyHistoryEntry(entry: HistoryEntry) {
    try {
      await navigator.clipboard.writeText(entry.finalText);
      copiedEntryId = entry.id;
      setTimeout(() => {
        if (copiedEntryId === entry.id) copiedEntryId = null;
      }, 1500);
    } catch (cause) {
      error = readableError(cause);
    }
  }

  function formatHistoryTime(iso: string) {
    const d = new Date(iso);
    return d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
  }

  function modeLabel(mode: AppMode) {
    return mode === "dictate" ? "Dictate" : mode === "translate" ? "Translate" : "Command";
  }

  function truncateText(text: string, max: number) {
    text = text.replace(/\s+/g, " ");
    return text.length > max ? text.slice(0, max) + "…" : text;
  }

  function delay(ms: number) {
    return new Promise((resolve) => setTimeout(resolve, ms));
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
    if (activeSection === "history" && settings.history === "enabled") {
      loadHistory();
    } else if (settings.history === "disabled") {
      historyEntries = [];
    }
  });


  $effect(() => {
    if (loading || !runningInTauri) return;

    const snapshot = structuredClone(settings);
    const timeout = window.setTimeout(() => {
      void persistSettings(snapshot);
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
    const isActive = status === "recording" || status === "transcribing" || status === "transforming" || status === "pasting";
    if (!isActive || typeof window === "undefined") return;

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        if (status === "recording") {
          void cancelRecording();
        }
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  let tauriUnlistens: (() => void)[] = [];

  $effect(() => {
    if (!runningInTauri) return;

    (async () => {
      const unlistenStatus = await listen<PipelineStatus>("pipeline-status", (event) => {
        status = event.payload;
      });
      const unlistenResult = await listen<PipelineResult>("pipeline-result", async (event) => {
        if (activeSection === "history" && settings.history === "enabled") {
          await loadHistory();
        }
      });
      const unlistenError = await listen<string>("pipeline-error", (event) => {
        error = event.payload;
        status = "error";
      });
      const unlistenSettings = await listen<AppSettings>("settings-updated", async (event) => {
        settings = event.payload;
        await loadAudioInputDevices();
      });
      tauriUnlistens = [unlistenStatus, unlistenResult, unlistenError, unlistenSettings];
    })();

    return () => {
      tauriUnlistens.forEach((fn) => fn());
      tauriUnlistens = [];
    };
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
          <section class="vk-section" aria-labelledby="status-heading">
            <div class="vk-section__head">
              <span class="ds-spec">overview</span>
              <h2 id="status-heading" class="vk-section__title">Status</h2>
            </div>
            <div class="vk-section__body">
              {#if !runningInTauri}
                <p class="vk-value">Setup status appears when running the Vowel app.</p>
              {:else if setupIssues.length === 0}
                <div class="vk-health vk-health--ok">
                  <span class="vk-health__badge">Ready</span>
                  <p class="vk-value">Vowel is configured. Hold your trigger key to dictate.</p>
                </div>
              {:else}
                <div class="vk-health vk-health--warn">
                  <span class="vk-health__badge"
                    >{setupIssues.length} item{setupIssues.length === 1 ? "" : "s"} need attention</span
                  >
                  <ul class="vk-health__list">
                    {#each setupIssues as issue (issue.id)}
                      <li class="vk-health__item">
                        <div class="vk-health__text">
                          <div class="vk-health__title">{issue.title}</div>
                          <div class="vk-health__hint">{issue.hint}</div>
                        </div>
                        {#if issue.fix}
                          <button class="ds-btn ds-btn--sm" type="button" onclick={issue.fix}>
                            {issue.fixLabel}
                          </button>
                        {/if}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
            </div>
          </section>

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
                <div class="vk-row__label">Microphone</div>
                <div class="vk-row__control">
                  <span class="vk-value">{microphoneLabel}</span>
                  <div class="vk-row__hint">
                    Choose a different input from the menu bar tray.
                    {#if audioInputDevices.length > 0}
                      {audioInputDevices.length} input{audioInputDevices.length === 1 ? "" : "s"} detected.
                    {/if}
                  </div>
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
                <button class="vk-permission" type="button" onclick={() => openPermissionSettings("microphone")}>
                  <span class="vk-permission__icon"><Mic size={16} /></span>
                  <div>
                    <div class="vk-permission__label">Microphone</div>
                    <div class="vk-permission__hint">Required for recording.</div>
                  </div>
                  {#if permissions.microphone === "granted"}
                    <span class="ds-tag ds-tag--set">granted</span>
                  {:else if permissions.microphone === "denied"}
                    <span class="ds-tag ds-tag--denied">denied</span>
                  {:else}
                    <span class="ds-tag ds-tag--pending">pending</span>
                  {/if}
                </button>
                <button class="vk-permission" type="button" onclick={() => openPermissionSettings("accessibility")}>
                  <span class="vk-permission__icon"><Clipboard size={16} /></span>
                  <div>
                    <div class="vk-permission__label">Accessibility</div>
                    <div class="vk-permission__hint">Required for paste and selected-text command workflows.</div>
                  </div>
                  {#if permissions.accessibility === "granted"}
                    <span class="ds-tag ds-tag--set">granted</span>
                  {:else if permissions.accessibility === "denied"}
                    <span class="ds-tag ds-tag--denied">denied</span>
                  {:else}
                    <span class="ds-tag ds-tag--pending">pending</span>
                  {/if}
                </button>
                <button class="vk-permission" type="button" onclick={() => openPermissionSettings("inputMonitoring")}>
                  <span class="vk-permission__icon"><Keyboard size={16} /></span>
                  <div>
                    <div class="vk-permission__label">Input monitoring</div>
                    <div class="vk-permission__hint">Required to detect the fn-key trigger.</div>
                  </div>
                  {#if permissions.inputMonitoring === "granted"}
                    <span class="ds-tag ds-tag--set">granted</span>
                  {:else if permissions.inputMonitoring === "denied"}
                    <span class="ds-tag ds-tag--denied">denied</span>
                  {:else}
                    <span class="ds-tag ds-tag--pending">pending</span>
                  {/if}
                </button>
              </div>
              <div class="vk-actions">
                <button class="ds-btn ds-btn--sm" type="button" onclick={refreshPermissions}>Verify permissions</button>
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
                        <th scope="col" aria-label="Copy"></th>
                      </tr>
                    </thead>
                    <tbody>
                      {#if historyLoading}
                        <tr>
                          <td colspan="4" style="text-align: center">Loading…</td>
                        </tr>
                      {:else if historyEntries.length === 0}
                        <tr>
                          <td colspan="4" style="text-align: center">No history yet</td>
                        </tr>
                      {:else}
                        {#each historyEntries as entry}
                          <tr>
                            <td>{formatHistoryTime(entry.createdAt)}</td>
                            <td>
                              <span class="ds-tag ds-tag--system">{modeLabel(entry.mode)}</span>
                            </td>
                            <td title={entry.finalText}>{truncateText(entry.finalText, 60)}</td>
                            <td class="vk-history-copy">
                              <button
                                class="ds-btn ds-btn--icon ds-btn--sm"
                                type="button"
                                aria-label="Copy output"
                                onclick={() => copyHistoryEntry(entry)}
                              >
                                {#if copiedEntryId === entry.id}
                                  <Check size={13} />
                                {:else}
                                  <Copy size={13} />
                                {/if}
                              </button>
                            </td>
                          </tr>
                        {/each}
                      {/if}
                    </tbody>
                  </table>
                  <div class="vk-history-actions">
                    <button
                      class="ds-btn ds-btn--sm"
                      type="button"
                      onclick={clearHistoryEntries}
                      disabled={historyEntries.length === 0}
                    >Clear history</button>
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
                  {#if apiKeyEditing}
                    <label class="ds-field ds-field--pill">
                      <input
                        class="ds-input"
                        type="password"
                        bind:value={apiKeyValue}
                        placeholder="sk-…"
                      />
                    </label>
                    <div class="vk-api-actions">
                      <button class="ds-btn ds-btn--action ds-btn--sm" type="button" onclick={saveApiKey} disabled={!apiKeyValue.trim()}>
                        Save
                      </button>
                      <button class="ds-btn ds-btn--ghost ds-btn--sm" type="button" onclick={() => { apiKeyEditing = false; apiKeyValue = ""; }}>
                        Cancel
                      </button>
                    </div>
                  {:else}
                    <label class="ds-field ds-field--pill">
                      <KeyRound size={14} />
                      <input class="ds-input" type="text" value="" placeholder={apiKeyPlaceholder} onfocus={() => { apiKeyEditing = true; }} readonly />
                    </label>
                    <div class="vk-api-actions">
                      {#if apiKeyConfigured}
                        <button class="ds-btn ds-btn--ghost ds-btn--sm" type="button" onclick={removeApiKey}>
                          Remove
                        </button>
                      {/if}
                    </div>
                  {/if}
                </div>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Transcription</div>
                <div class="vk-row__control">
                  <label class="vk-select-btn">
                    <select class="vk-select" bind:value={settings.transcription.backend} aria-label="Transcription backend">
                      <option value="openai">OpenAI</option>
                      <option value="local" disabled>Local (coming soon)</option>
                    </select>
                  </label>
                  <div class="vk-row__hint">Model is chosen internally for v0.1.</div>
                </div>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Transform model</div>
                <div class="vk-row__control">
                  <div class="vk-model-row">
                    <label class="vk-select-btn">
                      <select class="vk-select" bind:value={settings.transform.backend} aria-label="Transform backend">
                        <option value="openai">OpenAI</option>
                        <option value="local" disabled>Local (coming soon)</option>
                      </select>
                    </label>
                    <label class="vk-select-btn">
                      <select class="vk-select" bind:value={settings.transform.model} aria-label="Transform model">
                        {#each modelOptions as model}
                          <option value={model}>{model}</option>
                        {/each}
                      </select>
                    </label>
                  </div>
                  <div class="vk-row__hint">Used for Dictate and Translate.</div>
                </div>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Command model</div>
                <div class="vk-row__control">
                  <div class="vk-model-row">
                    <label class="vk-select-btn">
                      <select class="vk-select" bind:value={settings.command.backend} aria-label="Command backend">
                        <option value="openai">OpenAI</option>
                        <option value="local" disabled>Local (coming soon)</option>
                      </select>
                    </label>
                    <label class="vk-select-btn">
                      <select class="vk-select" bind:value={settings.command.model} aria-label="Command model">
                        {#each modelOptions as model}
                          <option value={model}>{model}</option>
                        {/each}
                      </select>
                    </label>
                  </div>
                </div>
              </div>

              <div class="vk-row">
                <div class="vk-row__label">Web grounding</div>
                <div class="vk-row__control ds-toggle-row">
                  <span class="ds-body">{settings.command.webGrounding ? "On" : "Off"}</span>
                  <button
                    class="ds-toggle"
                    role="switch"
                    aria-label="Web grounding"
                    aria-checked={settings.command.webGrounding}
                    type="button"
                    onclick={() => (settings.command.webGrounding = !settings.command.webGrounding)}
                  ></button>
                  <div class="vk-row__hint">Lets Command search the web (OpenAI web search).</div>
                </div>
              </div>
            </div>
          </section>
        </div>
      {/if}
    </div>
  </section>

</main>
