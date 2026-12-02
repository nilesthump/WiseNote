import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { FormEvent } from "react";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import type {
  ModelProfile,
  ModelProfileUpdate,
  NewModelProfile,
} from "./models";

const profileChanges = new BroadcastChannel("wisenote-model-settings");
type Editor = ModelProfile | "new";

export function ModelSettingsPanel() {
  const [profiles, setProfiles] = useState<ModelProfile[]>();
  const [editor, setEditor] = useState<Editor>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const reads = useRef(0);

  async function read() {
    const revision = ++reads.current;
    try {
      const result = await invoke<ModelProfile[]>("list_model_profiles");
      if (revision === reads.current) {
        setProfiles(result);
        setError("");
      }
    } catch (cause) {
      if (revision === reads.current) setError(errorMessage(cause));
    }
  }

  useEffect(() => {
    profileChanges.addEventListener("message", read);
    void read();
    return () => {
      reads.current++;
      profileChanges.removeEventListener("message", read);
    };
  }, []);

  async function change(action: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await action();
      setEditor(undefined);
      profileChanges.postMessage(null);
      await read();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      {editor ? (
        <ProfileEditor
          profile={editor === "new" ? undefined : editor}
          busy={busy}
          save={change}
          cancel={() => {
            setEditor(undefined);
            setError("");
          }}
        />
      ) : profiles ? (
        <fieldset disabled={busy} aria-label={t("模型配置")}>
          {!profiles.some((profile) => profile.selected) && (
            <p role="status">{t("请先选择或新增模型配置")}</p>
          )}
          {profiles.map((profile) => (
            <div className="model-profile" key={profile.id}>
              <label>
                <input
                  type="radio"
                  name="selectedProfile"
                  value={profile.id}
                  checked={profile.selected}
                  onChange={() =>
                    void change(() =>
                      invoke("select_model_profile", { id: profile.id }),
                    )
                  }
                />
                <span>{profile.displayName}</span>
              </label>
              <small>
                {[
                  profile.baseUrl !== profile.displayName && profile.baseUrl,
                  profile.model,
                ]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
              {profile.keyStatus === "unreadable" && (
                <p className="error">
                  {t("无法读取已保存的密钥，请新增替代配置")}
                </p>
              )}
              <div className="profile-actions">
                <button
                  className="action"
                  onClick={() => {
                    setEditor(profile);
                    setError("");
                  }}
                >
                  {t("编辑配置")}
                </button>
                <button
                  className="action danger"
                  aria-label={t("删除“{title}”", {
                    title: profile.displayName,
                  })}
                  onClick={() =>
                    void change(() =>
                      invoke("delete_model_profile", { id: profile.id }),
                    )
                  }
                >
                  {t("删除配置")}
                </button>
              </div>
            </div>
          ))}
          <button
            className="action primary"
            onClick={() => {
              setEditor("new");
              setError("");
            }}
          >
            {t("新增配置")}
          </button>
        </fieldset>
      ) : (
        !error && <p role="status">{t("正在读取模型设置…")}</p>
      )}
      {error && (
        <div className="feedback error" role="alert">
          <p>{error}</p>
          {!editor && (
            <button
              className="action"
              disabled={busy}
              onClick={() => void read()}
            >
              {t("重新读取")}
            </button>
          )}
        </div>
      )}
    </>
  );
}

function ProfileEditor({
  profile,
  busy,
  save,
  cancel,
}: {
  profile?: ModelProfile;
  busy: boolean;
  save: (action: () => Promise<void>) => Promise<void>;
  cancel: () => void;
}) {
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const values = new FormData(event.currentTarget);
    const metadata = {
      name: String(values.get("name")),
      baseUrl: String(values.get("baseUrl")),
      model: String(values.get("model")),
    };
    if (profile) {
      const request: ModelProfileUpdate = { ...metadata, id: profile.id };
      void save(() => invoke("update_model_profile", { request }));
    } else {
      const request: NewModelProfile = {
        ...metadata,
        apiKey: String(values.get("apiKey")),
      };
      void save(() => invoke("create_model_profile", { request }));
    }
  }

  return (
    <form onSubmit={submit} autoComplete="off">
      <fieldset disabled={busy}>
        <legend>{t(profile ? "编辑配置" : "新增配置")}</legend>
        <label>
          {t("配置名称（可选）")}
          <input name="name" defaultValue={profile?.name} autoFocus />
        </label>
        <label>
          {t("Base URL")}
          <input
            name="baseUrl"
            defaultValue={profile?.baseUrl}
            spellCheck={false}
            placeholder="https://api.example.com"
            aria-describedby="baseUrl-hint"
          />
          <small id="baseUrl-hint">
            {t(
              "可填写 HTTP(S) 根地址、版本或代理前缀，也可粘贴完整的 /chat/completions 地址。保存后显示 API 前缀。",
            )}
          </small>
        </label>
        <label>
          {t("模型名称")}
          <input
            name="model"
            defaultValue={profile?.model}
            placeholder={t("留空以自动发现模型")}
            spellCheck={false}
          />
        </label>
        {!profile && (
          <label>
            {t("API key（可选）")}
            <input
              type="password"
              name="apiKey"
              autoComplete="new-password"
              spellCheck={false}
            />
          </label>
        )}
        <div className="profile-actions">
          <button className="action primary" type="submit">
            {t("保存配置")}
          </button>
          <button className="action" type="button" onClick={cancel}>
            {t("取消")}
          </button>
        </div>
      </fieldset>
    </form>
  );
}
