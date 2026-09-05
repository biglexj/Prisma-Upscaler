import React from "react";
import { AIModel } from "../services/types";
import {
  FolderOpen,
  Image as ImageIcon,
  Sparkles,
  Layers,
  CheckCircle2,
  FolderInput,
  Flame,
  Palette,
  Camera,
  Maximize2,
  SlidersHorizontal,
} from "lucide-react";

interface SidebarProps {
  isBatchMode: boolean;
  onToggleBatchMode: (val: boolean) => void;
  onSelectFile: () => void;
  onSelectFolder: () => void;
  selectedFilePath: string | null;
  selectedFolderPath: string | null;
  batchCount: number;
  models: AIModel[];
  selectedModel: string;
  onSelectModel: (id: string) => void;
  scale: 2 | 3 | 4;
  onSelectScale: (scale: 2 | 3 | 4) => void;
  customOutputDir: string | null;
  onSelectOutputDir: () => void;
  onClearOutputDir: () => void;
  isProcessing: boolean;
  onStartUpscale: () => void;
  isServerOnline: boolean;
}

export const Sidebar: React.FC<SidebarProps> = ({
  isBatchMode,
  onToggleBatchMode,
  onSelectFile,
  onSelectFolder,
  selectedFilePath,
  selectedFolderPath,
  batchCount,
  models,
  selectedModel,
  onSelectModel,
  scale,
  onSelectScale,
  customOutputDir,
  onSelectOutputDir,
  onClearOutputDir,
  isProcessing,
  onStartUpscale,
  isServerOnline,
}) => {
  const currentModel = models.find((m) => m.id === selectedModel) || models[0];

  const getModelIcon = (id: string) => {
    if (id.includes("anime") || id.includes("art")) return <Palette size={16} />;
    if (id.includes("sharp")) return <Flame size={16} />;
    if (id.includes("remacri")) return <SlidersHorizontal size={16} />;
    return <Camera size={16} />;
  };

  const hasTarget = isBatchMode ? batchCount > 0 : selectedFilePath !== null;

  return (
    <aside className="sidebar-container">
      {/* Batch Toggle */}
      <div className="batch-toggle-card">
        <div className="batch-toggle-label">
          <Layers size={16} className="text-primary" />
          <span>Aumento por lotes</span>
        </div>
        <label className="toggle-switch">
          <input
            type="checkbox"
            checked={isBatchMode}
            onChange={(e) => onToggleBatchMode(e.target.checked)}
            disabled={isProcessing}
          />
          <span className="toggle-slider" />
        </label>
      </div>

      <div className="sidebar-steps-scroll">
        {/* PASO 1 */}
        <div className="step-card">
          <div className="step-header">
            <span className="step-badge">Paso 1</span>
            <span className="step-title">
              {isBatchMode ? "Seleccionar carpeta" : "Seleccionar imagen"}
            </span>
          </div>

          {isBatchMode ? (
            <button
              className={`select-btn ${selectedFolderPath ? "selected" : ""}`}
              onClick={onSelectFolder}
              disabled={isProcessing}
            >
              <FolderOpen size={18} />
              <div className="select-btn-text">
                <span className="main-text">
                  {selectedFolderPath
                    ? selectedFolderPath.split(/[\\/]/).pop()
                    : "Elegir Carpeta de Imágenes"}
                </span>
                {batchCount > 0 && (
                  <span className="sub-text">{batchCount} imágenes detectadas</span>
                )}
              </div>
            </button>
          ) : (
            <button
              className={`select-btn ${selectedFilePath ? "selected" : ""}`}
              onClick={onSelectFile}
              disabled={isProcessing}
            >
              <ImageIcon size={18} />
              <div className="select-btn-text">
                <span className="main-text">
                  {selectedFilePath
                    ? selectedFilePath.split(/[\\/]/).pop()
                    : "Seleccionar imagen"}
                </span>
                {selectedFilePath && (
                  <span className="sub-text">PNG, JPG, WEBP compatible</span>
                )}
              </div>
            </button>
          )}
        </div>

        {/* PASO 2 */}
        <div className="step-card">
          <div className="step-header">
            <span className="step-badge">Paso 2</span>
            <span className="step-title">Seleccionar modelo de IA</span>
          </div>

          <div className="models-list">
            {models.map((model) => {
              const isSelected = model.id === selectedModel;
              return (
                <button
                  key={model.id}
                  className={`model-option-btn ${isSelected ? "selected" : ""}`}
                  onClick={() => onSelectModel(model.id)}
                  disabled={isProcessing}
                >
                  <div className="model-option-icon">
                    {getModelIcon(model.id)}
                  </div>
                  <div className="model-option-content">
                    <div className="model-option-name-row">
                      <span className="model-option-name">{model.name}</span>
                      {isSelected && <CheckCircle2 size={14} className="check-icon" />}
                    </div>
                    <span className="model-option-desc">{model.description}</span>
                  </div>
                </button>
              );
            })}
          </div>

          {/* Scale selection */}
          <div className="scale-selector-container">
            <div className="scale-selector-header">
              <span className="scale-label">
                <Maximize2 size={14} /> Escala de imagen:
              </span>
              <span className="scale-value-badge">{scale}x</span>
            </div>

            <div className="scale-buttons-row">
              {([2, 3, 4] as const).map((s) => {
                const isAvailable = currentModel.scales.includes(s);
                return (
                  <button
                    key={s}
                    className={`scale-btn ${scale === s ? "active" : ""} ${
                      !isAvailable ? "disabled" : ""
                    }`}
                    onClick={() => onSelectScale(s)}
                    disabled={!isAvailable || isProcessing}
                  >
                    {s}x
                  </button>
                );
              })}
            </div>
          </div>
        </div>

        {/* PASO 3 */}
        <div className="step-card">
          <div className="step-header">
            <span className="step-badge">Paso 3</span>
            <span className="step-title">Carpeta de salida</span>
          </div>

          <div className="output-folder-row">
            <button
              className="output-btn"
              onClick={onSelectOutputDir}
              disabled={isProcessing}
              title={customOutputDir || "Misma carpeta que la imagen de origen"}
            >
              <FolderInput size={16} />
              <span className="output-path-text">
                {customOutputDir
                  ? customOutputDir.split(/[\\/]/).pop()
                  : "Misma carpeta (Predeterminada)"}
              </span>
            </button>
            {customOutputDir && (
              <button
                className="clear-output-btn"
                onClick={onClearOutputDir}
                title="Restablecer a carpeta predeterminada"
              >
                ✕
              </button>
            )}
          </div>
        </div>
      </div>

      {/* PASO 4 (Acción Principal) */}
      <div className="step-card-action">
        <div className="step-header action-header">
          <span className="step-badge primary">Paso 4</span>
          <span className="step-title">
            {isBatchMode ? "Procesar lote" : "Ejecutar escalado"}
          </span>
        </div>

        <button
          className={`primary-action-btn ${isProcessing ? "processing" : ""}`}
          onClick={onStartUpscale}
          disabled={!hasTarget || isProcessing || !isServerOnline}
        >
          {isProcessing ? (
            <>
              <Sparkles className="animate-spin" size={20} />
              <span>Inferencia en GPU...</span>
            </>
          ) : (
            <>
              <Sparkles size={20} />
              <span>
                {isBatchMode
                  ? `Escalar ${batchCount} fotos (${scale}x)`
                  : `Upscayl! 🚀 (${scale}x)`}
              </span>
            </>
          )}
        </button>

        {!isServerOnline && (
          <span className="server-offline-warning">
            ⚠️ Servidor offline. Revisa los ajustes de red.
          </span>
        )}
      </div>
    </aside>
  );
};
