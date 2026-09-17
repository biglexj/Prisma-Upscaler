import React from "react";
import { ServerHealth, APP_VERSION } from "../services/types";
import { Sparkles, Settings, Activity, Cpu, RefreshCw } from "lucide-react";

interface HeaderProps {
  serverHealth: ServerHealth | null;
  serverUrl: string;
  onOpenSettings: () => void;
  onCheckUpdates?: () => void;
  isCheckingUpdate?: boolean;
}

export const Header: React.FC<HeaderProps> = ({
  serverHealth,
  serverUrl: _serverUrl,
  onOpenSettings,
  onCheckUpdates,
  isCheckingUpdate,
}) => {
  const isOnline = serverHealth?.status === "ready";

  return (
    <header className="header-container">
      <div className="header-brand">
        <div className="brand-icon">
          <img
            src="/icon/icon.png"
            alt="Prisma Upscaler"
            className="brand-logo-img"
          />
        </div>
        <div className="brand-info">
          <div className="brand-title-row">
            <span className="brand-title">PRISMA</span>
            <span className="brand-tag">UPSCALER</span>
            {import.meta.env.DEV && (
              <span className="brand-dev-badge" title="Entorno de Desarrollo / Debug">
                DEV
              </span>
            )}
            <span
              className="version-pill clickable-pill"
              onClick={onCheckUpdates}
              title="Comprobar actualizaciones"
            >
              v{APP_VERSION}
              {isCheckingUpdate && (
                <RefreshCw size={10} className="animate-spin ml-1" />
              )}
            </span>
          </div>
          <span className="brand-sub">Super-resolución neuronal con IA</span>
        </div>
      </div>

      <div className="header-actions">
        {/* Status indicator */}
        <button
          className={`server-status-pill ${isOnline ? "online" : "offline"}`}
          onClick={onOpenSettings}
          title="Ver estado del motor de IA y configuración"
        >
          <span className="status-dot" />
          <span className="status-label">
            {isOnline
              ? (serverHealth?.is_local_engine ? "Motor Local" : "GPU Lista")
              : "Sin Motor"}
          </span>
          {isOnline && serverHealth && (
            <span className="status-chip">
              <Cpu size={12} /> {serverHealth.is_local_engine ? "Vulkan" : `GPU ${serverHealth.gpu_id}`}
            </span>
          )}
          {isOnline && serverHealth?.active_jobs ? (
            <span className="status-chip active-jobs">
              <Activity size={12} className="animate-spin" /> {serverHealth.active_jobs}
            </span>
          ) : null}
        </button>

        {/* Settings button */}
        <button
          className="icon-button"
          onClick={onOpenSettings}
          title="Configuración de Servidor e IA"
        >
          <Settings size={18} />
        </button>
      </div>
    </header>
  );
};
