import React, { useState } from "react";
import { AIModel } from "../services/types";
import { ModelSelectModal } from "./ModelSelectModal";
import {
  FolderOpen,
  Image as ImageIcon,
  Sparkles,
  Layers,
  FolderInput,
  Flame,
  Palette,
  Camera,
  Maximize2,
  SlidersHorizontal,
  ChevronRight,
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
  scale: 1 | 2 | 3 | 4;
  onSelectScale: (scale: 1 | 2 | 3 | 4) => void;
  customOutputDir: string | null;
  onSelectOutputDir: () => void;
  onClearOutputDir: () => void;
  isProcessing: boolean;
  onStartUpscale: () => void;
  isServerOnline: boolean;
  imageDimensions?: { width: number; height: number } | null;
  onOpenSettings?: () => void;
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
  imageDimensions,
  onOpenSettings,
}) => {
  const [isModelModalOpen, setIsModelModalOpen] = useState<boolean>(false);

  const currentModel = models.find((m) => m.id === selectedModel) || models[0];

  const getModelIcon = (id: string) => {
    if (id.includes("anime") || id.includes("art")) return <Palette size={18} />;
    if (id.includes("sharp")) return <Flame size={18} />;
    if (id.includes("remacri")) return <SlidersHorizontal size={18} />;
    return <Camera size={18} />;
  };

  const handleModelSelected = (id: string) => {
    onSelectModel(id);
    const chosen = models.find((m) => m.id === id);
    if (chosen && !chosen.scales.includes(scale)) {
      onSelectScale(chosen.scales[0] as 1 | 2 | 3 | 4);
    }
  };

  const hasTarget = isBatchMode ? batchCount > 0 : selectedFilePath !== null;

  return (
    <>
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
                type="button"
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
                type="button"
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

          {/* PASO 2: SELECTOR DE MODELO (Estilo Upscayl: 1 botón que abre modal) */}
          <div className="step-card">
            <div className="step-header">
              <span className="step-badge">Paso 2</span>
              <span className="step-title">Motor de procesamiento</span>
            </div>

            <button
              type="button"
              className="model-selector-btn"
              onClick={() => setIsModelModalOpen(true)}
              disabled={isProcessing}
              title="Elegir motor o modelo"
            >
              <div className="model-selector-info">
                <span className="model-selector-icon">
                  {getModelIcon(currentModel.id)}
                </span>
                <div className="model-selector-text">
                  <span className="model-selector-name">{currentModel.name}</span>
                  <span className="model-selector-desc">
                    {currentModel.description}
                  </span>
                </div>
              </div>
              <ChevronRight size={18} className="model-selector-chevron" />
            </button>

            {/* Selector de Escala (2x, 3x, 4x) */}
            <div className="scale-selector-container">
              <div className="scale-selector-header">
                <span className="scale-label">
                  <Maximize2 size={13} /> Escala de imagen:
                </span>
                <span className="scale-value-badge">{scale}x</span>
              </div>

              <div className="scale-buttons-row" style={currentModel.scales.includes(1) ? undefined : { gridTemplateColumns: "repeat(3, minmax(0, 1fr))" }}>
                {([1, 2, 3, 4] as const).filter((s) => s !== 1 || currentModel.scales.includes(1)).map((s) => {
                  const isAvailable = currentModel.scales.includes(s);
                  return (
                    <button
                      key={s}
                      type="button"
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

          {/* PASO 3: CARPETA DE SALIDA */}
          <div className="step-card">
            <div className="step-header">
              <span className="step-badge">Paso 3</span>
              <span className="step-title">Carpeta de salida</span>
            </div>

            <div className="output-folder-row">
              <button
                type="button"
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
                  type="button"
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

        {/* PASO 4: ACCIÓN PRINCIPAL */}
        <div className="step-card-action">
          <div className="step-header action-header">
            <span className="step-badge primary">Paso 4</span>
            <span className="step-title">
              {isBatchMode ? "Procesar lote" : "Ejecutar escalado"}
            </span>
          </div>

          {/* Banner de Resolución Dinámica (Estilo Upscayl: Aumentar desde WxH a (W*s)x(H*s)) */}
          {!isBatchMode && imageDimensions && (
            <div className="dim-resolution-card animate-fade-in">
              <span className="dim-title">Aumentar desde:</span>
              <div className="dim-comparison-line">
                <span className="dim-from">
                  {imageDimensions.width}×{imageDimensions.height}
                </span>
                <span className="dim-arrow">➔</span>
                <span className="dim-to">
                  {imageDimensions.width * scale}×{imageDimensions.height * scale}
                </span>
              </div>
            </div>
          )}

          <button
            type="button"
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
            <div className="sidebar-offline-box animate-fade-in">
              <span className="server-offline-warning">
                ⚠️ Motor de IA no detectado
              </span>
              {onOpenSettings && (
                <button
                  type="button"
                  className="sidebar-offline-action-btn"
                  onClick={onOpenSettings}
                >
                  📥 Configurar Motor Local
                </button>
              )}
            </div>
          )}
        </div>
      </aside>

      {/* Modal de selección de modelo de IA (Estilo Upscayl) */}
      <ModelSelectModal
        isOpen={isModelModalOpen}
        onClose={() => setIsModelModalOpen(false)}
        models={models}
        selectedModel={selectedModel}
        onSelectModel={handleModelSelected}
        onOpenSettings={onOpenSettings}
      />
    </>
  );
};
