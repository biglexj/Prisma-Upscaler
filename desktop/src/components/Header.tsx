import React from "react";
import { ServerHealth } from "../services/types";
import { Sparkles, Settings, Activity, Cpu } from "lucide-react";

interface HeaderProps {
  serverHealth: ServerHealth | null;
  serverUrl: string;
  onOpenSettings: () => void;
}

export const Header: React.FC<HeaderProps> = ({
  serverHealth,
  serverUrl,
  onOpenSettings,
}) => {
  const isOnline = serverHealth?.status === "ready";

  return (
    <header className="header-container">
      <div className="header-brand">
        <div className="brand-icon">
          <Sparkles className="icon-sparkle" size={20} />
        </div>
        <div className="brand-info">
          <div className="brand-title-row">
            <span className="brand-title">PRISMA</span>
            <span className="brand-tag">UPSCALER</span>
            <span className="version-pill">v2.15</span>
          </div>
          <span className="brand-sub">Super-resolución neuronal remota</span>
        </div>
      </div>

      <div className="header-actions">
        {/* Status indicator */}
        <button
          className={`server-status-pill ${isOnline ? "online" : "offline"}`}
          onClick={onOpenSettings}
          title="Ver detalles del servidor"
        >
          <span className="status-dot" />
          <span className="status-label">
            {isOnline ? "GPU Lista" : "Desconectado"}
          </span>
          {isOnline && serverHealth && (
            <span className="status-chip">
              <Cpu size={12} /> GPU {serverHealth.gpu_id}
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
