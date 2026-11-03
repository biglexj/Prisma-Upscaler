import React, { useState, useEffect } from "react";
import thirdPartyNotices from "../../../THIRD_PARTY_NOTICES.md?raw";
import { LicenseNotices } from "./LicenseNotices";
import {
  ServerHealth,
  LocalEngineInfo,
  APP_VERSION,
  OFFICIAL_SITE_URL,
  DONATIONS_URL,
  BUYMEACOFFEE_URL,
  AUTHOR_GITHUB_URL,
  REPO_URL,
  OPENMODELDB_URL,
  HUGGINGFACE_URL,
  DOCS_REMOTE_SETUP_URL,
} from "../services/types";
import {
  checkServerHealth,
  checkLocalEngine,
  installLocalEngine,
  downloadOptionalModel,
  isLocalAddress,
  DEFAULT_MODELS,
  OPTIONAL_COMMUNITY_MODELS,
} from "../services/api";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  X,
  Server,
  Key,
  Cpu,
  CheckCircle2,
  AlertTriangle,
  RefreshCw,
  Sparkles,
  ExternalLink,
  Download,
  FolderOpen,
  Coffee,
  Heart,
  Globe,
  Github,
  Info,
  Layers,
  UploadCloud,
  FileCode,
  Palette,
  Camera,
  SlidersHorizontal,
  Flame,
  Trash2,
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
  onCheckUpdates?: () => void;
  isCheckingUpdate?: boolean;
  isProcessing?: boolean;
}

type TabType = "config" | "models" | "about";

export const SettingsModal: React.FC<SettingsModalProps> = ({
  isOpen,
  onClose,
  serverUrl,
  onSaveServerUrl,
  apiToken,
  onSaveApiToken,
  serverHealth,
  onRefreshHealth,
  onCheckUpdates,
  isCheckingUpdate,
  isProcessing = false,
}) => {
  const [activeTab, setActiveTab] = useState<TabType>("config");
  const [tempUrl, setTempUrl] = useState(serverUrl);
  const [tempToken, setTempToken] = useState(apiToken);
  const [isTesting, setIsTesting] = useState(false);
  const [testResult, setTestResult] = useState<ServerHealth | null>(null);

  // Estados de motor local
  const [localEngineInfo, setLocalEngineInfo] = useState<LocalEngineInfo | null>(null);
  const [isInstallingEngine, setIsInstallingEngine] = useState(false);
  const [engineInstallError, setEngineInstallError] = useState<string | null>(null);
  const [engineInstallSuccess, setEngineInstallSuccess] = useState<string | null>(null);
  const [showAdvancedNetwork, setShowAdvancedNetwork] = useState(false);
  const [isImportingModel, setIsImportingModel] = useState(false);
  const [importNotice, setImportNotice] = useState<string | null>(null);
  const [downloadingModelId, setDownloadingModelId] = useState<string | null>(null);
  const [pendingRemoval, setPendingRemoval] = useState<string | null>(null);
  const [removingModelId, setRemovingModelId] = useState<string | null>(null);
  const [modelActionError, setModelActionError] = useState<string | null>(null);

  useEffect(() => {
    if (isOpen) {
      checkLocalEngine().then(setLocalEngineInfo).catch(() => {});
      setEngineInstallError(null);
      setEngineInstallSuccess(null);
      setImportNotice(null);
      setPendingRemoval(null);
      setModelActionError(null);
    }
  }, [isOpen]);

  if (!isOpen) return null;

  const isLocalMode = isLocalAddress(tempUrl);
  const isModelBusy = isProcessing || isImportingModel || downloadingModelId !== null || removingModelId !== null || isInstallingEngine;
  const installedModelIds = [...new Set([...(localEngineInfo?.models || []), ...(localEngineInfo?.onnx_models || [])])];
  const otherAddedModels = installedModelIds.filter((id) =>
    !DEFAULT_MODELS.some((model) => model.id.toLowerCase() === id.toLowerCase()) &&
    !OPTIONAL_COMMUNITY_MODELS.some((model) => model.id.toLowerCase() === id.toLowerCase())
  );

  const handleRemoveModel = async (modelId: string) => {
    setRemovingModelId(modelId);
    setModelActionError(null);
    setImportNotice(null);
    try {
      const updated = await invoke<LocalEngineInfo>("remove_local_model", { modelId });
      setLocalEngineInfo(updated);
      setImportNotice(`Modelo «${modelId}» eliminado del motor local.`);
      setPendingRemoval(null);
    } catch (error) {
      setModelActionError(`No se pudo eliminar «${modelId}»: ${String(error)}`);
      setLocalEngineInfo(await checkLocalEngine());
    } finally {
      onRefreshHealth();
      setRemovingModelId(null);
    }
  };

  const removeControl = (modelId: string) => pendingRemoval === modelId ? (
    <div className="model-remove-confirm" role="group" aria-label={`Eliminar ${modelId}`}>
      <span>¿Eliminar sus archivos locales?</span>
      <button type="button" className="btn-secondary btn-sm" disabled={isModelBusy}
        onClick={() => setPendingRemoval(null)}>Cancelar</button>
      <button type="button" className="btn-secondary btn-sm model-remove-btn" disabled={isModelBusy}
        onClick={() => handleRemoveModel(modelId)}>{removingModelId === modelId ? "Eliminando…" : "Confirmar eliminación"}</button>
    </div>
  ) : (
    <button type="button" className="btn-secondary btn-sm model-remove-btn" disabled={isModelBusy}
      onClick={() => setPendingRemoval(modelId)} aria-label={`Eliminar ${modelId}`}>
      <Trash2 size={13} /> Eliminar
    </button>
  );

  const handleTestConnection = async () => {
    setIsTesting(true);
    try {
      const health = await checkServerHealth(tempUrl);
      setTestResult(health);
      if (isLocalMode) {
        const engine = await checkLocalEngine();
        setLocalEngineInfo(engine);
      }
    } finally {
      setIsTesting(false);
    }
  };

  const handleInstallEngine = async () => {
    setIsInstallingEngine(true);
    setEngineInstallError(null);
    setEngineInstallSuccess(null);
    try {
      const info = await installLocalEngine();
      setLocalEngineInfo(info);
      setEngineInstallSuccess("¡Motor de IA Real-ESRGAN NCNN Vulkan configurado con éxito!");
      onRefreshHealth();
      const updatedHealth = await checkServerHealth(tempUrl);
      setTestResult(updatedHealth);
    } catch (err: any) {
      const msg = err?.message || (typeof err === "string" ? err : JSON.stringify(err));
      setEngineInstallError(`Error durante la instalación: ${msg}`);
    } finally {
      setIsInstallingEngine(false);
    }
  };

  const handleDownloadOptionalModel = async (modelId: string) => {
    setDownloadingModelId(modelId);
    setImportNotice(null);
    try {
      const updated = await downloadOptionalModel(modelId);
      setLocalEngineInfo(updated);
      onRefreshHealth();
      setImportNotice(`¡Modelo '${modelId}' descargado e instalado exitosamente en el motor local!`);
    } catch (err: any) {
      const msg = err?.message || (typeof err === "string" ? err : JSON.stringify(err));
      setImportNotice(`Error al descargar modelo '${modelId}': ${msg}`);
    } finally {
      setDownloadingModelId(null);
    }
  };

  const handleOpenUrl = (url: string) => {
    invoke("open_url", { url }).catch(() => {
      window.open(url, "_blank", "noopener,noreferrer");
    });
  };

  const handleOpenModelsFolder = async () => {
    try {
      await invoke("open_models_folder");
    } catch (err) {
      console.error("Error abriendo carpeta de modelos:", err);
    }
  };

  const handleImportModelFiles = async () => {
    setIsImportingModel(true);
    setImportNotice(null);
    try {
      const selected = await open({
        multiple: true,
        filters: [
          {
            name: "Modelos de Super-Resolución (*.bin, *.param, *.onnx)",
            extensions: ["bin", "param", "onnx", "safetensors"],
          },
        ],
      });

      if (selected) {
        const files = Array.isArray(selected) ? selected : [selected];
        let importedCount = 0;
        for (const file of files) {
          if (typeof file === "string") {
            await invoke("import_model_file", { sourcePath: file });
            importedCount++;
          }
        }
        const updated = await checkLocalEngine();
        setLocalEngineInfo(updated);
        onRefreshHealth();
        setImportNotice(`¡${importedCount} archivo(s) de modelo importado(s) exitosamente!`);
      }
    } catch (err: any) {
      const msg = err?.message || (typeof err === "string" ? err : JSON.stringify(err));
      setImportNotice(`Error al importar: ${msg}`);
    } finally {
      setIsImportingModel(false);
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

  const formatOnnxTitle = (name: string) => {
    const lower = name.toLowerCase();
    if (lower.includes("animesharpv4_fast") || lower.includes("animesharpv4-fast")) return "AnimeSharp V4 Fast (2x)";
    if (lower.includes("animesharpv4")) return "AnimeSharp V4 (2x)";
    return name.replace(/^2x-?/i, "").replace(/[_-]/g, " ").trim();
  };

  const getModelCardMeta = (id: string) => {
    if (id === "nis" || id === "fsr1") {
      return { category: "Escalado espacial", catColor: "#8b5cf6", icon: <Sparkles size={16} /> };
    }
    const lower = id.toLowerCase();
    if (lower.includes("animevideov3")) {
      const scaleMatch = id.match(/x(\d+)/i);
      const scaleStr = scaleMatch ? ` (${scaleMatch[1]}x)` : " (4x)";
      return {
        title: `RealESR AnimeVideo v3${scaleStr}`,
        category: "Video / Streaming",
        catColor: "#06b6d4",
        icon: <Sparkles size={16} />,
        desc: "Arquitectura compacta SRVGGNet (1.25 MB) optimizada para velocidad alta en frames.",
        arch: "SRVGGNet",
      };
    }
    if (lower.includes("anime") || lower.includes("siax")) {
      return {
        title: lower === "realesrgan-x4plus-anime" ? "RealESRGAN Anime 4x" : "NMKD Siax Anime 4x",
        category: "Anime y Dibujos 2D",
        catColor: "#ec4899",
        icon: <Palette size={16} />,
        desc: "Red profunda RRDBNet de alta capacidad representacional para trazos nítidos y sin ruido.",
        arch: "RRDBNet",
      };
    }
    if (lower.includes("ultrasharp")) {
      return {
        title: "UltraSharp 4x",
        category: "Nitidez Extrema",
        catColor: "#f59e0b",
        icon: <Flame size={16} />,
        desc: "Acentuación agresiva en bordes de alta frecuencia y micro-texturas visuales.",
        arch: "RRDBNet",
      };
    }
    if (lower.includes("remacri")) {
      return {
        title: "Remacri 4x",
        category: "Restauración Fiel",
        catColor: "#10b981",
        icon: <SlidersHorizontal size={16} />,
        desc: "Reconstruye texturas complejas y grano fotográfico con ultra-alta fidelidad.",
        arch: "RRDBNet",
      };
    }
    if (lower.includes("ultramix")) {
      return {
        title: "UltraMix Balanced 4x",
        category: "Foto Equilibrada",
        catColor: "#3b82f6",
        icon: <Camera size={16} />,
        desc: "Equilibrio suave entre supresión de ruido y retención de detalles finos sin sobre-enfocar.",
        arch: "RRDBNet",
      };
    }
    if (lower.includes("x4plus")) {
      return {
        title: "RealESRGAN General 4x",
        category: "Fotografía y Realismo",
        catColor: "#8b5cf6",
        icon: <Camera size={16} />,
        desc: "Modelo insignia para escenas reales, paisajes y reducción de ruido digital.",
        arch: "RRDBNet",
      };
    }
    const cleanTitle = id
      .replace(/^2x-?/i, "")
      .replace(/[_-]/g, " ")
      .trim();
    return {
      title: cleanTitle || id,
      category: "Modelo Personalizado",
      catColor: "#a855f7",
      icon: <Layers size={16} />,
      desc: "Modelo importado localmente en el directorio de inferencia.",
      arch: "NCNN",
    };
  };

  const totalModelsCount = (localEngineInfo?.models?.length || 0) + (localEngineInfo?.onnx_models?.length || 0);

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-card settings-modal-card animate-fade-in"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header Modal */}
        <div className="modal-header">
          <div className="modal-title-row">
            <Cpu size={20} className="text-primary" />
            <h3 className="modal-title">Configuración de motores</h3>
          </div>
          <button className="modal-close-btn" onClick={onClose} title="Cerrar">
            <X size={18} />
          </button>
        </div>

        {/* Tab Navigation Bar (M3 Expressive) */}
        <div className="settings-nav-tabs">
          <button
            type="button"
            className={`settings-tab-btn ${activeTab === "config" ? "active" : ""}`}
            onClick={() => setActiveTab("config")}
          >
            <SlidersHorizontal size={15} />
            <span>Configuración</span>
          </button>
          <button
            type="button"
            className={`settings-tab-btn ${activeTab === "models" ? "active" : ""}`}
            onClick={() => setActiveTab("models")}
          >
            <Sparkles size={15} />
            <span>Modelos</span>
            <span className="tab-count-badge">{DEFAULT_MODELS.length + installedModelIds.filter((id) => !DEFAULT_MODELS.some((model) => model.id.toLowerCase() === id.toLowerCase())).length}</span>
          </button>
          <button
            type="button"
            className={`settings-tab-btn ${activeTab === "about" ? "active" : ""}`}
            onClick={() => setActiveTab("about")}
          >
            <Info size={15} />
            <span>Acerca de</span>
          </button>
        </div>

        {/* Modal Body: Switch by Tab */}
        <div className="modal-body settings-tab-content">
          {/* ========================================================================= */}
          {/* PESTAÑA 1: CONFIGURACIÓN (Inferencia Local vs Remoto)                     */}
          {/* ========================================================================= */}
          {activeTab === "config" && (
            <div className="settings-tab-pane animate-fade-in">
              <div className="engine-info-callout">
                <div className="engine-callout-header">
                  <Sparkles size={14} className="text-primary" />
                  <span>Modos de Inferencia (GPU Local vs Servidor Dedicado)</span>
                </div>
                <p>
                  Prisma Upscaler procesa imágenes de forma <strong>100% nativa en esta PC</strong> con aceleración GPU Vulkan, o puede delegar la inferencia a un <strong>servidor Linux / VPS dedicado</strong>.
                </p>
              </div>

              {/* Selector de Modo */}
              <div className="form-group">
                <label className="form-label">
                  <Server size={14} /> Modalidad de Operación
                </label>
                <div className="preset-buttons-row">
                  <button
                    type="button"
                    className={`preset-btn ${isLocalMode ? "active" : ""}`}
                    onClick={() => {
                      setTempUrl("http://localhost:8085");
                      setTestResult(null);
                    }}
                    title="Ejecutar en esta computadora con GPU local (Vulkan)"
                  >
                    💻 Esta PC (GPU local)
                  </button>
                  <button
                    type="button"
                    className={`preset-btn ${!isLocalMode ? "active" : ""}`}
                    onClick={() => {
                      if (isLocalMode) {
                        setTempUrl("http://192.168.1.100:8085");
                      }
                      setTestResult(null);
                    }}
                    title="Conectar a un servidor externo, laptop Linux o VPS con GPU"
                  >
                    🌐 Servidor Remoto / VPS
                  </button>
                </div>
              </div>

              {/* MODO LOCAL */}
              {isLocalMode ? (
                <div className={`local-engine-card ${localEngineInfo?.installed ? "installed" : "missing"}`}>
                  <p className="install-explanation">
                    NIS y AMD FSR 1 están integrados y no requieren descargar modelos.
                    {localEngineInfo?.spatial_devices?.length
                      ? ` Dispositivo detectado: ${localEngineInfo.spatial_devices[0]}.`
                      : " Su disponibilidad depende de la GPU y del controlador."}
                  </p>
                  <div className="local-engine-card-header">
                    <div className="local-engine-title-group">
                      <Cpu size={18} className={localEngineInfo?.installed ? "text-emerald" : "text-amber"} />
                      <div>
                        <h4 className="local-engine-heading">Motor NCNN Vulkan Local</h4>
                        <span className="local-engine-subheading">
                          {localEngineInfo?.installed
                            ? "Listo para inferencia directa por GPU en esta PC"
                            : "Opcional para modelos neuronales — descarga inicial (~25 MB)"}
                        </span>
                      </div>
                    </div>
                    {localEngineInfo?.installed ? (
                      <span className="engine-status-badge active">
                        <CheckCircle2 size={13} /> Instalado
                      </span>
                    ) : (
                      <span className="engine-status-badge pending">
                        <AlertTriangle size={13} /> No instalado
                      </span>
                    )}
                  </div>

                  {localEngineInfo?.installed ? (
                    <div className="local-engine-installed-details">
                      <div className="engine-meta-row">
                        <span className="meta-label">
                          <FolderOpen size={12} /> Directorio del Motor:
                        </span>
                        <span className="meta-value">{localEngineInfo.engine_dir}</span>
                      </div>

                      <div className="local-engine-footer-row">
                        <div className="local-engine-chips-row">
                          <span className="mini-chip">
                            <Cpu size={11} /> GPU Vulkan
                          </span>
                          <span className="mini-chip text-emerald">
                            <CheckCircle2 size={11} /> Inferencia Nativa
                          </span>
                          <span className="mini-chip">v{APP_VERSION}</span>
                        </div>
                        <button
                          type="button"
                          className="btn-secondary btn-sm"
                          onClick={handleInstallEngine}
                          disabled={isModelBusy}
                        >
                          <RefreshCw size={12} className={isInstallingEngine ? "animate-spin" : ""} />
                          <span>{isInstallingEngine ? "Descargando..." : "Actualizar / Reinstalar"}</span>
                        </button>
                      </div>
                    </div>
                  ) : (
                    <div className="local-engine-install-prompt">
                      <p className="install-explanation">
                        Descarga en 1 clic el motor oficial Real-ESRGAN NCNN Vulkan y sus modelos neuronales.
                        No necesitas abrir terminales, compilar código ni ejecutar servidores manualmente.
                      </p>

                      <button
                        type="button"
                        className="btn-primary install-engine-action-btn"
                        onClick={handleInstallEngine}
                        disabled={isModelBusy}
                      >
                        {isInstallingEngine ? (
                          <>
                            <RefreshCw size={16} className="animate-spin" />
                            <span>Descargando y configurando motor (~25 MB)...</span>
                          </>
                        ) : (
                          <>
                            <Download size={16} />
                            <span>📥 Descargar e Instalar Motor Local (1 clic)</span>
                          </>
                        )}
                      </button>
                    </div>
                  )}

                  {engineInstallSuccess && (
                    <div className="engine-feedback-alert success animate-fade-in">
                      <CheckCircle2 size={14} />
                      <span>{engineInstallSuccess}</span>
                    </div>
                  )}

                  {engineInstallError && (
                    <div className="engine-feedback-alert error animate-fade-in">
                      <AlertTriangle size={14} />
                      <span>{engineInstallError}</span>
                    </div>
                  )}

                  {/* Opciones avanzadas de red local */}
                  <div className="advanced-toggle-row">
                    <button
                      type="button"
                      className="advanced-toggle-btn"
                      onClick={() => setShowAdvancedNetwork(!showAdvancedNetwork)}
                    >
                      {showAdvancedNetwork ? "▾ Ocultar opciones de daemon local" : "▸ Opciones de daemon local (puerto 8085)"}
                    </button>
                  </div>

                  {showAdvancedNetwork && (
                    <div className="advanced-network-box animate-fade-in">
                      <div className="input-with-button">
                        <input
                          type="text"
                          className="text-input"
                          placeholder="http://localhost:8085"
                          value={tempUrl}
                          onChange={(e) => {
                            setTempUrl(e.target.value);
                            setTestResult(null);
                          }}
                        />
                        <button
                          type="button"
                          className="btn-secondary test-btn"
                          onClick={handleTestConnection}
                          disabled={isTesting || !tempUrl.trim()}
                        >
                          <RefreshCw size={14} className={isTesting ? "animate-spin" : ""} />
                          <span>Probar</span>
                        </button>
                      </div>
                    </div>
                  )}
                </div>
              ) : (
                /* MODO REMOTO */
                <>
                  <div className="form-group">
                    <label className="form-label">
                      <Server size={14} /> Dirección del Microservicio Axum
                    </label>
                    <div className="input-with-button">
                      <input
                        type="text"
                        className="text-input"
                        placeholder="http://192.168.1.100:8085"
                        value={tempUrl}
                        onChange={(e) => {
                          setTempUrl(e.target.value);
                          setTestResult(null);
                        }}
                      />
                      <button
                        type="button"
                        className="btn-secondary test-btn"
                        onClick={handleTestConnection}
                        disabled={isTesting || !tempUrl.trim()}
                      >
                        <RefreshCw size={14} className={isTesting ? "animate-spin" : ""} />
                        <span>Probar</span>
                      </button>
                    </div>
                  </div>

                  <div className="form-group">
                    <label className="form-label">
                      <Key size={14} /> Token de Autenticación (Bearer)
                    </label>
                    <input
                      type="password"
                      className="text-input"
                      placeholder="Token secreto configurado en el servidor..."
                      value={tempToken}
                      onChange={(e) => setTempToken(e.target.value)}
                    />
                  </div>

                  <div className="connection-status-card">
                    <div className="status-indicator-row">
                      <div className={`status-dot ${isOnline ? "online" : "offline"}`} />
                      <div className="status-text-group">
                        {isOnline ? (
                          <>
                            <span className="status-label">Servidor Remoto Conectado</span>
                            <span className="status-subtext">Listo para inferencia acelerada</span>
                          </>
                        ) : (
                          <>
                            <AlertTriangle size={16} className="text-amber" />
                            <span>Servidor remoto no responde o no está disponible</span>
                          </>
                        )}
                      </div>
                    </div>

                    {!isOnline && (
                      <div className="offline-help-banner">
                        <span>
                          💡 <strong>Para servidor remoto:</strong> Verifica que la IP y puerto 8085 estén abiertos en el firewall del servidor Linux/VPS o consulta la{" "}
                          <a
                            href={DOCS_REMOTE_SETUP_URL}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-doc-link"
                            onClick={(e) => {
                              e.preventDefault();
                              handleOpenUrl(DOCS_REMOTE_SETUP_URL);
                            }}
                            title="Abrir Guía de Despliegue Remoto en GitHub"
                          >
                            guía de despliegue <ExternalLink size={12} className="inline-icon" />
                          </a>{" "}
                          para configurar el daemon.
                        </span>
                      </div>
                    )}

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
                          <span className="metric-value">{healthToDisplay.engine_ready && healthToDisplay.models_ready ? "Activo" : "No disponible"}</span>
                        </div>
                        <div className="metric-box">
                          <span className="metric-label">Inferencia</span>
                          <span className="metric-value text-emerald">Remota</span>
                        </div>
                        <div className="metric-box">
                          <span className="metric-label">Versión</span>
                          <span className="metric-value">v{APP_VERSION}</span>
                        </div>
                      </div>
                    )}
                  </div>
                </>
              )}
            </div>
          )}

          {/* ========================================================================= */}
          {/* PESTAÑA 2: MODELOS (Gestión, Explorador y Repositorios Comunitarios)       */}
          {/* ========================================================================= */}
          {activeTab === "models" && (
            <div className="settings-tab-pane animate-fade-in">
              {/* Barra de Herramientas de la Carpeta de Modelos */}
              <div className="models-toolbar-card">
                <div className="models-toolbar-info">
                  <div className="models-dir-label-row">
                    <FolderOpen size={16} className="text-primary" />
                    <span className="models-dir-label">Carpeta local de modelos neuronales:</span>
                  </div>
                  <span className="models-dir-path" title={localEngineInfo?.models_dir || "engine/models"}>
                    {localEngineInfo?.models_dir || "engine\\models"}
                  </span>
                </div>
                <div className="models-toolbar-actions">
                  <button
                    type="button"
                    className="btn-primary btn-sm open-folder-btn"
                    onClick={handleOpenModelsFolder}
                    title="Abrir carpeta de modelos en el Explorador de Windows"
                  >
                    <FolderOpen size={14} />
                    <span>Abrir carpeta</span>
                  </button>
                  <button
                    type="button"
                    className="btn-secondary btn-sm import-model-btn"
                    onClick={handleImportModelFiles}
                    disabled={isModelBusy}
                    title="Importar modelos .bin/.param o .onnx directamente"
                  >
                    <UploadCloud size={14} className={isImportingModel ? "animate-spin" : ""} />
                    <span>{isImportingModel ? "Copiando..." : "Importar modelo..."}</span>
                  </button>
                </div>
              </div>

              {importNotice && (
                <div className="engine-feedback-alert success animate-fade-in">
                  <CheckCircle2 size={14} />
                  <span>{importNotice}</span>
                </div>
              )}
              {modelActionError && <div className="engine-feedback-alert error" role="alert">{modelActionError}</div>}

              {/* Repositorios Comunitarios de Modelos (OpenModelDB & Hugging Face) */}
              <div className="community-repositories-card">
                <div className="community-card-header">
                  <Globe size={15} className="text-primary" />
                  <span className="community-card-title">Descarga de Modelos de la Comunidad</span>
                </div>
                <p className="community-card-desc">
                  Puedes descargar nuevos modelos pre-entrenados y arrastrarlos o pegarlos directamente en la carpeta de modelos:
                </p>
                <div className="community-links-row">
                  <a
                    href={OPENMODELDB_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="community-repo-chip"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(OPENMODELDB_URL);
                    }}
                    title="Abrir OpenModelDB (El catálogo rey de modelos de super-resolución)"
                  >
                    <Sparkles size={14} className="text-amber" />
                    <div className="repo-chip-text">
                      <strong>OpenModelDB</strong>
                      <span>Catálogo global (ESRGAN, Compact, DAT, Anime)</span>
                    </div>
                    <ExternalLink size={13} className="repo-chip-ext" />
                  </a>

                  <a
                    href={HUGGINGFACE_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="community-repo-chip"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(HUGGINGFACE_URL);
                    }}
                    title="Abrir Hugging Face (Modelos de vanguardia y conversiones FP16)"
                  >
                    <Layers size={14} className="text-primary" />
                    <div className="repo-chip-text">
                      <strong>Hugging Face</strong>
                      <span>Modelos y arquitecturas avanzadas</span>
                    </div>
                    <ExternalLink size={13} className="repo-chip-ext" />
                  </a>
                </div>
              </div>

              {/* Grid de Modelos Neuronales Instalados */}
              <div className="models-catalog-section">
                <div className="models-section-title-row">
                  <FileCode size={15} className="text-primary" />
                  <h4>Motores y modelos base ({DEFAULT_MODELS.length})</h4>
                </div>

                <div className="models-catalog-grid">
                  {DEFAULT_MODELS.map((model) => {
                    const meta = getModelCardMeta(model.id);
                    const isInstalled = (localEngineInfo?.models || []).some(
                      (m) => m.toLowerCase() === model.id.toLowerCase()
                    );
                    return (
                      <div key={model.id} className="model-catalog-card">
                        <div className="model-catalog-top">
                          <div className="model-catalog-icon-title">
                            <span className="model-catalog-icon" style={{ color: meta.catColor }}>
                              {meta.icon}
                            </span>
                            <div className="model-catalog-info-col">
                              <h5 className="model-catalog-name" title={model.name}>{model.name}</h5>
                              <span className="model-catalog-id-chip" title={model.id}>{model.id}</span>
                            </div>
                          </div>
                          <span
                            className="model-catalog-badge"
                            style={{
                              backgroundColor: `${meta.catColor}1c`,
                              color: meta.catColor,
                              borderColor: `${meta.catColor}33`,
                            }}
                          >
                            {meta.category}
                          </span>
                        </div>
                        <p className="model-catalog-desc">{model.description}</p>
                        <div className="model-catalog-footer">
                          <span className="model-catalog-arch-tag">
                            {model.engine ? "Motor espacial integrado" : isInstalled ? "Instalado · NCNN Vulkan" : "No instalado"} · {model.scales.map((scale) => `${scale}x`).join(", ")}
                          </span>
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>

              {/* Sección de Modelos Opcionales de la Comunidad */}
              <div className="models-catalog-section optional-models-section">
                <div className="models-section-title-row">
                  <Sparkles size={15} className="text-amber" />
                  <h4>Modelos Opcionales de la Comunidad ({OPTIONAL_COMMUNITY_MODELS.length})</h4>
                </div>
                <p className="community-card-desc">
                  Modelos de alta fidelidad especializados. Puedes descargarlos en 1-clic a tu motor local o acceder a sus repositorios oficiales en OpenModelDB y Hugging Face:
                </p>

                <div className="models-catalog-grid">
                  {OPTIONAL_COMMUNITY_MODELS.map((opt) => {
                    const isInstalled = installedModelIds.some(
                      (m) => m.toLowerCase() === opt.id.toLowerCase()
                    );
                    const isDownloading = downloadingModelId === opt.id;

                    const catColors: Record<string, string> = {
                      anime: "#ec4899",
                      photo: "#3b82f6",
                      sharp: "#f59e0b",
                      restore: "#10b981",
                      compact: "#06b6d4",
                      general: "#8b5cf6",
                    };
                    const catColor = catColors[opt.category] || "#8b5cf6";

                    return (
                      <div key={opt.id} className="model-catalog-card optional-model-card">
                        <div className="model-catalog-top">
                          <div className="model-catalog-icon-title">
                            <span className="model-catalog-icon" style={{ color: catColor }}>
                              {opt.category === "anime" ? (
                                <Palette size={16} />
                              ) : opt.category === "sharp" ? (
                                <Flame size={16} />
                              ) : opt.category === "restore" ? (
                                <SlidersHorizontal size={16} />
                              ) : (
                                <Camera size={16} />
                              )}
                            </span>
                            <div className="model-catalog-info-col">
                              <h5 className="model-catalog-name" title={opt.name}>
                                {opt.name}
                              </h5>
                              <span className="model-catalog-id-chip" title={opt.id}>
                                {opt.id}
                              </span>
                            </div>
                          </div>
                          <span
                            className="model-catalog-badge"
                            style={{
                              backgroundColor: `${catColor}1c`,
                              color: catColor,
                              borderColor: `${catColor}33`,
                            }}
                          >
                            {opt.category}
                          </span>
                        </div>

                        <p className="model-catalog-desc">{opt.description}</p>

                        <div className="model-catalog-footer optional-footer">
                          <a
                            href={opt.sourceUrl}
                            target="_blank"
                            rel="noreferrer"
                            className="optional-link-btn"
                            onClick={(e) => {
                              e.preventDefault();
                              handleOpenUrl(opt.sourceUrl);
                            }}
                            title={`Ver ${opt.name} en ${opt.sourceName}`}
                          >
                            <ExternalLink size={12} />
                            <span>{opt.sourceName}</span>
                          </a>

                          {isInstalled ? (
                            <div className="model-installed-actions"><span className="installed-chip">
                              <CheckCircle2 size={13} className="text-emerald" />
                              <span>Instalado</span>
                            </span>{removeControl(opt.id)}</div>
                          ) : (
                            <button
                              type="button"
                              className="btn-primary btn-sm download-opt-btn"
                              onClick={() => handleDownloadOptionalModel(opt.id)}
                              disabled={isModelBusy || !localEngineInfo?.installed}
                              title={
                                !localEngineInfo?.installed
                                  ? "Instala el motor local primero"
                                  : `Descargar modelo (~${opt.sizeMb} MB)`
                              }
                            >
                              <Download size={12} className={isDownloading ? "animate-spin" : ""} />
                              <span>{isDownloading ? "Descargando..." : `Descargar (${opt.sizeMb} MB)`}</span>
                            </button>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
              {otherAddedModels.length > 0 && (
                <div className="models-catalog-section">
                  <div className="models-section-title-row"><Layers size={15} /><h4>Otros modelos añadidos ({otherAddedModels.length})</h4></div>
                  <div className="models-catalog-grid">
                    {otherAddedModels.map((id) => (
                      <div key={id} className="model-catalog-card">
                        <h5 className="model-catalog-name">{id}</h5>
                        <div className="model-catalog-footer">{removeControl(id)}</div>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          {/* ========================================================================= */}
          {/* PESTAÑA 3: ACERCA DE (Información, Actualizaciones y Canales Oficiales)   */}
          {/* ========================================================================= */}
          {activeTab === "about" && (
            <div className="settings-tab-pane animate-fade-in">
              {/* Tarjeta Principal de la App */}
              <div className="about-main-card">
                <div className="about-icon-bubble-lg">
                  <img
                    src="/icon/icon.png"
                    alt="Prisma Upscaler Logo"
                    className="about-logo-img-lg"
                  />
                </div>
                <div className="about-main-text">
                  <h3 className="about-hero-name">Prisma Upscaler Desktop</h3>
                  <p className="about-hero-tagline">
                    Escalado espacial y neuronal para arte digital, anime y fotografía con aceleración por GPU.
                  </p>
                  <div className="about-badges-row">
                    <span className="about-badge version">v{APP_VERSION}</span>
                    <span className="about-badge platform">Windows 64-bit</span>
                    <span className="about-badge license">Licencia MIT</span>
                    <span className="about-badge author">biglexj © 2026</span>
                  </div>
                </div>
              </div>

              <details className="about-license-details">
                <summary>Licencias y componentes de terceros</summary>
                <LicenseNotices text={thirdPartyNotices} />
              </details>

              {/* Botón de Comprobación de Actualizaciones */}
              {onCheckUpdates && (
                <div className="about-updates-box">
                  <div className="about-updates-info">
                    <Sparkles size={16} className="text-primary" />
                    <div>
                      <span className="updates-title">Actualizaciones del Sistema</span>
                      <span className="updates-subtext">Comprueba nuevas versiones y mejoras neuronales en GitHub Releases</span>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="btn-primary check-update-action-btn"
                    onClick={() => {
                      onClose();
                      onCheckUpdates();
                    }}
                    disabled={isCheckingUpdate}
                  >
                    <RefreshCw
                      size={14}
                      className={isCheckingUpdate ? "animate-spin" : ""}
                    />
                    <span>
                      {isCheckingUpdate ? "Comprobando…" : "Buscar actualizaciones"}
                    </span>
                  </button>
                </div>
              )}

              {/* Sección Canónica de Apoyo y Donaciones Oficiales (Regla del Ecosistema) */}
              <div className="about-support-section">
                <div className="about-support-header">
                  <Heart size={15} className="text-pink" />
                  <h4>Apoyo Oficial & Canales de la Comunidad</h4>
                </div>
                <p className="about-support-desc">
                  Prisma Upscaler es un proyecto de código abierto desarrollado con dedicación por <strong>biglexj</strong>. Si la aplicación te resulta útil en tus creaciones o flujos de trabajo, puedes apoyar el desarrollo continuo:
                </p>

                <div className="about-donation-grid">
                  <a
                    href={DONATIONS_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="donation-card primary"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(DONATIONS_URL);
                    }}
                    title="Donaciones directas vía Yape, Plin o transferencias"
                  >
                    <Heart size={18} className="text-pink" />
                    <div className="donation-card-text">
                      <strong>Donaciones Oficiales</strong>
                      <span>Yape, Plin y transferencias directas</span>
                    </div>
                    <ExternalLink size={14} className="donation-ext-icon" />
                  </a>

                  <a
                    href={BUYMEACOFFEE_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="donation-card coffee"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(BUYMEACOFFEE_URL);
                    }}
                    title="Apoyo internacional en Buy Me a Coffee"
                  >
                    <Coffee size={18} className="text-amber" />
                    <div className="donation-card-text">
                      <strong>Buy Me a Coffee</strong>
                      <span>Apoyo para café y servidores</span>
                    </div>
                    <ExternalLink size={14} className="donation-ext-icon" />
                  </a>
                </div>

                <div className="about-social-links-row">
                  <a
                    href={OFFICIAL_SITE_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="about-social-chip"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(OFFICIAL_SITE_URL);
                    }}
                  >
                    <Globe size={14} />
                    <span>biglexj.com</span>
                  </a>

                  <a
                    href={AUTHOR_GITHUB_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="about-social-chip"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(AUTHOR_GITHUB_URL);
                    }}
                  >
                    <Github size={14} />
                    <span>@biglexj</span>
                  </a>

                  <a
                    href={REPO_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="about-social-chip"
                    onClick={(e) => {
                      e.preventDefault();
                      handleOpenUrl(REPO_URL);
                    }}
                  >
                    <ExternalLink size={14} />
                    <span>Repositorio Prisma Upscaler</span>
                  </a>
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Modal Footer */}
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
