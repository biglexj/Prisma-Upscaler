import React from "react";
import { BatchItem } from "../services/types";
import {
  Layers,
  CheckCircle,
  Clock,
  AlertCircle,
  FolderOpen,
  Sparkles,
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

interface BatchViewProps {
  folderPath: string;
  items: BatchItem[];
  isProcessing: boolean;
  outputFolder: string;
  onOpenFolder: () => void;
}

export const BatchView: React.FC<BatchViewProps> = ({
  folderPath,
  items,
  isProcessing,
  outputFolder,
  onOpenFolder,
}) => {
  const completedCount = items.filter((i) => i.status === "done").length;
  const errorCount = items.filter((i) => i.status === "error").length;
  const total = items.length;
  const percentage = total > 0 ? Math.round((completedCount / total) * 100) : 0;

  const handleShowFile = async (path?: string) => {
    if (!path) return;
    try {
      await invoke("show_in_folder", { filePath: path });
    } catch (e) {
      console.error(e);
    }
  };

  return (
    <div className="batch-view-container animate-fade-in">
      <div className="batch-header-card">
        <div className="batch-title-row">
          <div className="batch-title-info">
            <Layers className="text-primary" size={24} />
            <div>
              <h2 className="batch-title">Aumento por Lotes</h2>
              <span className="batch-subtitle" title={folderPath}>
                {folderPath}
              </span>
            </div>
          </div>

          <button className="tool-btn primary" onClick={onOpenFolder}>
            <FolderOpen size={16} />
            <span>Abrir carpeta de salida</span>
          </button>
        </div>

        {/* Barra de progreso global */}
        <div className="batch-progress-wrapper">
          <div className="batch-progress-header">
            <span className="progress-status-text">
              {isProcessing
                ? `Procesando en GPU remota (${completedCount}/${total})...`
                : completedCount === total && total > 0
                ? "¡Lote completado con éxito!"
                : "Listo para comenzar"}
            </span>
            <span className="progress-percentage">{percentage}%</span>
          </div>

          <div className="progress-track">
            <div
              className="progress-fill"
              style={{ width: `${percentage}%` }}
            />
          </div>
        </div>
      </div>

      {/* Lista de archivos en el lote */}
      <div className="batch-list-container">
        <div className="batch-list-header">
          <span>Archivo</span>
          <span>Estado / Duración</span>
        </div>

        <div className="batch-items-scroll">
          {items.map((item, index) => {
            return (
              <div
                key={item.id}
                className={`batch-item-row status-${item.status}`}
                onClick={() => handleShowFile(item.outputPath || item.filePath)}
              >
                <div className="batch-item-name-col">
                  <span className="item-index">{index + 1}.</span>
                  <span className="item-name" title={item.filePath}>
                    {item.fileName}
                  </span>
                </div>

                <div className="batch-item-status-col">
                  {item.status === "pending" && (
                    <span className="badge pending">En espera</span>
                  )}
                  {item.status === "processing" && (
                    <span className="badge processing">
                      <Sparkles size={12} className="animate-spin" /> Escalando...
                    </span>
                  )}
                  {item.status === "done" && (
                    <span className="badge success">
                      <CheckCircle size={12} /> Listo ({item.durationSecs?.toFixed(1)}s)
                    </span>
                  )}
                  {item.status === "error" && (
                    <span className="badge error" title={item.errorMessage}>
                      <AlertCircle size={12} /> Error
                    </span>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
};
