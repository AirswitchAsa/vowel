<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import {
    Clipboard,
    History,
    Keyboard,
    KeyRound,
    Languages,
    Mic,
    Play,
    Settings,
    Square,
  } from "@lucide/svelte";
  import type { ApiKeyStatus, AppMode, AppSettings, AudioInputDevice, BootstrapState, HistoryEntry, PermissionSnapshot, PipelineResult, PipelineStatus, TargetLanguage } from "$lib/types";
  import { containsFnKey, keyTokenFromCode, shortcutFromEvent, shortcutParts } from "$lib/shortcuts";
  import { formatHistoryTime, modeLabel, truncateText } from "$lib/format";
  import { microphoneOptions } from "$lib/audio";
  import {
    computeSetupIssues,
    computeStatusDot,
    computeStatusLabel,
    permissionsReady,
    type SetupIssueId,
  } from "$lib/setup";

  type SettingsSection = "app" | "history" | "model";
  type PermissionPane = "microphone" | "accessibility" | "inputMonitoring";
  type ShortcutTarget = "dictate" | "translate" | "command";

  // The in-app recorder reads webview keydown events, which never include the
  // macOS fn key. These presets keep fn-based bindings reachable.
  const fnPresets = ["fn", "Shift+fn", "Option+fn", "Control+fn"];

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
  let recordingShortcut = $state<ShortcutTarget | null>(null);
  let loading = $state(true);
  let error = $state("");
  let runningInTauri = $state(false);

  let apiKeyEditing = $state(false);
  let apiKeyValidating = $state(false);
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

  const allPermissionsReady = $derived(permissionsReady(permissions));

  const micOptions = $derived(
    microphoneOptions(audioInputDevices, settings.microphoneDeviceName),
  );

  const usesFnKey = $derived(
    containsFnKey([
      settings.hotkeyLabel,
      settings.translateHotkeyLabel,
      settings.commandHotkeyLabel,
    ]),
  );

  function setupIssueFix(id: SetupIssueId): (() => void) | undefined {
    switch (id) {
      case "apiKey":
        return () => {
          activeSection = "model";
          beginApiKeyEdit();
        };
      case "microphone":
        return () => openPermissionSettings("microphone");
      case "accessibility":
        return () => openPermissionSettings("accessibility");
      case "inputMonitoring":
        return () => openPermissionSettings("inputMonitoring");
      case "shortcuts":
        return undefined;
    }
  }

  const setupIssues = $derived(
    computeSetupIssues({ runningInTauri, apiKeyConfigured, permissions, registeredModes }).map(
      (issue) => ({ ...issue, fix: setupIssueFix(issue.id) }),
    ),
  );

  const statusDot = $derived(computeStatusDot(status, allPermissionsReady, apiKeyConfigured));

  const statusLabel = $derived(
    computeStatusLabel(status, allPermissionsReady, apiKeyConfigured),
  );

  // When everything is set up there is nothing to communicate; the indicator
  // then drops its frame and dot and shows only the bare "Ready" label.
  const statusReady = $derived(statusLabel === "Ready");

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

  // A test recording drives the same backend pipeline as a hotkey-triggered
  // Dictate request, so these invokes carry no return value — `status` flows
  // back through the `pipeline-status` event, and failures through
  // `pipeline-error`, exactly as they do for a real trigger.
  async function toggleTestRecording() {
    error = "";
    if (status === "recording") {
      await submitRecording();
      return;
    }
    try {
      if (runningInTauri) {
        await invoke("start_test_dictation");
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
        await invoke("finish_and_process");
      } else {
        status = "transcribing";
        await delay(1000);
        status = "transforming";
        await delay(700);
        status = "idle";
      }
    } catch (cause) {
      error = readableError(cause);
    }
  }

  async function cancelRecording() {
    error = "";
    try {
      if (runningInTauri) {
        await invoke("cancel_test_dictation");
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
    if (!runningInTauri || !apiKeyValue.trim() || apiKeyValidating) return;
    const value = apiKeyValue.trim();
    error = "";
    apiKeyValidating = true;
    try {
      // Verify the key with OpenAI before storing it, so a wrong key is caught
      // here rather than surfacing later as a failed dictation.
      await invoke("validate_api_key", { providerId: "openai", value });
      await invoke("set_api_key", { providerId: "openai", value });
      apiKeyConfigured = true;
      apiKeyPlaceholder = "••••••••••••" + value.slice(-4);
      apiKeyValue = "";
      apiKeyEditing = false;
    } catch (cause) {
      error = readableError(cause);
    } finally {
      apiKeyValidating = false;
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
      apiKeyValue = "";
    } catch (cause) {
      error = readableError(cause);
    }
  }

  function beginApiKeyEdit() {
    apiKeyValue = "";
    apiKeyEditing = true;
  }

  function cancelApiKeyEdit() {
    if (apiKeyValidating) return;
    apiKeyEditing = false;
    apiKeyValue = "";
  }

  function handleApiKeyKeydown(event: KeyboardEvent) {
    if (event.key === "Enter") {
      event.preventDefault();
      void saveApiKey();
    } else if (event.key === "Escape") {
      event.preventDefault();
      cancelApiKeyEdit();
    }
  }

  function focusOnMount(node: HTMLElement) {
    node.focus();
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

  function delay(ms: number) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  function readableError(cause: unknown) {
    return cause instanceof Error ? cause.message : String(cause);
  }

  function isTauriRuntime() {
    return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  }

  function startShortcutRecording(target: ShortcutTarget) {
    recordingShortcut = recordingShortcut === target ? null : target;
  }

  function applyShortcutPreset(preset: string) {
    if (recordingShortcut === "dictate") {
      settings.hotkeyLabel = preset;
    } else if (recordingShortcut === "translate") {
      settings.translateHotkeyLabel = preset;
    } else if (recordingShortcut === "command") {
      settings.commandHotkeyLabel = preset;
    }
    recordingShortcut = null;
  }

  $effect(() => {
    void loadBootstrap();
  });

  // macOS only reveals a permission change when re-queried. Poll while any
  // permission is still ungranted so a grant — whether made in System Settings
  // or through an in-app TCC prompt — is reflected without a manual refresh.
  $effect(() => {
    if (!runningInTauri) return;

    const allGranted =
      permissions.microphone === "granted" &&
      permissions.accessibility === "granted" &&
      permissions.inputMonitoring === "granted";
    if (allGranted) return;

    const interval = window.setInterval(() => void refreshPermissions(), 2000);
    return () => window.clearInterval(interval);
  });

  // A grant made in System Settings only becomes visible when re-queried. The
  // poll covers in-app prompts; this re-checks the moment Vowel regains focus,
  // so returning from System Settings reflects the new state immediately.
  $effect(() => {
    if (!runningInTauri) return;

    let unlisten: (() => void) | undefined;
    void getCurrentWindow()
      .onFocusChanged(({ payload: focused }) => {
        if (focused) void refreshPermissions();
      })
      .then((fn) => {
        unlisten = fn;
      });

    return () => unlisten?.();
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

    // Use `$state.snapshot`, never `structuredClone`: Tauri's macOS webview is
    // WebKit, and WebKit's `structuredClone` throws `DataCloneError` on a
    // Svelte state proxy. That threw inside this effect before the invoke was
    // ever reached, so no settings change — shortcuts included — was ever
    // saved or sent to the backend.
    const snapshot = $state.snapshot(settings);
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

      // Wait for a real, mappable key — ignore bare modifier presses and any
      // key with no token the Rust shortcut parser understands.
      if (!keyTokenFromCode(event.code)) return;
      const shortcut = shortcutFromEvent(event);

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

  <div class="vk-status" class:vk-status--bare={statusReady} data-status={statusDot}>
    <span class="vk-status__dot" aria-hidden="true"></span>
    <span class="ds-spec ds-spec--ink">{statusLabel}</span>
  </div>

  <section class="vk-main" aria-label="Vowel settings">
    <header class="vk-topbar">
      <div class="vk-topbar__left">
        <h1 class="vk-title">{sectionTitle}</h1>
      </div>
      <div class="vk-topbar__right">
        <button
          class="ds-btn ds-btn--icon ds-btn--sm"
          aria-label="Test recording"
          title="Test recording"
          onclick={toggleTestRecording}
        >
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
                <p class="vk-value">Ready</p>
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
                <label class="vk-row__control vk-select-btn">
                  <Mic size={14} />
                  <select
                    class="vk-select"
                    bind:value={settings.microphoneDeviceName}
                    aria-label="Microphone input device"
                  >
                    {#each micOptions as option}
                      <option value={option.value}>{option.label}</option>
                    {/each}
                  </select>
                </label>
              </div>
            </div>
          </section>

          <section class="vk-section" aria-labelledby="shortcuts-heading">
            <div class="vk-section__head">
              <span class="ds-spec">02 / shortcuts</span>
              <h2 id="shortcuts-heading" class="vk-section__title">Triggers</h2>
            </div>
            <div class="vk-section__body">
              {#snippet triggerRow(rowLabel: string, target: ShortcutTarget, combo: string)}
                <div class="vk-row">
                  <div class="vk-row__label">{rowLabel}</div>
                  <div class="vk-row__control vk-shortcut-row">
                    <button
                      class={`vk-shortcut-combo ${recordingShortcut === target ? "vk-shortcut-combo--recording" : ""}`}
                      type="button"
                      aria-label={`Record ${rowLabel} shortcut`}
                      aria-pressed={recordingShortcut === target}
                      onclick={() => startShortcutRecording(target)}
                    >
                      {#if recordingShortcut === target}
                        <span class="vk-shortcut-capture">Press keys</span>
                      {:else}
                        {#each shortcutParts(combo) as key}
                          <span class="vk-keycap">{key}</span>
                        {/each}
                        <span class="vk-shortcut-hover">Click to record</span>
                      {/if}
                    </button>
                    {#if recordingShortcut === target}
                      <div class="vk-shortcut-presets" role="group" aria-label="fn key presets">
                        {#each fnPresets as preset}
                          <button
                            class="vk-preset-chip"
                            type="button"
                            onclick={() => applyShortcutPreset(preset)}
                          >
                            {preset}
                          </button>
                        {/each}
                      </div>
                      <p class="vk-shortcut-hint">
                        Combinations reserved by macOS or another app can't be captured.
                      </p>
                    {:else if runningInTauri && !loading && !registeredModes.includes(target)}
                      <p class="vk-trigger-error">
                        This shortcut couldn't be registered — it may already be used by macOS
                        or another app. Pick a different combination.
                      </p>
                    {/if}
                  </div>
                </div>
              {/snippet}

              {@render triggerRow("Dictate", "dictate", settings.hotkeyLabel)}
              {@render triggerRow("Translate", "translate", settings.translateHotkeyLabel)}
              {@render triggerRow("Command", "command", settings.commandHotkeyLabel)}

              {#if usesFnKey}
                <p class="vk-trigger-note">
                  If pressing <span class="vk-keycap vk-keycap--sm">fn</span> opens the emoji picker,
                  set System Settings → Keyboard → “Press 🌐 key to” → “Do Nothing”.
                </p>
              {/if}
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
                            <td class="vk-history-output" title={entry.finalText}
                              >{truncateText(entry.finalText, 200)}</td
                            >
                            <td class="vk-history-copy">
                              <button
                                class="ds-btn ds-btn--sm vk-history-copy__btn"
                                class:is-visible={copiedEntryId === entry.id}
                                type="button"
                                onclick={() => copyHistoryEntry(entry)}
                              >
                                {copiedEntryId === entry.id ? "Copied" : "Copy"}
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
                <div class="vk-row__control vk-key-control">
                  {#if apiKeyEditing}
                    <label class="ds-field vk-key-field">
                      <KeyRound size={14} />
                      <input
                        class="ds-input"
                        type="password"
                        bind:value={apiKeyValue}
                        placeholder="sk-…"
                        disabled={apiKeyValidating}
                        onkeydown={handleApiKeyKeydown}
                        use:focusOnMount
                      />
                    </label>
                    <div class="vk-key-hint">
                      {#if apiKeyValidating}
                        <span>Checking key with OpenAI…</span>
                      {:else}
                        <span>
                          <kbd class="vk-kbd">Enter</kbd> to confirm,
                          <kbd class="vk-kbd">Esc</kbd> to cancel
                        </span>
                        {#if apiKeyConfigured}
                          <button class="vk-key-revoke" type="button" onclick={removeApiKey}>
                            Revoke key
                          </button>
                        {/if}
                      {/if}
                    </div>
                  {:else}
                    <button
                      class={`vk-key-display ${apiKeyConfigured ? "" : "vk-key-display--empty"}`}
                      type="button"
                      aria-label={apiKeyConfigured ? "Change or revoke API key" : "Add API key"}
                      onclick={beginApiKeyEdit}
                    >
                      <KeyRound size={14} />
                      <span class="vk-key-text">
                        {apiKeyConfigured ? apiKeyPlaceholder : "Add API key"}
                      </span>
                    </button>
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
