import { useEffect, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Preferences } from "./models";
import { errorMessage } from "./journal";

const channelName = "wisenote-preferences";
const defaults: Preferences = {
  country: "CN",
  zone: "Asia/Shanghai",
  language: "zh-CN",
  packs: [],
};

export function usePreferences() {
  const [preferences, setPreferences] = useState<Preferences>();
  const [error, setError] = useState("");
  useEffect(() => {
    if (!isTauri()) {
      setPreferences(defaults);
      return;
    }
    let revision = 0;
    const channel = new BroadcastChannel(channelName);
    async function read() {
      const generation = ++revision;
      try {
        const result = await invoke<Preferences>("get_preferences");
        if (generation === revision) {
          setPreferences(result);
          setError("");
        }
      } catch (cause) {
        if (generation === revision) {
          setPreferences((previous) => previous ?? defaults);
          setError(errorMessage(cause));
        }
      }
    }
    channel.onmessage = read;
    void read();
    return () => {
      revision++;
      channel.close();
    };
  }, []);
  return { preferences, error };
}

export async function savePreference(
  command: "set_region" | "set_language" | "import_language_pack",
  args: Record<string, unknown>,
) {
  await invoke<Preferences>(command, args);
  // Every open window, including the writer, reads the latest committed configuration.
  const channel = new BroadcastChannel(channelName);
  channel.postMessage(null);
  channel.close();
}
