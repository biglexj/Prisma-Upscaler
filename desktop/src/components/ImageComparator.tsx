import React, { useState, useRef, useEffect, useCallback } from "react";
import {
  FolderOpen,
  ZoomIn,
  ZoomOut,
  RotateCcw,
  Sparkles,
  Clock,
  FileCheck,
  Maximize2,
  Scan,
  Copy,
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

interface ImageComparatorProps {
  originalSrc: string;
  upscaledSrc?: string | null;
  originalFileName: string;
  outputPath?: string | null;
  durationSecs?: number | null;
  scale: number;
  modelName: string;
  dimensions?: { width: number; height: number } | null;
  onCopy?: () => void;
  onSelectFile: () => void;
  onReset: () => void;
}

export const ImageComparator: React.FC<ImageComparatorProps> = ({
  originalSrc,
  upscaledSrc,
  originalFileName,
  outputPath,
  durationSecs,
  scale,
  modelName,
  dimensions,
  onCopy,
  onSelectFile,
}) => {
  const isComparisonMode = Boolean(upscaledSrc && outputPath);

  const [sliderPosition, setSliderPosition] = useState<number>(50);
  const [isDragging, setIsDragging] = useState<boolean>(false);
  const [zoom, setZoom] = useState<number>(1);
  const [pan, setPan] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const [isPanning, setIsPanning] = useState<boolean>(false);
  const [fitMode, setFitMode] = useState<"cover" | "contain">(() => {
    return (localStorage.getItem("prisma_upscaler_fit_mode") as "cover" | "contain") || "contain";
  });

  const toggleFitMode = useCallback(() => {
    setFitMode((prev) => {
      const next = prev === "cover" ? "contain" : "cover";
      localStorage.setItem("prisma_upscaler_fit_mode", next);
      return next;
    });
    setZoom(1);
    setPan({ x: 0, y: 0 });
  }, []);

  const containerRef = useRef<HTMLDivElement>(null);
  const isDraggingRef = useRef<boolean>(false);
  const isPanningRef = useRef<boolean>(false);
  const dragStartRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });
  const initialPanRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });

  // Actualizar la posición del deslizador (0 a 100%)
  const updateSliderPos = useCallback((clientX: number) => {
    const target = containerRef.current;
    if (!target) return;
    const rect = target.getBoundingClientRect();
    if (rect.width <= 0) return;
    const x = clientX - rect.left;
    const percentage = Math.max(0, Math.min(100, (x / rect.width) * 100));
    setSliderPosition(Number(percentage.toFixed(2)));
  }, []);

  // Iniciar arrastre del deslizador desde la línea o tirador
  const handleCurtainPointerDown = (e: React.PointerEvent) => {
    if (e.button !== 0 && e.buttons !== 1) return;
    e.preventDefault();
    e.stopPropagation();

    setIsDragging(true);
    isDraggingRef.current = true;
    updateSliderPos(e.clientX);

    try {
      (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    } catch {}
  };

  // Iniciar Pan o arrastre del slider sobre el área del visor
  const handleViewportPointerDown = (e: React.PointerEvent) => {
    // Si es botón central (1), secundario (2), Shift/Alt, o zoom > 1 -> Pan
    if (e.button === 1 || e.button === 2 || e.shiftKey || e.altKey || zoom > 1) {
      if (e.button !== 0 && e.button !== 1 && e.button !== 2) return;
      e.preventDefault();
      setIsPanning(true);
      isPanningRef.current = true;
      dragStartRef.current = { x: e.clientX, y: e.clientY };
      initialPanRef.current = { ...pan };
      try {
        (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
      } catch {}
      return;
    }

    // Si es modo comparador y zoom === 1: clic izquierdo salta y arrastra el slider
    if (isComparisonMode && e.button === 0) {
      e.preventDefault();
      setIsDragging(true);
      isDraggingRef.current = true;
      updateSliderPos(e.clientX);
      try {
        (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
      } catch {}
    }
  };

  // Manejador global de movimiento de puntero
  useEffect(() => {
    const handleGlobalPointerMove = (ev: PointerEvent) => {
      if (isDraggingRef.current) {
        ev.preventDefault();
        updateSliderPos(ev.clientX);
      } else if (isPanningRef.current) {
        ev.preventDefault();
        const dx = ev.clientX - dragStartRef.current.x;
        const dy = ev.clientY - dragStartRef.current.y;
        setPan({
          x: Math.round(initialPanRef.current.x + dx),
          y: Math.round(initialPanRef.current.y + dy),
        });
      }
    };

    const handleGlobalPointerUp = () => {
      setIsDragging(false);
      isDraggingRef.current = false;
      setIsPanning(false);
      isPanningRef.current = false;
    };

    window.addEventListener("pointermove", handleGlobalPointerMove, { passive: false });
    window.addEventListener("pointerup", handleGlobalPointerUp);
    window.addEventListener("pointercancel", handleGlobalPointerUp);

    return () => {
      window.removeEventListener("pointermove", handleGlobalPointerMove);
      window.removeEventListener("pointerup", handleGlobalPointerUp);
      window.removeEventListener("pointercancel", handleGlobalPointerUp);
    };
  }, [updateSliderPos]);

  // Zoom con punto focal exacto hacia la posición del cursor / lápiz óptico (Prisma)
  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const factor = e.deltaY < 0 ? 1.16 : 0.85;

    const target = containerRef.current;
    if (!target) return;

    const rect = target.getBoundingClientRect();
    const mouseRelX = e.clientX - (rect.left + rect.width / 2);
    const mouseRelY = e.clientY - (rect.top + rect.height / 2);

    const oldZoom = zoom;
    const nextZoom = Math.max(0.5, Math.min(8.0, oldZoom * factor));

    if (nextZoom <= 1.02) {
      setZoom(1);
      setPan({ x: 0, y: 0 });
      return;
    }

    const ratio = nextZoom / oldZoom;
    const newPanX = mouseRelX - ratio * (mouseRelX - pan.x);
    const newPanY = mouseRelY - ratio * (mouseRelY - pan.y);

    setZoom(Number(nextZoom.toFixed(2)));
    setPan({
      x: Math.round(newPanX),
      y: Math.round(newPanY),
    });
  };

  const handleDoubleClick = (e: React.MouseEvent) => {
    if (zoom > 1) {
      setZoom(1);
      setPan({ x: 0, y: 0 });
    } else {
      const target = containerRef.current;
      if (!target) return;
      const rect = target.getBoundingClientRect();
      const mouseRelX = e.clientX - (rect.left + rect.width / 2);
      const mouseRelY = e.clientY - (rect.top + rect.height / 2);
      const nextZoom = 2.0;
      const ratio = nextZoom / 1;
      const newPanX = mouseRelX - ratio * mouseRelX;
      const newPanY = mouseRelY - ratio * mouseRelY;
      setZoom(nextZoom);
      setPan({ x: Math.round(newPanX), y: Math.round(newPanY) });
    }
  };

  // Atajos de teclado para accesibilidad y navegación fluida
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;

      if (e.key === "r" || e.key === "R") {
        e.preventDefault();
        setZoom(1);
        setPan({ x: 0, y: 0 });
      } else if (e.key === "+" || e.key === "=") {
        e.preventDefault();
        setZoom((z) => Math.min(8, Number((z + 0.25).toFixed(2))));
      } else if (e.key === "-") {
        e.preventDefault();
        setZoom((z) => {
          const next = Math.max(0.5, Number((z - 0.25).toFixed(2)));
          if (next <= 1.02) setPan({ x: 0, y: 0 });
          return next;
        });
      } else if (e.key === "ArrowLeft" && isComparisonMode) {
        e.preventDefault();
        setSliderPosition((p) => Math.max(0, p - 3));
      } else if (e.key === "ArrowRight" && isComparisonMode) {
        e.preventDefault();
        setSliderPosition((p) => Math.min(100, p + 3));
      } else if (e.key === "f" || e.key === "F") {
        e.preventDefault();
        toggleFitMode();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isComparisonMode]);

  const handleOpenFolder = async () => {
    if (!outputPath) return;
    try {
      await invoke("show_in_folder", { filePath: outputPath });
    } catch (e) {
      console.error("Error abriendo carpeta:", e);
    }
  };

  return (
    <div className="comparator-wrapper animate-fade-in">
      {/* Barra superior de herramientas */}
      <div className="comparator-toolbar">
        <div className="toolbar-info">
          {dimensions && (
            <span className="stat-pill">
              <Maximize2 size={13} /> {dimensions.width}×{dimensions.height} px
            </span>
          )}

          {isComparisonMode ? (
            <>
              <span className="stat-pill success">
                <Sparkles size={13} /> {scale}x • {modelName}
              </span>
              {durationSecs != null && (
                <span className="stat-pill">
                  <Clock size={13} /> {durationSecs.toFixed(2)}s en GPU
                </span>
              )}
            </>
          ) : (
            dimensions && (
              <span className="stat-pill success">
                <Sparkles size={13} /> Destino: {dimensions.width * scale}×{dimensions.height * scale} ({scale}x)
              </span>
            )
          )}
        </div>

        <div className="toolbar-controls">
          {/* Controles de Zoom */}
          <div className="zoom-btn-group">
            <button
              type="button"
              className="tool-btn"
              onClick={() =>
                setZoom((z) => {
                  const next = Math.max(0.5, Number((z - 0.25).toFixed(2)));
                  if (next <= 1.02) setPan({ x: 0, y: 0 });
                  return next;
                })
              }
              title="Alejar (Zoom -)"
            >
              <ZoomOut size={15} />
            </button>
            <span className="zoom-text">{Math.round(zoom * 100)}%</span>
            <button
              type="button"
              className="tool-btn"
              onClick={() => setZoom((z) => Math.min(8, Number((z + 0.25).toFixed(2))))}
              title="Acercar (Zoom +)"
            >
              <ZoomIn size={15} />
            </button>
            <button
              type="button"
              className="tool-btn"
              onClick={() => {
                setZoom(1);
                setPan({ x: 0, y: 0 });
              }}
              title="Restablecer vista 100% (R)"
            >
              <RotateCcw size={15} />
            </button>
          </div>

          {/* Alternar modo: Rellenar visor (Sin franjas) vs Ajustar visor (Completa) */}
          <button
            type="button"
            className={`tool-btn fit-toggle-btn ${fitMode === "cover" ? "active" : ""}`}
            onClick={toggleFitMode}
            title={
              fitMode === "cover"
                ? "Visor: Rellenar pantalla (sin franjas) • Clic para ajustar completa (F)"
                : "Visor: Imagen completa • Clic para rellenar pantalla sin franjas (F)"
            }
          >
            {fitMode === "cover" ? <Scan size={14} /> : <Maximize2 size={14} />}
            <span>{fitMode === "cover" ? "Sin franjas" : "Ajustar"}</span>
          </button>

          {/* Botón de Copiar Imagen */}
          {onCopy && (
            <button
              type="button"
              className="tool-btn"
              onClick={onCopy}
              title="Copiar imagen al portapapeles (Ctrl+C)"
            >
              <Copy size={15} />
              <span>Copiar</span>
            </button>
          )}

          {isComparisonMode && outputPath ? (
            <button type="button" className="tool-btn primary" onClick={handleOpenFolder}>
              <FolderOpen size={15} />
              <span>Abrir en carpeta</span>
            </button>
          ) : (
            <button
              type="button"
              className="tool-btn"
              onClick={onSelectFile}
            >
              <FolderOpen size={15} />
              <span>Cambiar imagen</span>
            </button>
          )}
        </div>
      </div>

      {/* Contenedor central del visor / comparador con arquitectura dual-layer de Prisma */}
      <div
        ref={containerRef}
        className="comparator-viewport"
        onPointerDown={handleViewportPointerDown}
        onWheel={handleWheel}
        onDoubleClick={handleDoubleClick}
        style={{
          cursor: isPanning
            ? "grabbing"
            : zoom > 1
            ? "grab"
            : isComparisonMode
            ? isDragging
              ? "ew-resize"
              : "default"
            : "default",
        }}
      >
        {isComparisonMode && upscaledSrc ? (
          <>
            {/* Layer A: Imagen Original (Base inferior) */}
            <div
              className="comparator-curtain-layer is-underneath"
              style={{
                transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
                transition: isPanning ? "none" : "transform 0.08s ease-out",
              }}
            >
              <img
                src={originalSrc}
                alt="Original"
                draggable={false}
                className={`comparator-img is-${fitMode}`}
              />
            </div>

            {/* Layer B: Imagen Escalada (recortada en coordenadas del visor para coincidir siempre con la raya) */}
            <div
              style={{
                position: "absolute",
                inset: 0,
                pointerEvents: "none",
                clipPath: `polygon(${sliderPosition}% 0, 100% 0, 100% 100%, ${sliderPosition}% 100%)`,
                WebkitClipPath: `polygon(${sliderPosition}% 0, 100% 0, 100% 100%, ${sliderPosition}% 100%)`,
              }}
            >
              <div
                className="comparator-curtain-layer is-clipped"
                style={{
                  transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
                  transition: isPanning ? "none" : "transform 0.08s ease-out",
                }}
              >
                <img
                  src={upscaledSrc}
                  alt="Upscaled"
                  draggable={false}
                  className={`comparator-img is-${fitMode}`}
                />
              </div>
            </div>

            {/* Línea divisoria y tirador del comparador de Prisma */}
            <div
              className={`slider-divider ${isDragging ? "is-active" : ""}`}
              style={{ left: `${sliderPosition}%` }}
              onPointerDown={handleCurtainPointerDown}
            >
              <div
                className="slider-handle"
                title="Arrastra hacia los lados para comparar el antes y después"
              >
                {/* Icono split de Prisma */}
                <svg
                  aria-hidden="true"
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth="2"
                  width="18"
                  height="18"
                  style={{ display: "block" }}
                >
                  <rect x="3" y="3" width="18" height="18" rx="2" />
                  <line x1="12" y1="3" x2="12" y2="21" />
                  <circle cx="12" cy="12" r="2.5" fill="currentColor" />
                </svg>
              </div>
            </div>
          </>
        ) : (
          /* Vista Previa de Imagen Individual cargada (Antes de escalar) */
          <div
            className="comparator-curtain-layer"
            style={{
              transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
              transition: isPanning ? "none" : "transform 0.08s ease-out",
            }}
          >
            <img
              src={originalSrc}
              alt={originalFileName || "Original Preview"}
              draggable={false}
              className={`comparator-img is-${fitMode}`}
            />
          </div>
        )}

        {/* Etiquetas flotantes */}
        {isComparisonMode ? (
          <>
            <div className="comparison-badge before">
              <span>ORIGINAL</span>
            </div>
            <div className="comparison-badge after">
              <span>{scale}X ULTRA HD</span>
            </div>
          </>
        ) : (
          <div className="comparison-badge before">
            <span>IMAGEN CARGADA</span>
          </div>
        )}
      </div>

      {/* Footer informativo */}
      <div className="comparator-footer">
        {isComparisonMode && outputPath ? (
          <>
            <div className="footer-path-row">
              <FileCheck size={14} className="text-emerald" />
              <span className="footer-label">Guardado en:</span>
              <span className="footer-path" title={outputPath}>
                {outputPath}
              </span>
            </div>
            <button type="button" className="new-image-link" onClick={onSelectFile}>
              Escalar otra imagen
            </button>
          </>
        ) : (
          <div className="footer-path-row">
            <span className="footer-label">💡 Listo para procesar:</span>
            <span className="footer-tip">
              Selecciona tu modelo y escala en el panel izquierdo y pulsa Upscayl! 🚀
            </span>
          </div>
        )}
      </div>
    </div>
  );
};
