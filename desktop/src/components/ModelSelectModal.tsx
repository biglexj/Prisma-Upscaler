import React, { useEffect } from "react";
import { AIModel } from "../services/types";
import {
  X,
  Palette,
  Camera,
  Flame,
  SlidersHorizontal,
  Layers,
  CheckCircle2,
  Sparkles,
} from "lucide-react";

const FALLBACK_PHOTO_IMAGE = "/models/realesrgan-x4plus.webp";
const FALLBACK_GLOBAL_IMAGE = "/models/ultramix_balanced.webp";

const MODEL_COMPARISON_IMAGES: Record<string, string> = {
  "realesrgan-x4plus-anime": "/models/realesrgan-x4plus-anime.webp",
  "realesrgan-x4plus": "/models/realesrgan-x4plus.webp",
  "ultrasharp": "/models/ultrasharp.webp",
  "remacri": "/models/remacri.webp",
  "ultramix_balanced": "/models/ultramix_balanced.webp",
  "siax_anime": "/models/realesrgan-x4plus-anime.webp",
  "realesr-animevideov3-x4": "/models/realesrgan-x4plus-anime.webp",
  "2x-animesharpv4": "/models/realesrgan-x4plus-anime.webp",
};

/**
 * Resuelve la imagen de vista previa comparativa con doble sistema de fallback:
 * 1. Fallback de Fotografía (/models/realesrgan-x4plus.webp) para modelos de fotografía/realismo.
 * 2. Fallback Global / Predeterminado (/models/ultramix_balanced.webp) para modelos nuevos instalados, anime o propósito general.
 */
const getModelComparisonImage = (model: AIModel): string => {
  if (MODEL_COMPARISON_IMAGES[model.id]) {
    return MODEL_COMPARISON_IMAGES[model.id];
  }

  const idLower = model.id.toLowerCase();
  const descLower = (model.description || "").toLowerCase();
  const nameLower = (model.name || "").toLowerCase();

  const isPhoto =
    model.category === "photo" ||
    idLower.includes("photo") ||
    idLower.includes("foto") ||
    idLower.includes("real") ||
    descLower.includes("fotografía") ||
    descLower.includes("foto") ||
    descLower.includes("paisaje") ||
    nameLower.includes("foto");

  if (isPhoto) {
    return FALLBACK_PHOTO_IMAGE;
  }

  return FALLBACK_GLOBAL_IMAGE;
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

  const getModelIcon = (id: string) => {
    if (id.includes("anime") || id.includes("art")) return <Palette size={20} />;
    if (id.includes("sharp")) return <Flame size={20} />;
    if (id.includes("remacri")) return <SlidersHorizontal size={20} />;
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
      >
        {/* Header */}
        <div className="modal-header">
          <div className="modal-title-row">
            <Sparkles size={20} className="text-primary" />
            <h2>Seleccionar modelo de IA</h2>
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
          {/* Subtitle / Hint */}
          <p className="model-modal-hint">
            Elige el modelo neuronal optimizado para el tipo de imagen que deseas escalar.
          </p>

          {/* Cards Grid / List */}
          <div className="model-cards-grid">
            {models.map((model) => {
              const isSelected = model.id === selectedModel;
              const categoryBadge = getCategoryBadge(model.category);

              return (
                <div
                  key={model.id}
                  className={`model-card-item ${isSelected ? "selected" : ""}`}
                  onClick={() => handleSelect(model.id)}
                >
                  {/* Header de la tarjeta */}
                  <div className="model-card-top">
                    <div className="model-card-icon-title">
                      <span className="model-card-icon">{getModelIcon(model.id)}</span>
                      <div>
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

                  {/* Comparativa visual real Antes / Después con doble fallback */}
                  {(() => {
                    const comparisonSrc = getModelComparisonImage(model);
                    const displayScale = model.scales && model.scales.length > 0 ? model.scales[model.scales.length - 1] : 4;
                    return (
                      <div className="model-card-comparativa-wrapper">
                        <img
                          src={comparisonSrc}
                          alt={`Comparativa ${model.name}`}
                          className="model-card-comparativa-img"
                          loading="lazy"
                          onError={(e) => {
                            (e.currentTarget as HTMLImageElement).src = FALLBACK_GLOBAL_IMAGE;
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
            <span className="tip-bulb">💡</span>
            <span className="modal-tip-text">
              Escalas 2x, 3x y 4x activadas.{" "}
              {onOpenSettings && (
                <button
                  type="button"
                  className="inline-settings-link"
                  onClick={() => {
                    onClose();
                    onOpenSettings();
                  }}
                  title="Abrir pestaña de Modelos en Configuración"
                >
                  ¿Buscas más modelos como UltraSharp o Remacri? Ver modelos opcionales ⚙️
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
