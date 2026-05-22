// Pure logic for the microphone picker in the settings UI.

import type { AudioInputDevice } from "./types";

export interface MicrophoneOption {
  /** The `microphoneDeviceName` value; `null` selects auto-detect. */
  value: string | null;
  label: string;
  /** True when the saved device is no longer among the detected inputs. */
  unavailable: boolean;
}

/**
 * Build the microphone picker options: an Auto-detect entry, every detected
 * input, and — when the saved device has disappeared — a trailing entry for it
 * so the picker still reflects the stored selection instead of showing blank.
 */
export function microphoneOptions(
  devices: AudioInputDevice[],
  selected: string | null,
): MicrophoneOption[] {
  const options: MicrophoneOption[] = [
    { value: null, label: "Auto-detect", unavailable: false },
  ];

  for (const device of devices) {
    options.push({ value: device.name, label: device.name, unavailable: false });
  }

  if (selected && !devices.some((device) => device.name === selected)) {
    options.push({
      value: selected,
      label: `${selected} (unavailable)`,
      unavailable: true,
    });
  }

  return options;
}
