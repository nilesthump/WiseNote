import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import type { ModelSettingUpdate, ModelSettings } from "./models";

const channelName = "wisenote-model-settings";
type FieldUpdate = ModelSettingUpdate & {
  field: "apiKey" | "baseUrl" | "model";
};

export function ModelSettingsPanel() {
  const [settings, setSettings] = useState<ModelSettings>();
  const [error, setError] = useState("");
  const reads = useRef(0);

  async function read() {
    const revision = ++reads.current;
    try {
      const result = await invoke<ModelSettings>("get_model_settings");
      if (revision === reads.current) {
        setSettings(result);
        setError("");
      }
    } catch (cause) {
      if (revision === reads.current) setError(errorMessage(cause));
    }
  }

  useEffect(() => {
    const channel = new BroadcastChannel(channelName);
    channel.onmessage = read;
    void read();
    return () => {
      reads.current++;
      channel.close();
    };
  }, []);

  async function save(request: FieldUpdate) {
    const updated = await invoke<ModelSettings>("set_model_setting", {
      request,
    });
    const field = request.field === "apiKey" ? "keyStatus" : request.field;
    setSettings(
      (previous) => previous && { ...previous, [field]: updated[field] },
    );
    const channel = new BroadcastChannel(channelName);
    channel.postMessage(null);
    channel.close();
  }

  return (
    <>
      {settings && (
        <fieldset>
          <SettingInput
            field="baseUrl"
            label="Base URL"
            saved={settings.baseUrl}
            save={save}
            placeholder="https://api.example.com"
          />
          <SettingInput
            field="apiKey"
            label="API key"
            saved=""
            keyStatus={settings.keyStatus}
            save={save}
          />
          <SettingInput
            field="model"
            label="模型名称"
            saved={settings.model}
            save={save}
          />
        </fieldset>
      )}
      {!settings && !error && <p role="status">{t("正在读取模型设置…")}</p>}
      {error && (
        <div className="feedback error" role="alert">
          <p>{error}</p>
          <button className="action" onClick={() => void read()}>
            {t("重新读取")}
          </button>
        </div>
      )}
    </>
  );
}

function SettingInput({
  field,
  label,
  saved,
  keyStatus,
  placeholder,
  save,
}: {
  field: FieldUpdate["field"];
  label: string;
  saved: string;
  keyStatus?: string;
  placeholder?: string;
  save: (request: FieldUpdate) => Promise<void>;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const hasKey = keyStatus === "ready" || keyStatus === "unreadable";
  const hint =
    field === "baseUrl"
      ? t(
          "可填写 HTTP(S) 根地址、版本或代理前缀，也可粘贴完整的 /chat/completions 地址。保存后显示 API 前缀。",
        )
      : keyStatus === "unreadable"
        ? t("无法解密已保存的密钥，请重新输入。")
        : undefined;

  async function commit(value: string | null) {
    if (busy || value === null) return;
    if (value === saved && !(field === "apiKey" && hasKey)) {
      setDraft(null);
      setError("");
      return;
    }
    setBusy(true);
    setError("");
    try {
      await save({ field, value });
      setDraft(null);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="model-setting">
      <label>
        {t(label)}
        <input
          name={field}
          type={field === "apiKey" ? "password" : "text"}
          autoComplete={field === "apiKey" ? "new-password" : "off"}
          spellCheck={false}
          placeholder={hasKey ? "••••••••" : placeholder}
          value={draft ?? saved}
          readOnly={busy}
          aria-invalid={!!error}
          aria-describedby={hint ? `${field}-hint` : undefined}
          onChange={(event) => {
            setDraft(event.target.value);
            setError("");
          }}
          onBlur={() => void commit(draft)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.nativeEvent.isComposing) {
              event.preventDefault();
              event.currentTarget.blur();
            }
          }}
        />
      </label>
      {hint && (
        <small
          id={`${field}-hint`}
          role={keyStatus === "unreadable" ? "status" : undefined}
        >
          {hint}
        </small>
      )}
      {hasKey && draft === null && (
        <button
          className="action"
          disabled={busy}
          onClick={() => void commit("")}
        >
          {t("清除已保存的密钥")}
        </button>
      )}
      {error && (
        <p className="feedback error" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
