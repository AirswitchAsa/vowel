<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    Check,
    Clipboard,
    Languages,
    Mic,
    Play,
    Settings,
    ShieldCheck,
    Square,
    Type,
    Zap,
  } from "@lucide/svelte";
  import type { AppSettings, BootstrapState, PipelineStatus } from "$lib/types";

  const fallbackSettings: AppSettings = {
    defaultMode: "dictate",
    targetLanguage: "English",
    hotkeyLabel: "fn",
    recordingBehavior: "holdToTalk",
    outputBehavior: "autoPaste",
    history: "off",
    providerId: "openai",
    models: {
      transcriptionModel: "gpt-4o-mini-transcribe",
      polishModel: "gpt-4.1-mini",
    },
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
          : status === "polishing"
            ? "Polishing"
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
  <title>Vokal</title>
</svelte:head>

<main class="vk-app">
  <aside class="vk-sidebar" aria-label="Vokal navigation">
    <div class="vk-brand">
      <span class="vk-brand__mark" aria-hidden="true"></span>
      <span class="vk-brand__name">vokal</span>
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

  <section class="vk-main" aria-label="Vokal settings">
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
              </div>
            </div>
          </div>

          <div class="vk-row">
            <div class="vk-row__label">Target language</div>
            <label class="vk-row__control ds-field">
              <input class="ds-input" bind:value={settings.targetLanguage} placeholder="English" />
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

      <section class="vk-section" aria-labelledby="provider-heading">
        <div class="vk-section__head">
          <span class="ds-spec">02 / provider</span>
          <h2 id="provider-heading" class="vk-section__title">OpenAI</h2>
        </div>
        <div class="vk-section__body">
          <div class="vk-row">
            <div class="vk-row__label">API key</div>
            <div class="vk-row__control">
              <label class="ds-field ds-field--pill">
                <input class="ds-input" type="password" value="" placeholder="Stored in macOS Keychain" />
              </label>
              <div class="vk-row__hint">Milestone 1 wires this field to Keychain.</div>
            </div>
          </div>

          <div class="vk-field-grid">
            <div class="vk-row vk-row--stack">
              <div class="vk-row__label">Transcription</div>
              <label class="vk-row__control ds-field">
                <input class="ds-input" bind:value={settings.models.transcriptionModel} />
              </label>
            </div>
            <div class="vk-row vk-row--stack">
              <div class="vk-row__label">Polish</div>
              <label class="vk-row__control ds-field">
                <input class="ds-input" bind:value={settings.models.polishModel} />
              </label>
            </div>
          </div>
        </div>
      </section>

      <section class="vk-section" aria-labelledby="output-heading">
        <div class="vk-section__head">
          <span class="ds-spec">03 / output</span>
          <h2 id="output-heading" class="vk-section__title">Insertion</h2>
        </div>
        <div class="vk-section__body">
          <div class="vk-row">
            <div class="vk-row__label">Paste behavior</div>
            <div class="vk-row__control">
              <div class="ds-segmented" role="tablist" aria-label="Paste behavior">
                <button
                  type="button"
                  role="tab"
                  aria-selected={settings.outputBehavior === "autoPaste"}
                  onclick={() => (settings.outputBehavior = "autoPaste")}
                >
                  <Clipboard size={13} />
                  Auto-paste
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={settings.outputBehavior === "clipboardOnly"}
                  onclick={() => (settings.outputBehavior = "clipboardOnly")}
                >
                  Clipboard
                </button>
              </div>
            </div>
          </div>

          <div class="vk-row">
            <div class="vk-row__label">History</div>
            <div class="vk-row__control ds-toggle-row">
              <span class="ds-body">Off</span>
              <button class="ds-toggle" role="switch" aria-label="History" aria-checked="false" type="button" disabled>
                <span class="ds-toggle__thumb"></span>
              </button>
            </div>
          </div>
        </div>
      </section>

      <section class="vk-section" aria-labelledby="setup-heading">
        <div class="vk-section__head">
          <span class="ds-spec">04 / setup</span>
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
                <div class="vk-permission__hint">Required for paste simulation.</div>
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
          <span class="ds-spec">05 / state</span>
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
