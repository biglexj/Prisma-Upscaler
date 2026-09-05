import React, { useState } from "react";
import { ServerHealth } from "../services/types";
import { checkServerHealth } from "../services/api";
import {
  X,
  Server,
  Key,
  Cpu,
  Activity,
  CheckCircle2,
  AlertTriangle,
  RefreshCw,
} from "lucide-react";

interface SettingsModalProps {
  isOpen: boolean;
  onClose: () => void;
  serverUrl: string;
  onSaveServerUrl: (url: string) => void;
  apiToken: string;
  onSaveApiToken: (token: string) => void;
  serverHealth: ServerHealth | null;
  onRefreshHealth: () => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  isOpen,
  onClose,
  serverUrl,
  onSaveServerUrl,
  apiToken,
  onSaveApiToken,
  serverHealth,
  onRefreshHealth,
}) => {
  const [tempUrl, setTempUrl] = useState(serverUrl);
  const [tempToken, setTempToken] = useState(apiToken);
  const [isTesting, setIsTesting] = useState(false);
  const [testResult, setTestResult] = useState<ServerHealth | null>(null);

  if (!isOpen) return null;

  const handleTestConnection = async () => {
    setIsTesting(true);
    try {
      const health = await checkServerHealth(tempUrl);
      setTestResult(health);
    } finally {
      setIsTesting(false);
    }
  };

  const handleSave = () => {
    onSaveServerUrl(tempUrl);
    onSaveApiToken(tempToken);
    onRefreshHealth();
    onClose();
  };

  const healthToDisplay = testResult || serverHealth;
  const isOnline = healthToDisplay?.status === "ready";

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-card animate-fade-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <div className="modal-title-row">
            <Server size={20} className="text-primary" />
            <h3 className="modal-title">Configuración del Servidor de IA</h3>
          </div>
          <button className="modal-close-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <div className="modal-body">
          {/* URL Input */}
          <div className="form-group">
            <label className="form-label">
              <Server size={14} /> Dirección del Servidor (Laptop Linux)
            </label>
            <div className="input-with-button">
              <input
                type="text"
                className="text-input"
                placeholder="http://192.168.1.251:8085"
                value={tempUrl}
                onChange={(e) => {
                  setTempUrl(e.target.value);
                  setTestResult(null);
                }}
              />
              <button
                className="btn-secondary test-btn"
                onClick={handleTestConnection}
                disabled={isTesting || !tempUrl.trim()}
              >
                <RefreshCw size={14} className={isTesting ? "animate-spin" : ""} />
                <span>Probar</span>
              </button>
            </div>
            <span className="input-hint">
              Dirección IP local donde corre <code>prisma-upscaler-server</code>.
            </span>
          </div>

          {/* Token Input */}
          <div className="form-group">
            <label className="form-label">
              <Key size={14} /> Token de Autenticación (Opcional)
            </label>
            <input
              type="password"
              className="text-input"
              placeholder="Dejar vacío si no configuraste token en la LAN"
              value={tempToken}
              onChange={(e) => setTempToken(e.target.value)}
            />
          </div>

          {/* Health Details */}
          <div className={`health-details-card ${isOnline ? "ready" : "offline"}`}>
            <div className="health-card-header">
              <div className="health-status-title">
                {isOnline ? (
                  <>
                    <CheckCircle2 size={16} className="text-emerald" />
                    <span>Conexión establecida con éxito</span>
                  </>
                ) : (
                  <>
                    <AlertTriangle size={16} className="text-amber" />
                    <span>Servidor no disponible o no responde</span>
                  </>
                )}
              </div>
            </div>

            {healthToDisplay && isOnline && (
              <div className="health-metrics-grid">
                <div className="metric-box">
                  <span className="metric-label">Hardware</span>
                  <span className="metric-value">
                    <Cpu size={13} /> GPU {healthToDisplay.gpu_id}
                  </span>
                </div>
                <div className="metric-box">
                  <span className="metric-label">Motor NCNN</span>
                  <span className="metric-value text-emerald">Activo</span>
                </div>
                <div className="metric-box">
                  <span className="metric-label">Modelos</span>
                  <span className="metric-value text-emerald">Cargados</span>
                </div>
                <div className="metric-box">
                  <span className="metric-label">Versión</span>
                  <span className="metric-value">v{healthToDisplay.version}</span>
                </div>
              </div>
            )}
          </div>
        </div>

        <div className="modal-footer">
          <button className="btn-secondary" onClick={onClose}>
            Cancelar
          </button>
          <button className="btn-primary" onClick={handleSave}>
            Guardar cambios
          </button>
        </div>
      </div>
    </div>
  );
};
