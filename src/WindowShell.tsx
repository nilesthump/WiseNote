import { t } from "./i18n";
import { useEffect, useState, type MouseEvent, type ReactNode } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { DewButton, DewContainer } from "./DewButton";
import "./window-shell.css";

export function ControlBar({
  left,
  right,
}: {
  left?: ReactNode;
  right?: ReactNode;
}) {
  return (
    <header className="window-bar" data-tauri-drag-region>
      <div className="window-bar-group" data-tauri-drag-region>
        {left}
      </div>
      <div className="window-bar-group" data-tauri-drag-region>
        {right}
      </div>
    </header>
  );
}

export function Sidebar({
  groups,
  bottom,
  label,
}: {
  groups: { id: string; weight: number; content: ReactNode }[];
  bottom?: ReactNode;
  label: string;
}) {
  return (
    <aside className="window-sidebar" aria-label={label}>
      {groups.map(({ id, weight, content }) => (
        <div key={id} className="sidebar-section" style={{ flexGrow: weight }}>
          {content}
        </div>
      ))}
      {bottom && <div className="sidebar-bottom">{bottom}</div>}
    </aside>
  );
}

export type SidebarPage = "new-schedule" | "schedules" | "reports" | "settings";

export function MainSidebar({
  onOpen,
}: {
  onOpen: (page: SidebarPage) => void;
}) {
  const pages = [
    ["new-schedule", "+", "新增日程"],
    ["schedules", "≡", "查看日程"],
    ["reports", "▦", "查看月报"],
  ] as const;
  return (
    <Sidebar
      label={t("主导航")}
      groups={[
        {
          id: "navigation",
          weight: 1,
          content: (
            <DewContainer motion>
              {pages.map(([page, icon, title]) => (
                <DewButton
                  key={page}
                  collision
                  burst
                  onBurstEnd={() => onOpen(page)}
                >
                  <span className="sidebar-symbol" aria-hidden="true">
                    {icon}
                  </span>
                  {t(title)}
                </DewButton>
              ))}
            </DewContainer>
          ),
        },
      ]}
      bottom={
        <DewContainer motion>
          <DewButton collision burst onBurstEnd={() => onOpen("settings")}>
            <span className="sidebar-symbol" aria-hidden="true">
              ⚙
            </span>
            {t("设置")}
          </DewButton>
        </DewContainer>
      }
    />
  );
}

function useWindowMaximized(
  desktop: boolean,
  onError: (message: string) => void,
) {
  const [maximized, setMaximized] = useState<boolean>();
  useEffect(() => {
    if (!desktop) return;
    const win = getCurrentWindow();
    let live = true;
    const refresh = () =>
      win
        .isMaximized()
        .then((value) => {
          if (live) setMaximized(value);
        })
        .catch((cause) => {
          if (live) onError(String(cause));
        });
    const subscription = win
      .onResized(refresh)
      .catch((cause) => onError(String(cause)));
    void subscription.then(refresh);
    return () => {
      live = false;
      void subscription.then((unlisten) => unlisten?.());
    };
  }, [desktop, onError]);
  return maximized;
}

function WindowActions({
  maximized,
  onError,
}: {
  maximized: boolean;
  onError: (message: string) => void;
}) {
  const win = getCurrentWindow();
  const actions = [
    ["minimize", "最小化", () => win.minimize()],
    [
      maximized ? "restore" : "maximize",
      maximized ? "还原" : "最大化",
      () => win.toggleMaximize(),
    ],
    ["close", "关闭", () => win.close()],
  ] as const;
  return (
    <div className="window-actions" role="group" aria-label={t("窗口控制")}>
      {actions.map(([icon, label, action]) => (
        <button
          key={icon}
          type="button"
          title={t(label)}
          aria-label={t(label)}
          className={`window-action window-action-${icon}`}
          onClick={() => action().catch((cause) => onError(String(cause)))}
        >
          <span aria-hidden="true" />
        </button>
      ))}
    </div>
  );
}

const edges = [
  "North",
  "East",
  "South",
  "West",
  "NorthEast",
  "NorthWest",
  "SouthEast",
  "SouthWest",
] as const;

function ResizeEdges({ onError }: { onError: (message: string) => void }) {
  return edges.map((edge) => (
    <div
      aria-hidden="true"
      key={edge}
      className="resize-edge"
      data-edge={edge}
      onMouseDown={(e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        e.stopPropagation();
        getCurrentWindow()
          .startResizeDragging(edge)
          .catch((cause) => onError(String(cause)));
      }}
    />
  ));
}

const interactive =
  "a,button,input,textarea,select,label,dialog,summary,[tabindex],[contenteditable],[role=button],[data-no-drag]";

function dragBackground(event: MouseEvent, onError: (message: string) => void) {
  if (
    event.button !== 0 ||
    !(event.target instanceof Element) ||
    event.target.closest(interactive)
  )
    return;
  event.preventDefault();
  const win = getCurrentWindow();
  const action =
    event.detail === 2 ? win.toggleMaximize() : win.startDragging();
  action.catch((cause) => onError(String(cause)));
}

export function WindowShell({
  title = t("智记"),
  leftSidebar,
  rightSidebar,
  controlBar,
  children,
  footer,
}: {
  title?: string;
  leftSidebar?: ReactNode;
  rightSidebar?: ReactNode;
  controlBar?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
}) {
  const [error, setError] = useState("");
  const desktop = isTauri();
  const maximized = useWindowMaximized(desktop, setError);
  return (
    <div className="window-shell">
      {controlBar === undefined ? (
        <ControlBar
          left={
            <span className="window-title" data-tauri-drag-region>
              {title}
            </span>
          }
          right={
            desktop && (
              <WindowActions maximized={!!maximized} onError={setError} />
            )
          }
        />
      ) : (
        controlBar
      )}
      <div
        className="window-body"
        onMouseDown={
          controlBar === null && desktop
            ? (e) => dragBackground(e, setError)
            : undefined
        }
      >
        {leftSidebar}
        <div className="window-content">{children}</div>
        {rightSidebar}
      </div>
      {footer}
      {error && (
        <p className="feedback error" role="alert">
          {t("窗口操作失败 · {error}", { error })}
        </p>
      )}
      {maximized === false && <ResizeEdges onError={setError} />}
    </div>
  );
}
