<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    Check,
    Clipboard,
    Command,
    Languages,
    Mic,
    Play,
    Settings,
    ShieldCheck,
    Square,
    Type,
    Zap,
  } from "@lucide/svelte";
  import type { AppSettings, BootstrapState, PipelineStatus, TargetLanguage } from "$lib/types";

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
    commandHotkeyLabel: "Option+fn",
    recordingBehavior: "holdToTalk",
    history: "enabled",
    providerId: "openai",
  };

  let settings = $state<AppSettings>(fallbackSettings);
  let status = $state<PipelineStatus>("idle");
  let loading = $state(true);
  let saving = $state(false);
  let error = $state("");
  let runningInTauri = $state(false);

  const statusLabel = $derived(
    status === "idle"
      ? "Ready"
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
    } catch (cause) {
      error = readableError(cause);
    } finally {
      loading = false;
    }
  }

  async function saveSettings() {
    saving = true;
    error = "";
    try {
      if (runningInTauri) {
        settings = await invoke<AppSettings>("save_settings", { settings });
      }
    } catch (cause) {
      error = readableError(cause);
    } finally {
      saving = false;
    }
  }

  async function toggleTestRecording() {
    error = "";
    try {
      if (runningInTauri) {
        status = await invoke<PipelineStatus>(
          status === "recording" ? "stop_test_dictation" : "start_test_dictation",
        );
      } else {
        status = status === "recording" ? "idle" : "recording";
      }
    } catch (cause) {
      error = readableError(cause);
    }
  }

  function readableError(cause: unknown) {
    return cause instanceof Error ? cause.message : String(cause);
  }

  function isTauriRuntime() {
    return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  }

  $effect(() => {
    void loadBootstrap();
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
      <button class="vk-nav__button" aria-current="page">
        <Settings />
        <span>Settings</span>
      </button>
      <button class="vk-nav__button">
        <ShieldCheck />
        <span>Setup</span>
      </button>
      <button class="vk-nav__button">
        <Zap />
        <span>Pipeline</span>
      </button>
    </nav>

    <div class="vk-sidebar__footer">
      <div class="vk-status" data-status={status}>
        <span class="vk-status__dot" aria-hidden="true"></span>
        <span class="ds-spec ds-spec--ink">{statusLabel}</span>
      </div>
    </div>
  </aside>

  <section class="vk-main" aria-label="Vowel settings">
    <header class="vk-topbar">
      <div class="vk-topbar__left">
        <h1 class="vk-title">Settings</h1>
        <span class="ds-tag ds-tag--system">macOS v0.1</span>
      </div>
      <div class="vk-topbar__right">
        <button class="ds-btn ds-btn--icon ds-btn--sm" aria-label="Test recording" onclick={toggleTestRecording}>
          {#if status === "recording"}
            <Square size={14} />
          {:else}
            <Play size={14} />
          {/if}
        </button>
        <button class="ds-btn ds-btn--ink ds-btn--sm" disabled={saving || loading} onclick={saveSettings}>
          <span>{saving ? "Saving" : "Save"}</span>
        </button>
      </div>
    </header>

    <div class="vk-content">
      {#if error}
        <p class="vk-error">{error}</p>
      {/if}

      <section class="vk-section" aria-labelledby="mode-heading">
        <div class="vk-section__head">
          <span class="ds-spec">01 / mode</span>
          <h2 id="mode-heading" class="vk-section__title">Voice loop</h2>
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
            <div class="vk-row__label">Target language</div>
            <label class="vk-row__control ds-field">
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
              <div class="ds-segmented" role="tablist" aria-label="Recording behavior">
                <button
                  type="button"
                  role="tab"
                  aria-selected={settings.recordingBehavior === "holdToTalk"}
                  onclick={() => (settings.recordingBehavior = "holdToTalk")}
                >
                  Hold
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={settings.recordingBehavior === "toggle"}
                  onclick={() => (settings.recordingBehavior = "toggle")}
                >
                  Toggle
                </button>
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
            <div class="vk-row__label">Dictate / Translate</div>
            <label class="vk-row__control ds-field">
              <input class="ds-input" bind:value={settings.hotkeyLabel} />
            </label>
          </div>
          <div class="vk-row">
            <div class="vk-row__label">Command</div>
            <label class="vk-row__control ds-field">
              <input class="ds-input" bind:value={settings.commandHotkeyLabel} />
            </label>
          </div>
        </div>
      </section>

      <section class="vk-section" aria-labelledby="provider-heading">
        <div class="vk-section__head">
          <span class="ds-spec">03 / provider</span>
          <h2 id="provider-heading" class="vk-section__title">OpenAI</h2>
        </div>
        <div class="vk-section__body">
          <div class="vk-row">
            <div class="vk-row__label">API key</div>
            <div class="vk-row__control">
              <label class="ds-field ds-field--pill">
                <input class="ds-input" type="password" value="" placeholder="Stored in macOS Keychain" />
              </label>
              <div class="vk-row__hint">Vowel chooses low-cost provider defaults internally for v0.1.</div>
            </div>
          </div>
        </div>
      </section>

      <section class="vk-section" aria-labelledby="output-heading">
        <div class="vk-section__head">
          <span class="ds-spec">04 / output</span>
          <h2 id="output-heading" class="vk-section__title">Insertion</h2>
        </div>
        <div class="vk-section__body">
          <div class="vk-row">
            <div class="vk-row__label">Paste</div>
            <div class="vk-row__control">
              <div class="vk-row__hint">
                Vowel inserts through temporary clipboard paste, then restores the previous clipboard contents.
              </div>
            </div>
          </div>

          <div class="vk-row">
            <div class="vk-row__label">Local history</div>
            <div class="vk-row__control ds-toggle-row">
              <span class="ds-body">{settings.history === "enabled" ? "On" : "Off"}</span>
              <button
                class="ds-toggle"
                role="switch"
                aria-label="History"
                aria-checked={settings.history === "enabled"}
                type="button"
                onclick={() => (settings.history = settings.history === "enabled" ? "disabled" : "enabled")}
              >
                <span class="ds-toggle__thumb"></span>
              </button>
            </div>
          </div>
        </div>
      </section>

      <section class="vk-section" aria-labelledby="setup-heading">
        <div class="vk-section__head">
          <span class="ds-spec">05 / setup</span>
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
              <span class="ds-tag">Pending</span>
            </div>
            <div class="vk-permission">
              <span class="vk-permission__icon"><Clipboard size={16} /></span>
              <div>
                <div class="vk-permission__label">Accessibility</div>
                <div class="vk-permission__hint">Required for paste and selected-text command workflows.</div>
              </div>
              <span class="ds-tag">Pending</span>
            </div>
            <div class="vk-permission">
              <span class="vk-permission__icon"><Check size={16} /></span>
              <div>
                <div class="vk-permission__label">Hotkey</div>
                <div class="vk-permission__hint">Default: {settings.hotkeyLabel}</div>
              </div>
              <span class="ds-tag ds-tag--system">Set</span>
            </div>
          </div>
        </div>
      </section>

      <section class="vk-section" aria-labelledby="overlay-heading">
        <div class="vk-section__head">
          <span class="ds-spec">06 / state</span>
          <h2 id="overlay-heading" class="vk-section__title">Overlay</h2>
        </div>
        <div class="vk-section__body">
          <div class="vk-overlay-preview">
            <div class="vk-overlay-bubble">
              <span class="vk-status" data-status={status}>
                <span class="vk-status__dot" aria-hidden="true"></span>
              </span>
              <span class="ds-spec ds-spec--ink">{statusLabel}</span>
            </div>
            <div class="vk-actions">
              <button class="ds-btn ds-btn--sm" onclick={toggleTestRecording}>
                {status === "recording" ? "Stop" : "Test"}
              </button>
            </div>
          </div>
        </div>
      </section>
    </div>
  </section>
</main>
