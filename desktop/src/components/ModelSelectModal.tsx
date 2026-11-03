import React, { useEffect, useState } from "react";
import { AIModel } from "../services/types";
import { DEFAULT_MODELS } from "../services/api";
import {
  X,
  Palette,
  Camera,
  Flame,
  SlidersHorizontal,
  Settings2,
  CheckCircle2,
  Sparkles,
} from "lucide-react";

const BASE_MODEL_IDS = new Set(DEFAULT_MODELS.map((model) => model.id));

const MODEL_COMPARISON_IMAGES: Record<string, string> = {
  "realesrgan-x4plus-anime": "/models/realesrgan-x4plus-anime.webp",
  "realesrgan-x4plus": "/models/realesrgan-x4plus.webp",
  "ultrasharp": "/models/ultrasharp.webp",
  "remacri": "/models/remacri.webp",
  "ultramix_balanced": "/models/ultramix_balanced.webp",
};

interface ModelSelectModalProps {
  isOpen: boolean;
  onClose: () => void;
  models: AIModel[];
  selectedModel: string;
  onSelectModel: (id: string) => void;
  onOpenSettings?: () => void;
}

export const ModelSelectModal: React.FC<ModelSelectModalProps> = ({
  isOpen,
  onClose,
  models,
  selectedModel,
  onSelectModel,
  onOpenSettings,
}) => {
  const [activeGroup, setActiveGroup] = useState<"base" | "added">("base");

  useEffect(() => {
    if (isOpen) setActiveGroup(BASE_MODEL_IDS.has(selectedModel) ? "base" : "added");
  }, [isOpen, selectedModel]);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && isOpen) {
        onClose();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const baseModels = models.filter((model) => BASE_MODEL_IDS.has(model.id));
  const addedModels = models.filter((model) => !BASE_MODEL_IDS.has(model.id));
  const visibleModels = activeGroup === "base" ? baseModels : addedModels;

  const getModelIcon = (id: string) => {
    if (id === "fsr1" || id === "nis") return <Sparkles size={20} />;
    if (id === "rtx-video") return <Camera size={20} />;
    if (id === "dlss-nr") return <SlidersHorizontal size={20} />;
    if (id.includes("anime") || id.includes("art") || id.includes("siax")) return <Palette size={20} />;
    if (id.includes("sharp")) return <Flame size={20} />;
    if (id.includes("remacri") || id.includes("restore") || id.includes("ultramix")) return <SlidersHorizontal size={20} />;
    return <Camera size={20} />;
  };

  const getCategoryBadge = (category?: string) => {
    switch (category) {
      case "anime":
        return { text: "Anime y Dibujos 2D", color: "#ec4899" };
      case "photo":
        return { text: "Fotografía y Realismo", color: "#3b82f6" };
      case "sharp":
        return { text: "Nitidez Extrema", color: "#f59e0b" };
      case "restore":
        return { text: "Restauración Fiel", color: "#10b981" };
      case "compact":
        return { text: "Video / Ultrarrápido", color: "#06b6d4" };
      default:
        return { text: "Propósito General", color: "#8b5cf6" };
    }
  };

  const handleSelect = (id: string) => {
    onSelectModel(id);
    onClose();
  };

  return (
    <div className="modal-backdrop animate-fade-in" onClick={onClose}>
      <div
        className="modal-card model-select-modal-dialog"
        onClick={(e) => e.stopPropagation()}
        role="dialog" aria-modal="true" aria-labelledby="model-select-title"
      >
        {/* Header */}
        <div className="modal-header">
          <div className="modal-title-row">
            <Sparkles size={20} className="text-primary" />
            <h2 id="model-select-title">Seleccionar motor o modelo</h2>
          </div>
          <button
            type="button"
            className="modal-close-btn"
            onClick={onClose}
            title="Cerrar (Esc)"
          >
            <X size={18} />
          </button>
        </div>

        {/* Body con padding a los costados */}
        <div className="model-modal-body">
          <div className="model-group-tabs" role="group" aria-label="Grupo de modelos">
            <button type="button" className={`settings-tab-btn ${activeGroup === "base" ? "active" : ""}`}
              aria-pressed={activeGroup === "base"} onClick={() => setActiveGroup("base")}>
              Modelos base <span className="tab-count-badge">{baseModels.length}</span>
            </button>
            <button type="button" className={`settings-tab-btn ${activeGroup === "added" ? "active" : ""}`}
              aria-pressed={activeGroup === "added"} onClick={() => setActiveGroup("added")}>
              Comunidad <span className="tab-count-badge">{addedModels.length}</span>
            </button>
          </div>

          {/* Cards Grid / List */}
          <div className="model-cards-grid" key={activeGroup}>
            {visibleModels.length === 0 && <p className="model-empty-state">No hay modelos de la comunidad instalados. Puedes descargarlos o importarlos desde Configuración.</p>}
            {visibleModels.map((model) => {
              const isSelected = model.id === selectedModel;
              const categoryBadge = getCategoryBadge(model.category);

              return (
                <div
                  key={model.id}
                  className={`model-card-item ${isSelected ? "selected" : ""}`}
                  role="button" tabIndex={0} aria-pressed={isSelected}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      handleSelect(model.id);
                    }
                  }}
                  onClick={() => handleSelect(model.id)}
                >
                  {/* Header de la tarjeta */}
                  <div className="model-card-top">
                    <div className="model-card-icon-title">
                      <span className="model-card-icon">{getModelIcon(model.id)}</span>
                      <div className="model-card-heading">
                        <h3 className="model-card-title">{model.name}</h3>
                        <span
                          className="model-card-cat-badge"
                          style={{
                            backgroundColor: `${categoryBadge.color}22`,
                            color: categoryBadge.color,
                            borderColor: `${categoryBadge.color}44`,
                          }}
                        >
                          {categoryBadge.text}
                        </span>
                      </div>
                    </div>

                    <div className="model-card-status">
                      <span className="scale-tag">
                        {model.scales.map((s) => `${s}x`).join(", ")}
                      </span>
                      {isSelected && (
                        <span className="selected-tag">
                          <CheckCircle2 size={16} /> Seleccionado
                        </span>
                      )}
                    </div>
                  </div>

                  {/* Descripción */}
                  <p className="model-card-desc">{model.description}</p>

                  {/* Comparativa específica del modelo, cuando existe. */}
                  {(() => {
                    if (model.engine && model.engine !== "ncnn") return null;
                    const comparisonSrc = MODEL_COMPARISON_IMAGES[model.id];
                    if (!comparisonSrc) return null;
                    const displayScale = model.scales && model.scales.length > 0 ? model.scales[model.scales.length - 1] : 4;
                    return (
                      <div className="model-card-comparativa-wrapper">
                        <img
                          src={comparisonSrc}
                          alt={`Comparativa ${model.name}`}
                          className="model-card-comparativa-img"
                          loading="lazy"
                          onError={(e) => {
                            e.currentTarget.closest<HTMLElement>(".model-card-comparativa-wrapper")?.setAttribute("hidden", "");
                          }}
                        />
                        <div className="comparativa-tag before">Antes (Original)</div>
                        <div className="comparativa-divider-badge">⚡</div>
                        <div className="comparativa-tag after">
                          Después (Super-Resolución {displayScale}x)
                        </div>
                      </div>
                    );
                  })()}
                </div>
              );
            })}
          </div>
        </div>

        {/* Footer */}
        <div className="modal-footer model-modal-footer">
          <div className="modal-footer-tip">
            <span className="modal-tip-text">
              Las escalas disponibles dependen del motor seleccionado.{" "}
              {onOpenSettings && (
                <button
                  type="button"
                  className="inline-settings-link"
                  onClick={() => {
                    onClose();
                    onOpenSettings();
                  }}
                  title="Abrir Configuración de motores"
                >
                  <Settings2 size={14} aria-hidden="true" /> Administrar modelos
                </button>
              )}
            </span>
          </div>
          <button
            type="button"
            className="btn-primary modal-save-btn"
            onClick={onClose}
          >
            Aceptar
          </button>
        </div>
      </div>
    </div>
  );
};
